//! HTTP transport for the catalog and the existing JSON command API.

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::sync::Arc;

use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
#[cfg(feature = "codec")]
use lino_objects_codec::{encode, LinoValue};
use meta_ontology::{import, Concept, Ontology};
use serde::Deserialize;
use serde_json::{json, Value};
use tower::limit::ConcurrencyLimitLayer;

const JSON: &str = "application/json";
const LINO: &str = "text/lino";
const MAX_LIMIT: usize = 250;

/// Start the read-only HTTP service with the catalog loaded once.
pub async fn serve(ontology: Ontology, address: SocketAddr) -> std::io::Result<()> {
    let listener = tokio::net::TcpListener::bind(address).await?;
    eprintln!("Listening on http://{}", listener.local_addr()?);
    axum::serve(listener, router(ontology)).await
}

fn router(ontology: Ontology) -> Router {
    Router::new()
        .route("/healthz", get(health))
        .route("/concepts", get(concepts))
        .route("/concepts/{id}", get(concept))
        .route("/concepts/{id}/neighbors", get(neighbors))
        .route("/neighbors/{id}", get(neighbors))
        .route("/search", get(search))
        .route("/mappings/{id}", get(mappings))
        .route("/exponents/{id}", get(exponents))
        .route(
            "/kernel",
            post(kernel)
                .layer::<_, std::convert::Infallible>(DefaultBodyLimit::max(1024 * 1024))
                .layer(ConcurrencyLimitLayer::new(4)),
        )
        .with_state(Arc::new(ontology))
}

fn representation(headers: &HeaderMap) -> Option<&'static str> {
    if !headers.contains_key(header::ACCEPT) {
        return Some(JSON);
    }
    let mut scores = [(None, JSON), (None, LINO)];
    for value in &headers.get_all(header::ACCEPT) {
        for range in value.to_str().ok()?.split(',') {
            let mut fields = range.split(';').map(str::trim);
            let media = fields.next().unwrap_or_default().to_ascii_lowercase();
            let quality = fields
                .find_map(|field| {
                    let (name, value) = field.split_once('=')?;
                    name.eq_ignore_ascii_case("q").then_some(value)
                })
                .map_or(Some(1.0), |q| q.parse::<f32>().ok())?;
            if !(0.0..=1.0).contains(&quality) {
                return None;
            }
            for (score, option) in &mut scores {
                if *option == LINO && !cfg!(feature = "codec") {
                    continue;
                }
                let specificity = match media.as_str() {
                    media if media == *option => 2,
                    "application/*" if *option == JSON => 1,
                    "text/*" if *option == LINO => 1,
                    "*/*" => 0,
                    _ => continue,
                };
                if score.is_none_or(|previous| (specificity, quality) > previous) {
                    *score = Some((specificity, quality));
                }
            }
        }
    }
    let [(json_score, _), (lino_score, _)] = scores;
    let json_quality = json_score.map_or(0.0, |(_, quality)| quality);
    let lino_quality = lino_score.map_or(0.0, |(_, quality)| quality);
    match (json_quality > 0.0, lino_quality > json_quality) {
        (_, true) => Some(LINO),
        (true, false) => Some(JSON),
        _ => None,
    }
}

fn respond(headers: &HeaderMap, status: StatusCode, value: Value) -> Response {
    let mut response = match representation(headers) {
        #[cfg(feature = "codec")]
        Some(LINO) => (
            status,
            [(header::CONTENT_TYPE, "text/lino; charset=utf-8")],
            encode(&LinoValue::from(value)),
        )
            .into_response(),
        Some(JSON) => (status, Json(value)).into_response(),
        _ => (
            StatusCode::NOT_ACCEPTABLE,
            Json(json!({"error": "no available representation matches the Accept header"})),
        )
            .into_response(),
    };
    response
        .headers_mut()
        .insert(header::VARY, header::HeaderValue::from_static("Accept"));
    response
}

fn get_concept<'a>(ontology: &'a Ontology, id: &str) -> Option<&'a Concept> {
    ontology.find(id).or_else(|| {
        ontology
            .names()
            .filter_map(|name| ontology.find(name))
            .find(|concept| concept.id.as_str() == id)
    })
}

fn missing(headers: &HeaderMap, id: &str) -> Response {
    respond(
        headers,
        StatusCode::NOT_FOUND,
        json!({"error": format!("unknown concept: {id}")}),
    )
}

async fn health(headers: HeaderMap) -> Response {
    respond(&headers, StatusCode::OK, json!({"status": "ok"}))
}

#[derive(Deserialize)]
struct Page {
    after: Option<String>,
    limit: Option<usize>,
}

async fn concepts(
    State(ontology): State<Arc<Ontology>>,
    headers: HeaderMap,
    Query(page): Query<Page>,
) -> Response {
    let limit = page.limit.unwrap_or(50).clamp(1, MAX_LIMIT);
    let mut items = ontology
        .names()
        .filter(|name| page.after.as_deref().is_none_or(|after| *name > after))
        .filter_map(|name| ontology.find(name))
        .take(limit + 1)
        .collect::<Vec<_>>();
    let next = if items.len() > limit {
        items.pop();
        items.last().map(|concept| &concept.name)
    } else {
        None
    };
    respond(
        &headers,
        StatusCode::OK,
        json!({"items": items, "next": next}),
    )
}

async fn concept(
    State(ontology): State<Arc<Ontology>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    get_concept(&ontology, &id).map_or_else(
        || missing(&headers, &id),
        |concept| respond(&headers, StatusCode::OK, json!(concept)),
    )
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Direction {
    In,
    Out,
    #[default]
    Both,
}

#[derive(Deserialize)]
struct NeighborQuery {
    #[serde(default)]
    dir: Direction,
}

async fn neighbors(
    State(ontology): State<Arc<Ontology>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(query): Query<NeighborQuery>,
) -> Response {
    let Some(concept) = get_concept(&ontology, &id) else {
        return missing(&headers, &id);
    };
    let mut connections = BTreeMap::<&str, (bool, bool)>::new();
    for neighbor in ontology.neighbors(&concept.name) {
        connections.entry(&neighbor.name).or_default().1 = true;
    }
    for name in ontology.names() {
        if ontology.neighbors(name).any(|link| link.id == concept.id) {
            connections.entry(name).or_default().0 = true;
        }
    }
    for relationship in ontology.relationships() {
        if relationship.from == concept.id {
            if let Some(target) = get_concept(&ontology, relationship.to.as_str()) {
                connections.entry(&target.name).or_default().1 = true;
            }
        }
        if relationship.to == concept.id {
            if let Some(source) = get_concept(&ontology, relationship.from.as_str()) {
                connections.entry(&source.name).or_default().0 = true;
            }
        }
    }
    let links = connections
        .into_iter()
        .filter(|(_, (incoming, outgoing))| match query.dir {
            Direction::Both => true,
            Direction::In => *incoming,
            Direction::Out => *outgoing,
        })
        .filter_map(|(name, (incoming, outgoing))| {
            ontology.find(name).map(
                |concept| json!({"concept": concept, "incoming": incoming, "outgoing": outgoing}),
            )
        })
        .collect::<Vec<_>>();
    respond(&headers, StatusCode::OK, json!(links))
}

#[derive(Deserialize)]
struct SearchQuery {
    q: String,
    limit: Option<usize>,
}

async fn search(
    State(ontology): State<Arc<Ontology>>,
    headers: HeaderMap,
    Query(query): Query<SearchQuery>,
) -> Response {
    let matches = ontology
        .search(&query.q, query.limit.unwrap_or(20).min(MAX_LIMIT))
        .into_iter()
        .map(|hit| json!({"score": hit.score, "concept": hit.concept}))
        .collect::<Vec<_>>();
    respond(&headers, StatusCode::OK, json!(matches))
}

async fn mappings(
    State(ontology): State<Arc<Ontology>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    get_concept(&ontology, &id).map_or_else(
        || missing(&headers, &id),
        |concept| respond(&headers, StatusCode::OK, json!(concept.mappings)),
    )
}

#[derive(Deserialize)]
struct LanguageQuery {
    lang: Option<String>,
}

async fn exponents(
    State(ontology): State<Arc<Ontology>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(query): Query<LanguageQuery>,
) -> Response {
    let Some(concept) = get_concept(&ontology, &id) else {
        return missing(&headers, &id);
    };
    let forms = concept
        .exponents
        .iter()
        .filter(|(language, _)| {
            query
                .lang
                .as_ref()
                .is_none_or(|requested| *language == requested)
        })
        .collect::<BTreeMap<_, _>>();
    respond(&headers, StatusCode::OK, json!(forms))
}

async fn kernel(headers: HeaderMap, Json(request): Json<Value>) -> Response {
    tokio::task::spawn_blocking(move || import::api::run_value(&request))
        .await
        .map_or_else(
            |_| {
                respond(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    json!({"ok": false, "error": "kernel processing failed"}),
                )
            },
            |result| respond(&headers, StatusCode::OK, result),
        )
}
