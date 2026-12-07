//! Authenticated result-only service; no solver state, queue or database startup.
pub mod cache;
mod final_result;
use crate::calculation_bundle::query_artifact::{MAX_PAGE_SIZE, QueryArtifactRef, QueryReader};
use axum::{
    Json, Router,
    body::Bytes,
    extract::{DefaultBodyLimit, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use cache::{Cache, Lookup};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use sha2::Sha256;
use std::{
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};
use tokio::sync::Semaphore;
use uuid::Uuid;

type HmacSha256 = Hmac<Sha256>;
pub const REQUEST_SCHEMA: &str = "result.query.request.v1";
pub const RESPONSE_SCHEMA: &str = "result.query.response.v1";
const MAX_BODY_BYTES: usize = 64 * 1024;
const MAX_RESPONSE_BYTES: usize = 2 * 1024 * 1024;
const SIGNATURE_MAX_AGE_SECONDS: u64 = 30;
const MAX_CURSOR_BYTES: usize = 4096;
const MAX_FILTER_BYTES: usize = 256;
const LCI_FETCH_PAGE_SIZE: usize = 128;
const MAX_LCI_SCAN_ITEMS: usize = 10_000;

pub struct Service {
    cache: Arc<Cache>,
    secret: Vec<u8>,
    reader_executable_sha256: String,
    queries: Arc<Semaphore>,
}
impl Service {
    pub fn new(
        cache: Arc<Cache>,
        secret: Vec<u8>,
        concurrency: usize,
    ) -> anyhow::Result<Arc<Self>> {
        anyhow::ensure!(
            secret.len() >= 32 && concurrency > 0,
            "query service requires a 32-byte secret and positive concurrency"
        );
        Ok(Arc::new(Self {
            cache,
            secret,
            reader_executable_sha256: crate::calculation_bundle::sha256_file(
                &std::env::current_exe()?,
            )?,
            queries: Arc::new(Semaphore::new(concurrency)),
        }))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SourceProcess {
    pub id: Uuid,
    pub version: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct QueryRequest {
    pub schema_version: String,
    pub publication_id: Uuid,
    pub artifact: QueryArtifactRef,
    pub process: SourceProcess,
    pub query: Query,
}
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Query {
    Overview,
    Lcia,
    Lci {
        limit: usize,
        cursor: Option<String>,
        filter: Option<String>,
    },
}
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Cursor {
    manifest_sha256: String,
    publication_id: Uuid,
    process: SourceProcess,
    filter: Option<String>,
    offset: usize,
}

pub fn router(service: Arc<Service>) -> Router {
    Router::new()
        .route(
            "/health",
            get(|| async { Json(json!({"status":"ok","service":"result-query"})) }),
        )
        .route("/internal/results/query", post(query))
        .route("/internal/results/query-v2", post(final_result::query))
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .with_state(service)
}

fn failure_response(schema_version: &str, status: StatusCode, code: &str) -> Response {
    (
        status,
        Json(json!({"schemaVersion": schema_version, "error": {"code": code}})),
    )
        .into_response()
}

fn ok_json_response(value: String) -> Response {
    (
        StatusCode::OK,
        [
            ("content-type", "application/json"),
            ("cache-control", "no-store"),
        ],
        value,
    )
        .into_response()
}

fn authenticate_http_request(
    secret: &[u8],
    headers: &HeaderMap,
    bytes: &Bytes,
) -> Result<(), (StatusCode, &'static str)> {
    let Ok(now) = SystemTime::now().duration_since(UNIX_EPOCH) else {
        return Err((StatusCode::SERVICE_UNAVAILABLE, "clock_unavailable"));
    };
    if authenticate(secret, headers, bytes, now.as_secs()).is_err() {
        return Err((StatusCode::UNAUTHORIZED, "invalid_service_signature"));
    }
    Ok(())
}

fn failure(status: StatusCode, code: &str) -> Response {
    failure_response(RESPONSE_SCHEMA, status, code)
}

async fn query(State(service): State<Arc<Service>>, headers: HeaderMap, bytes: Bytes) -> Response {
    if let Err((status, code)) = authenticate_http_request(&service.secret, &headers, &bytes) {
        return failure(status, code);
    }
    let request: QueryRequest = match serde_json::from_slice(&bytes) {
        Ok(value) => value,
        Err(_) => return failure(StatusCode::BAD_REQUEST, "invalid_request"),
    };
    if request.schema_version != REQUEST_SCHEMA
        || request.artifact.validate().is_err()
        || validate_query(&request).is_err()
    {
        return failure(StatusCode::BAD_REQUEST, "invalid_request");
    }
    let Ok(permit) = service.queries.clone().try_acquire_owned() else {
        return failure(StatusCode::TOO_MANY_REQUESTS, "query_capacity");
    };
    let artifact = match service.cache.get(request.artifact.clone()).await {
        Ok(Lookup::Ready(value)) => value,
        Ok(Lookup::Preparing) => return (StatusCode::ACCEPTED, [("retry-after","2")], Json(json!({"schemaVersion":RESPONSE_SCHEMA,"status":"preparing","artifactId":request.artifact.artifact_id,"publicationId":request.publication_id}))).into_response(),
        Ok(Lookup::Unavailable) => return failure(StatusCode::SERVICE_UNAVAILABLE,"artifact_unavailable"),
        Err(_) => return failure(StatusCode::BAD_REQUEST,"invalid_artifact_reference"),
    };
    let response = tokio::task::spawn_blocking(move || {
        // Owned permits and the artifact pin remain held even if the HTTP caller disconnects.
        let _permit = permit;
        let reader = artifact
            .reader
            .lock()
            .map_err(|_| anyhow::anyhow!("reader lock failed"))?;
        match &*reader {
            crate::calculation_bundle::query_artifact::ArtifactReader::Legacy(reader) => {
                execute(reader, &service.secret, &request)
            }
            crate::calculation_bundle::query_artifact::ArtifactReader::Final(_) => {
                anyhow::bail!("v1 request cannot read a final Result artifact")
            }
        }
    })
    .await;
    match response {
        Ok(Ok(value)) => ok_json_response(value),
        _ => failure(StatusCode::UNPROCESSABLE_ENTITY, "query_not_available"),
    }
}

fn validate_lci_query_limits(query: &Query) -> anyhow::Result<()> {
    if let Query::Lci {
        limit,
        cursor,
        filter,
    } = query
    {
        anyhow::ensure!(
            (1..=MAX_PAGE_SIZE).contains(limit)
                && cursor
                    .as_ref()
                    .is_none_or(|value| value.len() <= MAX_CURSOR_BYTES)
                && filter
                    .as_ref()
                    .is_none_or(|value| value.len() <= MAX_FILTER_BYTES),
            "query limits exceeded"
        );
    }
    Ok(())
}

fn validate_query(request: &QueryRequest) -> anyhow::Result<()> {
    anyhow::ensure!(
        request.artifact.schema_version == crate::calculation_bundle::query_artifact::FORMAT,
        "v1 query requires v1 artifact"
    );
    crate::calculation_bundle::validate_version(&request.process.version, "source version")?;
    validate_lci_query_limits(&request.query)
}

fn authenticate(secret: &[u8], headers: &HeaderMap, body: &[u8], now: u64) -> anyhow::Result<()> {
    let timestamp = headers
        .get("x-query-timestamp")
        .and_then(|value| value.to_str().ok())
        .ok_or_else(|| anyhow::anyhow!("missing timestamp"))?;
    let issued: u64 = timestamp.parse()?;
    anyhow::ensure!(
        now.abs_diff(issued) <= SIGNATURE_MAX_AGE_SECONDS,
        "expired service signature"
    );
    let signature = headers
        .get("x-query-signature")
        .and_then(|value| value.to_str().ok())
        .ok_or_else(|| anyhow::anyhow!("missing signature"))?;
    let mut mac = HmacSha256::new_from_slice(secret)?;
    mac.update(timestamp.as_bytes());
    mac.update(b".");
    mac.update(body);
    mac.verify_slice(&hex::decode(signature)?)?;
    Ok(())
}

fn execute(reader: &QueryReader, secret: &[u8], request: &QueryRequest) -> anyhow::Result<String> {
    let process = reader.process(request.process.id, &request.process.version)?;
    let data = match &request.query {
        Query::Overview => {
            json!({"process":process,"lciAvailable":true,"lciaAvailable":reader.manifest.impact_count > 0})
        }
        Query::Lcia => {
            json!({"process":process,"impacts":reader.lcia(process.id,&process.version)?})
        }
        Query::Lci {
            limit,
            cursor,
            filter,
        } => {
            let offset = if let Some(token) = cursor {
                decode_cursor(secret, token, request, filter.as_deref())?.offset
            } else {
                0
            };
            let (items, next, count) =
                filtered_lci(reader, &request.process, offset, *limit, filter.as_deref())?;
            let next_cursor = next
                .map(|offset| {
                    encode_signed_cursor(
                        secret,
                        &Cursor {
                            manifest_sha256: request.artifact.manifest_sha256.clone(),
                            publication_id: request.publication_id,
                            process: request.process.clone(),
                            filter: filter.clone(),
                            offset,
                        },
                    )
                })
                .transpose()?;
            json!({"process":process,"items":items,"nextCursor":next_cursor,"nonzeroCount":count})
        }
    };
    let result = serde_json::to_string(
        &json!({"schemaVersion":RESPONSE_SCHEMA,"publicationId":request.publication_id,"artifactId":request.artifact.artifact_id,"source":request.process,"data":data}),
    )?;
    anyhow::ensure!(
        result.len() <= MAX_RESPONSE_BYTES,
        "query response exceeds limit"
    );
    Ok(result)
}

struct LciPageChunk<T> {
    items: Vec<T>,
    next_offset: Option<usize>,
    nonzero_count: u64,
}

fn paginate_filtered_lci<T, F>(
    start: usize,
    limit: usize,
    filter: Option<&str>,
    mut fetch_page: F,
) -> anyhow::Result<(Vec<Value>, Option<usize>, u64)>
where
    T: Serialize,
    F: FnMut(usize, usize) -> anyhow::Result<LciPageChunk<T>>,
{
    let filter = filter.map(str::to_lowercase);
    let mut offset = start;
    let mut scanned = 0;
    let mut items = Vec::new();
    let mut bytes = 0;
    loop {
        let page = fetch_page(offset, LCI_FETCH_PAGE_SIZE)?;
        let count = page.nonzero_count;
        if page.items.is_empty() {
            return Ok((items, None, count));
        }
        for item in page.items {
            offset += 1;
            scanned += 1;
            let value = serde_json::to_value(item)?;
            let matches = filter
                .as_ref()
                .is_none_or(|needle| value["item"].to_string().to_lowercase().contains(needle));
            if matches {
                bytes += serde_json::to_vec(&value)?.len();
                anyhow::ensure!(bytes <= MAX_RESPONSE_BYTES, "LCI response exceeds limit");
                items.push(value);
            }
            if items.len() == limit || scanned == MAX_LCI_SCAN_ITEMS {
                return Ok((items, ((offset as u64) < count).then_some(offset), count));
            }
        }
        if page.next_offset.is_none() {
            return Ok((items, None, count));
        }
    }
}

fn filtered_lci(
    reader: &QueryReader,
    process: &SourceProcess,
    start: usize,
    limit: usize,
    filter: Option<&str>,
) -> anyhow::Result<(Vec<Value>, Option<usize>, u64)> {
    paginate_filtered_lci(start, limit, filter, |offset, page_size| {
        let page = reader.lci(process.id, &process.version, offset, page_size)?;
        Ok(LciPageChunk {
            items: page.items,
            next_offset: page.next_offset,
            nonzero_count: page.nonzero_count,
        })
    })
}

fn encode_signed_cursor<T: Serialize>(secret: &[u8], cursor: &T) -> anyhow::Result<String> {
    let bytes = serde_json::to_vec(cursor)?;
    let mut mac = HmacSha256::new_from_slice(secret)?;
    mac.update(&bytes);
    Ok(format!(
        "{}.{}",
        hex::encode(&bytes),
        hex::encode(mac.finalize().into_bytes())
    ))
}

fn decode_signed_cursor<T: DeserializeOwned>(secret: &[u8], token: &str) -> anyhow::Result<T> {
    let (payload, signature) = token
        .split_once('.')
        .ok_or_else(|| anyhow::anyhow!("invalid cursor"))?;
    let bytes = hex::decode(payload)?;
    let mut mac = HmacSha256::new_from_slice(secret)?;
    mac.update(&bytes);
    mac.verify_slice(&hex::decode(signature)?)?;
    Ok(serde_json::from_slice(&bytes)?)
}

fn decode_cursor(
    secret: &[u8],
    token: &str,
    request: &QueryRequest,
    filter: Option<&str>,
) -> anyhow::Result<Cursor> {
    let cursor: Cursor = decode_signed_cursor(secret, token)?;
    anyhow::ensure!(
        cursor.manifest_sha256 == request.artifact.manifest_sha256
            && cursor.publication_id == request.publication_id
            && cursor.process == request.process
            && cursor.filter.as_deref() == filter,
        "cursor binding mismatch"
    );
    Ok(cursor)
}

#[cfg(test)]
mod tests;
