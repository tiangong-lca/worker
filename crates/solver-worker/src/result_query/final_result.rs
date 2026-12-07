//! Explicit final Result protocol. Edge/Database authorize the exact scope on
//! every call, including staging probes; a signed locator is never browser input.
use super::{
    Arc, Bytes, Deserialize, HeaderMap, IntoResponse, Json, LciPageChunk, Lookup,
    MAX_RESPONSE_BYTES, Query, QueryArtifactRef, Response, Serialize, Service, State, StatusCode,
    Uuid, Value, authenticate_http_request, decode_signed_cursor, encode_signed_cursor,
    failure_response, json, ok_json_response, paginate_filtered_lci, validate_lci_query_limits,
};
use crate::calculation_bundle::query_artifact::{
    ArtifactReader,
    final_result::{FORMAT, FinalQueryReader, ResultIdentity},
};
pub const REQUEST_SCHEMA: &str = "result.query.request.v2";
pub const RESPONSE_SCHEMA: &str = "result.query.response.v2";
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Scope {
    Publication {
        #[serde(rename = "publicationId")]
        publication_id: Uuid,
    },
    Readiness {
        #[serde(rename = "releaseRunId")]
        release_run_id: Uuid,
        #[serde(rename = "selectionHash")]
        selection_hash: String,
    },
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Request {
    pub schema_version: String,
    pub scope: Scope,
    pub artifact: QueryArtifactRef,
    pub result: ResultIdentity,
    pub query: Query,
}
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct FinalCursor {
    schema_version: String,
    scope: Scope,
    artifact_id: Uuid,
    manifest_sha256: String,
    result: ResultIdentity,
    filter: Option<String>,
    offset: usize,
}
fn failure(status: StatusCode, code: &str) -> Response {
    failure_response(RESPONSE_SCHEMA, status, code)
}
pub(super) async fn query(
    State(service): State<Arc<Service>>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Response {
    if let Err((status, code)) = authenticate_http_request(&service.secret, &headers, &bytes) {
        return failure(status, code);
    }
    let request: Request = match serde_json::from_slice(&bytes) {
        Ok(v) => v,
        Err(_) => return failure(StatusCode::BAD_REQUEST, "invalid_request"),
    };
    if validate(&request).is_err() {
        return failure(StatusCode::BAD_REQUEST, "invalid_request");
    }
    let Ok(permit) = service.queries.clone().try_acquire_owned() else {
        return failure(StatusCode::TOO_MANY_REQUESTS, "query_capacity");
    };
    let artifact=match service.cache.get(request.artifact.clone()).await {
        Ok(Lookup::Ready(v))=>v,
        Ok(Lookup::Preparing)=>return (StatusCode::ACCEPTED,[("retry-after","2")],Json(json!({"schemaVersion":RESPONSE_SCHEMA,"status":"preparing","artifactId":request.artifact.artifact_id,"scope":request.scope}))).into_response(),
        Ok(Lookup::Unavailable)=>return failure(StatusCode::SERVICE_UNAVAILABLE,"artifact_unavailable"),
        Err(_)=>return failure(StatusCode::BAD_REQUEST,"invalid_artifact_reference"),
    };
    let response = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        let reader = artifact
            .reader
            .lock()
            .map_err(|_| anyhow::anyhow!("reader lock failed"))?;
        match &*reader {
            ArtifactReader::Final(reader) => execute(
                reader,
                &service.secret,
                &request,
                &service.reader_executable_sha256,
            ),
            ArtifactReader::Legacy(_) => anyhow::bail!("v2 request requires final Result artifact"),
        }
    })
    .await;
    match response {
        Ok(Ok(value)) => ok_json_response(value),
        _ => failure(StatusCode::UNPROCESSABLE_ENTITY, "query_not_available"),
    }
}
fn validate(request: &Request) -> anyhow::Result<()> {
    anyhow::ensure!(
        request.schema_version == REQUEST_SCHEMA && request.artifact.schema_version == FORMAT,
        "invalid final request format"
    );
    request.artifact.validate()?;
    crate::calculation_bundle::validate_version(&request.result.version, "Result version")?;
    if let Scope::Readiness { selection_hash, .. } = &request.scope {
        crate::calculation_bundle::validate_sha256(selection_hash, "selection hash")?;
    }
    validate_lci_query_limits(&request.query)
}
fn execute(
    reader: &FinalQueryReader,
    secret: &[u8],
    request: &Request,
    reader_executable_sha256: &str,
) -> anyhow::Result<String> {
    let row = reader.result(request.result.uuid, &request.result.version)?;
    // Internal hashes and ancestor/source identities never enter the actor DTO.
    let result = json!({"uuid":row.uuid,"version":row.version,"quantitativeReference":row.quantitative_reference,"relationKind":row.relation_kind});
    let data = match &request.query {
        Query::Overview => {
            json!({"result":result,"lciAvailable":true,"lciaAvailable":reader.manifest.impact_count>0})
        }
        Query::Lcia => json!({"result":result,"impacts":reader.lcia(row.uuid,&row.version)?}),
        Query::Lci {
            limit,
            cursor,
            filter,
        } => {
            let offset = cursor
                .as_ref()
                .map(|token| {
                    decode_cursor(secret, token, request, filter.as_deref()).map(|v| v.offset)
                })
                .transpose()?
                .unwrap_or(0);
            let (items, next, count) =
                filtered_lci(reader, &request.result, offset, *limit, filter.as_deref())?;
            let next_cursor = next
                .map(|offset| {
                    encode_signed_cursor(
                        secret,
                        &FinalCursor {
                            schema_version: "result.query.cursor.v2".to_owned(),
                            scope: request.scope.clone(),
                            artifact_id: request.artifact.artifact_id,
                            manifest_sha256: request.artifact.manifest_sha256.clone(),
                            result: request.result.clone(),
                            filter: filter.clone(),
                            offset,
                        },
                    )
                })
                .transpose()?;
            json!({"result":result,"items":items,"nextCursor":next_cursor,"nonzeroCount":count})
        }
    };
    let value = serde_json::to_string(
        &json!({"schemaVersion":RESPONSE_SCHEMA,"reader":{"schemaVersion":"tiangong.final-result-reader.v1","executableSha256":reader_executable_sha256},"scope":request.scope,"artifactId":request.artifact.artifact_id,"result":request.result,"data":data}),
    )?;
    anyhow::ensure!(
        value.len() <= MAX_RESPONSE_BYTES,
        "final query response exceeds limit"
    );
    Ok(value)
}
fn filtered_lci(
    reader: &FinalQueryReader,
    result: &ResultIdentity,
    start: usize,
    limit: usize,
    filter: Option<&str>,
) -> anyhow::Result<(Vec<Value>, Option<usize>, u64)> {
    paginate_filtered_lci(start, limit, filter, |offset, page_size| {
        let page = reader.lci(result.uuid, &result.version, offset, page_size)?;
        Ok(LciPageChunk {
            items: page.items,
            next_offset: page.next_offset,
            nonzero_count: page.nonzero_count,
        })
    })
}
fn decode_cursor(
    secret: &[u8],
    token: &str,
    request: &Request,
    filter: Option<&str>,
) -> anyhow::Result<FinalCursor> {
    let cursor: FinalCursor = decode_signed_cursor(secret, token)?;
    anyhow::ensure!(
        cursor.schema_version == "result.query.cursor.v2"
            && cursor.scope == request.scope
            && cursor.artifact_id == request.artifact.artifact_id
            && cursor.manifest_sha256 == request.artifact.manifest_sha256
            && cursor.result == request.result
            && cursor.filter.as_deref() == filter,
        "final cursor binding mismatch"
    );
    Ok(cursor)
}
