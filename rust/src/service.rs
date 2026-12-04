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
                        post(kernel).fallback(|| async { error(405, "method not allowed") }),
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

async fn catalog(
    State(state): State<Server>,
    Query(query): Query<HashMap<String, String>>,
    request: Request,
) -> Response {
    if request.method() != Method::GET && request.method() != Method::HEAD {
        return error(405, "method not allowed");
    }
    let raw = request.uri().path().trim_start_matches('/');
    let parts = raw.split('/').map(decode_path).collect::<Option<Vec<_>>>();
    let Some(parts) = parts else {
        return error(400, "invalid URL encoding");
    };
    let path = parts.iter().map(String::as_str).collect::<Vec<_>>();
    let (status, content_type, body) = catalog_response(
        &state.catalog,
        &path,
        &json!(query),
        prefers_lino(request.headers()),
    );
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

fn prefers_lino(headers: &HeaderMap) -> bool {
    let preference = |mime| {
        headers
            .get_all(header::ACCEPT)
            .iter()
            .filter_map(|accept| accept.to_str().ok())
            .flat_map(|accept| accept.split(','))
            .filter_map(|part| {
                let mut fields = part.split(';').map(str::trim);
                (fields.next() == Some(mime)).then(|| {
                    fields
                        .find_map(|field| field.strip_prefix("q="))
                        .map_or(1.0, |q| q.parse::<f32>().unwrap_or_default())
                })
            })
            .fold(0.0, f32::max)
    };
    let lino = preference("text/lino");
    lino > 0.0 && lino >= preference("application/json")
}

async fn kernel(State(state): State<Server>, body: Result<Bytes, BytesRejection>) -> Response {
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
        Ok(Ok(output)) => response(200, "application/json", output),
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
