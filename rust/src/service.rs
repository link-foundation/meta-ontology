//! HTTP transport for the catalog and isolated kernel execution.

use std::{
    collections::HashMap, ffi::OsString, io, net::SocketAddr, process::Stdio, sync::Arc,
    time::Duration,
};

use axum::{
    body::Bytes,
    extract::rejection::BytesRejection,
    extract::{DefaultBodyLimit, Query, Request, State},
    http::{header, HeaderMap, Method, StatusCode},
    response::{IntoResponse, Response},
    routing::post,
    Router,
};
use serde_json::{json, Value};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    process::Command,
    sync::Semaphore,
};

use meta_ontology::surface::{catalog_response, MAX_REQUEST_BYTES, MAX_RESPONSE_BYTES};

#[derive(Clone)]
struct Server {
    catalog: Arc<Value>,
    kernel_slots: Arc<Semaphore>,
    binary: OsString,
}

pub fn serve(bind: SocketAddr, ontology: &meta_ontology::Ontology) -> io::Result<()> {
    let state = Server {
        catalog: Arc::new(json!(ontology.to_interchange())),
        kernel_slots: Arc::new(Semaphore::new(4)),
        binary: std::env::current_exe()?.into_os_string(),
    };
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(async {
            let listener = tokio::net::TcpListener::bind(bind).await?;
            eprintln!(
                "meta-ontology listening on http://{}",
                listener.local_addr()?
            );
            axum::serve(
                listener,
                Router::new()
                    .route(
                        "/kernel",
                        post(kernel).fallback(|| async { method_not_allowed("POST") }),
                    )
                    .fallback(catalog)
                    .layer(DefaultBodyLimit::max(MAX_REQUEST_BYTES))
                    .with_state(state),
            )
            .await
        })
}

fn response(status: u16, content_type: &'static str, body: String) -> Response {
    (
        StatusCode::from_u16(status).expect("HTTP response status"),
        [
            (header::CONTENT_TYPE, content_type),
            (header::VARY, "Accept"),
        ],
        body,
    )
        .into_response()
}

fn error(status: u16, message: &str) -> Response {
    response(
        status,
        "application/json",
        json!({ "ok": false, "error": message }).to_string(),
    )
}

fn method_not_allowed(allow: &'static str) -> Response {
    let mut response = error(405, "method not allowed");
    response
        .headers_mut()
        .insert(header::ALLOW, allow.parse().expect("HTTP methods"));
    response
}

async fn catalog(
    State(state): State<Server>,
    Query(query): Query<HashMap<String, String>>,
    request: Request,
) -> Response {
    if request.method() != Method::GET && request.method() != Method::HEAD {
        return method_not_allowed("GET, HEAD");
    }
    let raw = request.uri().path().trim_start_matches('/');
    let parts = raw.split('/').map(decode_path).collect::<Option<Vec<_>>>();
    let Some(parts) = parts else {
        return error(400, "invalid URL encoding");
    };
    let path = parts.iter().map(String::as_str).collect::<Vec<_>>();
    let Some(media) = representation(request.headers()) else {
        return error(406, "no available representation matches the Accept header");
    };
    let (status, content_type, body) =
        catalog_response(&state.catalog, &path, &json!(query), media == LINO);
    response(
        status,
        content_type,
        if request.method() == Method::HEAD {
            String::new()
        } else {
            body
        },
    )
}

// Percent decoding is performed per segment so an encoded slash remains part of an ID.
fn decode_path(part: &str) -> Option<String> {
    let mut bytes = part.bytes();
    let mut decoded = Vec::with_capacity(part.len());
    while let Some(byte) = bytes.next() {
        decoded.push(if byte == b'%' {
            let hi = char::from(bytes.next()?).to_digit(16)?;
            let lo = char::from(bytes.next()?).to_digit(16)?;
            u8::try_from(hi * 16 + lo).ok()?
        } else {
            byte
        });
    }
    String::from_utf8(decoded).ok()
}

const JSON: &str = "application/json";
const LINO: &str = "text/lino";

fn representation(headers: &HeaderMap) -> Option<&'static str> {
    if !headers.contains_key(header::ACCEPT) {
        return Some("application/json");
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
        (_, true) => Some("text/lino"),
        (true, false) => Some("application/json"),
        _ => None,
    }
}

async fn kernel(
    State(state): State<Server>,
    headers: HeaderMap,
    body: Result<Bytes, BytesRejection>,
) -> Response {
    let Some(media) = representation(&headers) else {
        return error(406, "no available representation matches the Accept header");
    };
    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    if content_type != JSON
        && !(content_type.starts_with("application/") && content_type.ends_with("+json"))
    {
        return error(415, "send the kernel request as application/json");
    }
    let body = match body {
        Ok(body) => body,
        Err(rejection) if rejection.status() == StatusCode::PAYLOAD_TOO_LARGE => {
            return error(413, "request body is too large");
        }
        Err(_) => return error(400, "invalid JSON request"),
    };
    let Ok(input) = serde_json::from_slice::<Value>(&body) else {
        return error(400, "invalid JSON request");
    };
    let Ok(_slot) = state.kernel_slots.try_acquire() else {
        return error(503, "kernel is busy");
    };
    match tokio::time::timeout(Duration::from_secs(10), run_kernel(&state, &input)).await {
        Ok(Ok(output)) => {
            #[cfg(feature = "codec")]
            if media == LINO {
                if let Ok(value) = serde_json::from_str::<Value>(&output) {
                    return response(
                        200,
                        "text/lino; charset=utf-8",
                        meta_ontology::surface::lino(&value),
                    );
                }
            }
            let _ = media;
            response(200, JSON, output)
        }
        Ok(Err(_)) => error(422, "kernel could not complete the request"),
        Err(_) => error(504, "kernel request timed out"),
    }
}

async fn run_kernel(state: &Server, input: &Value) -> io::Result<String> {
    let mut child = Command::new(&state.binary)
        .args(["kernel", "api"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()?;
    let mut stdin = child.stdin.take().expect("piped stdin");
    let mut stdout = child
        .stdout
        .take()
        .expect("piped stdout")
        .take((MAX_RESPONSE_BYTES + 2) as u64);
    let mut output = String::new();
    let mut line = input.to_string();
    line.push('\n');
    tokio::try_join!(
        async move { stdin.write_all(line.as_bytes()).await },
        stdout.read_to_string(&mut output),
    )?;
    if output.trim_end().len() > MAX_RESPONSE_BYTES
        || !child.wait().await?.success()
        || output.is_empty()
    {
        return Err(io::Error::other("invalid kernel response"));
    }
    output.truncate(output.trim_end().len());
    Ok(output)
}
