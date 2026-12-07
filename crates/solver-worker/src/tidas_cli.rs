//! Coarse-grained, bounded integration with the unified Rust `tidas` binary.

use std::{
    fs::File,
    io::{BufRead, BufReader, Read},
    path::Path,
    process::{Child, Command, ExitStatus, Stdio},
    thread,
    time::{Duration, Instant},
};

use anyhow::Context;
use serde_json::Value;
use sha2::{Digest, Sha256};

pub const TIDAS_OPERATION_REPORT_SCHEMA: &str = "tidas.operation-report.v1";
pub const TIDAS_BATCH_PROTOCOL: &str = "document-validation-batch.v1";
pub const TIDAS_BATCH_PROFILE: &str = "tidas-document-conformance.v1";
pub const DEFAULT_TIDAS_VERSION: &str = "0.3.4";
const DEFAULT_TIDAS_TIMEOUT_SECONDS: u64 = 1_800;
const PROCESS_POLL_INTERVAL: Duration = Duration::from_millis(100);
const MAX_TIDAS_STDOUT_BYTES: usize = 16 * 1024 * 1024;
const MAX_TIDAS_STDERR_BYTES: usize = 1024 * 1024;

/// Historical reports without coverage cannot prove this profile ran. Known-invalid
/// checks remain complete domain evidence; unresolved checks cannot authorize writes.
pub(crate) fn validate_process_semantic_coverage(
    coverage: Option<&Value>,
    process_count: usize,
) -> anyhow::Result<()> {
    if process_count == 0 {
        return Ok(());
    }
    let coverage = coverage.ok_or_else(|| anyhow::anyhow!("tidas_semantic_coverage_missing"))?;
    anyhow::ensure!(
        coverage.get("profile").and_then(Value::as_str)
            == Some("tidas.process-allocation-reference.v1")
            && coverage.get("complete").and_then(Value::as_bool) == Some(true)
            && coverage.get("process_count").and_then(Value::as_u64)
                == Some(u64::try_from(process_count)?)
            && coverage
                .get("checks")
                .and_then(Value::as_object)
                .is_some_and(|checks| {
                    !checks.is_empty()
                        && checks
                            .values()
                            .all(|check| check.get("unresolved").and_then(Value::as_u64) == Some(0))
                }),
        "tidas_semantic_coverage_incomplete: applicable Process checks require complete exact context"
    );
    Ok(())
}

#[cfg(test)]
pub(crate) fn allocation_release_fixture(kind: &str, direction: &str) -> (Value, Value) {
    use serde_json::json;
    let mut process: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/scope_closure_package_v2_e2e/process-template.json"
    ))
    .unwrap();
    let mut flow: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/scope_closure_package_v2_e2e/flow-template.json"
    ))
    .unwrap();
    let process_id = "55555555-5555-4555-8555-555555555555";
    let flow_id = "11111111-1111-4111-8111-111111111111";
    let version = "01.00.000";
    let data = &mut process["processDataSet"];
    data["processInformation"]["dataSetInformation"]["common:UUID"] = json!(process_id);
    data["administrativeInformation"]["publicationAndOwnership"]["common:dataSetVersion"] =
        json!(version);
    let modelling = &mut data["modellingAndValidation"];
    modelling["dataSourcesTreatmentAndRepresentativeness"]["annualSupplyOrProductionVolume"] =
        json!({"@xml:lang":"en","#text":"100 kg/year"});
    modelling["validation"] = json!({"review":{"@type":"Not reviewed"}});
    modelling["complianceDeclarations"] = json!({"compliance":{
        "common:referenceToComplianceSystem":{"@type":"source data set","@refObjectId":"33333333-3333-4333-8333-333333333333","@version":version,"@uri":"../sources/33333333-3333-4333-8333-333333333333.xml","common:shortDescription":{"@xml:lang":"en","#text":"Synthetic source"}},
        "common:approvalOfOverallCompliance":"Not defined", "common:nomenclatureCompliance":"Not defined",
        "common:methodologicalCompliance":"Not defined", "common:reviewCompliance":"Not defined",
        "common:documentationCompliance":"Not defined", "common:qualityCompliance":"Not defined"}});
    let mut row = data["exchanges"]["exchange"][0].clone();
    row["exchangeDirection"] = json!(direction);
    row["referenceToFlowDataSet"]["@refObjectId"] = json!(flow_id);
    row["referenceToFlowDataSet"]["@version"] = json!(version);
    let mut residual = row.clone();
    residual["@dataSetInternalID"] = json!("1");
    residual["exchangeDirection"] = json!("Output");
    residual["allocations"] =
        json!({"allocation":{"@internalReferenceToCoProduct":"0","@allocatedFraction":"100"}});
    data["exchanges"]["exchange"] = json!([row, residual]);
    let data = &mut flow["flowDataSet"];
    data["flowInformation"]["dataSetInformation"]["common:UUID"] = json!(flow_id);
    data["administrativeInformation"]["publicationAndOwnership"]["common:dataSetVersion"] =
        json!(version);
    data["modellingAndValidation"]["LCIMethod"]["typeOfDataSet"] = json!(kind);
    data["flowProperties"]["flowProperty"]["referenceToFlowPropertyDataSet"]["@refObjectId"] =
        json!("22222222-2222-4222-8222-222222222222");
    data["flowProperties"]["flowProperty"]["referenceToFlowPropertyDataSet"]["@version"] =
        json!(version);
    (process, flow)
}

#[derive(Debug)]
pub struct TidasCommandOutput {
    pub report: Value,
    pub status: ExitStatus,
}

#[derive(Debug, Clone)]
pub struct TidasHandshake {
    pub binary_version: String,
    pub validation_describe: Value,
}

#[must_use]
pub fn binary_path() -> String {
    std::env::var("TIDAS_BIN")
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "tidas".to_owned())
}

#[must_use]
pub fn expected_version() -> String {
    std::env::var("TIDAS_EXPECTED_VERSION")
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| DEFAULT_TIDAS_VERSION.to_owned())
}

fn timeout() -> Duration {
    let seconds = std::env::var("TIDAS_TIMEOUT_SECONDS")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(DEFAULT_TIDAS_TIMEOUT_SECONDS);
    Duration::from_secs(seconds)
}

pub fn handshake() -> anyhow::Result<TidasHandshake> {
    let version = run_json(&["version", "--format", "json", "--progress", "never"])?;
    require_success(&version.report, "version")?;
    let binary_version = version
        .report
        .pointer("/summary/binary_version")
        .and_then(Value::as_str)
        .ok_or_else(|| anyhow::anyhow!("tidas_handshake_invalid: version omitted binary_version"))?
        .to_owned();
    let expected = expected_version();
    if binary_version != expected {
        return Err(anyhow::anyhow!(
            "tidas_version_mismatch: expected {expected}, got {binary_version}"
        ));
    }

    let describe = run_json(&[
        "validate",
        "--describe",
        "--format",
        "json",
        "--progress",
        "never",
    ])?;
    require_success(&describe.report, "validate --describe")?;
    let validation_describe = describe
        .report
        .pointer("/summary/validation_describe")
        .cloned()
        .ok_or_else(|| {
            anyhow::anyhow!(
                "tidas_handshake_invalid: validate --describe omitted validation_describe"
            )
        })?;
    let described_version = validation_describe
        .pointer("/package/version")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            anyhow::anyhow!("tidas_handshake_invalid: validation describe omitted package version")
        })?;
    if described_version != binary_version {
        return Err(anyhow::anyhow!(
            "tidas_version_mismatch: version command reported {binary_version}, validation reported {described_version}"
        ));
    }
    if !validation_describe
        .get("protocols")
        .and_then(Value::as_array)
        .is_some_and(|protocols| {
            protocols
                .iter()
                .any(|protocol| protocol.as_str() == Some(TIDAS_BATCH_PROTOCOL))
        })
        || !validation_describe
            .get("profiles")
            .and_then(Value::as_array)
            .is_some_and(|profiles| {
                profiles
                    .iter()
                    .any(|profile| profile.as_str() == Some(TIDAS_BATCH_PROFILE))
            })
    {
        return Err(anyhow::anyhow!(
            "tidas_protocol_mismatch: {binary_version} does not advertise {TIDAS_BATCH_PROTOCOL}/{TIDAS_BATCH_PROFILE}"
        ));
    }

    Ok(TidasHandshake {
        binary_version,
        validation_describe,
    })
}

pub fn run_json(args: &[&str]) -> anyhow::Result<TidasCommandOutput> {
    run_json_with(
        &binary_path(),
        args,
        timeout(),
        MAX_TIDAS_STDOUT_BYTES,
        MAX_TIDAS_STDERR_BYTES,
    )
}

fn run_json_with(
    program: &str,
    args: &[&str],
    timeout: Duration,
    max_stdout_bytes: usize,
    max_stderr_bytes: usize,
) -> anyhow::Result<TidasCommandOutput> {
    let mut child = Command::new(program)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| {
            format!(
                "tidas_binary_unavailable: failed to start unified Rust tidas binary at {program}"
            )
        })?;
    let stdout_pipe = child
        .stdout
        .take()
        .ok_or_else(|| anyhow::anyhow!("tidas_execution_failed: tidas stdout pipe unavailable"))?;
    let stderr_pipe = child
        .stderr
        .take()
        .ok_or_else(|| anyhow::anyhow!("tidas_execution_failed: tidas stderr pipe unavailable"))?;
    // Drain stdout/stderr concurrently while child runs to avoid OS pipe buffer deadlocks.
    let stdout_thread = thread::spawn(move || read_bounded_prefix(stdout_pipe, max_stdout_bytes));
    let stderr_thread = thread::spawn(move || read_bounded_tail(stderr_pipe, max_stderr_bytes));

    let started = Instant::now();
    let status = match wait_with_timeout(&mut child, timeout, started) {
        Ok(status) => status,
        Err(err) => {
            let _ = stdout_thread.join();
            let _ = stderr_thread.join();
            return Err(err);
        }
    };
    let stdout_capture = stdout_thread
        .join()
        .map_err(|_| anyhow::anyhow!("tidas_execution_failed: tidas stdout reader panicked"))?
        .context("tidas_execution_failed: collect tidas stdout")?;
    let stderr_capture = stderr_thread
        .join()
        .map_err(|_| anyhow::anyhow!("tidas_execution_failed: tidas stderr reader panicked"))?
        .context("tidas_execution_failed: collect tidas stderr")?;
    let stderr = if stderr_capture.truncated {
        utf8_safe_tail(&stderr_capture.bytes)
    } else {
        String::from_utf8_lossy(&stderr_capture.bytes).into_owned()
    };
    if stdout_capture.truncated {
        return Err(anyhow::anyhow!(
            "tidas_report_invalid: tidas stdout exceeded {max_stdout_bytes} bytes (observed {} bytes; stderr: {})",
            stdout_capture.total_bytes,
            stderr.trim()
        ));
    }
    let stdout = String::from_utf8(stdout_capture.bytes)
        .context("tidas_report_invalid: tidas stdout was not UTF-8")?;
    let report: Value = serde_json::from_str(stdout.trim()).with_context(|| {
        format!(
            "tidas_report_invalid: parse tidas operation report (stderr: {})",
            stderr.trim()
        )
    })?;
    validate_operation_report(&report)?;
    if !status.success() && status.code() != Some(2) {
        return Err(anyhow::anyhow!(
            "tidas_execution_failed: exit status {status}; {}",
            diagnostic_summary(&report, stderr.trim())
        ));
    }

    Ok(TidasCommandOutput { report, status })
}

struct BoundedStreamCapture {
    bytes: Vec<u8>,
    total_bytes: u64,
    truncated: bool,
}

fn read_bounded_prefix(
    mut reader: impl Read,
    max_bytes: usize,
) -> std::io::Result<BoundedStreamCapture> {
    let mut bytes = Vec::new();
    let mut total_bytes = 0_u64;
    let mut truncated = false;
    let mut chunk = [0_u8; 8 * 1024];
    loop {
        let count = reader.read(&mut chunk)?;
        if count == 0 {
            break;
        }
        total_bytes = total_bytes.saturating_add(u64::try_from(count).unwrap_or(u64::MAX));
        let remaining = max_bytes.saturating_sub(bytes.len());
        if remaining > 0 {
            let take = count.min(remaining);
            bytes.extend_from_slice(&chunk[..take]);
            if take < count {
                truncated = true;
            }
        } else {
            truncated = true;
        }
    }
    Ok(BoundedStreamCapture {
        bytes,
        total_bytes,
        truncated,
    })
}

fn read_bounded_tail(
    mut reader: impl Read,
    max_bytes: usize,
) -> std::io::Result<BoundedStreamCapture> {
    let mut bytes = Vec::new();
    let mut total_bytes = 0_u64;
    let mut truncated = false;
    let mut chunk = [0_u8; 8 * 1024];
    loop {
        let count = reader.read(&mut chunk)?;
        if count == 0 {
            break;
        }
        total_bytes = total_bytes.saturating_add(u64::try_from(count).unwrap_or(u64::MAX));
        if max_bytes == 0 {
            truncated = true;
            continue;
        }
        if count >= max_bytes {
            bytes.clear();
            bytes.extend_from_slice(&chunk[count - max_bytes..count]);
            truncated = total_bytes > u64::try_from(max_bytes).unwrap_or(u64::MAX);
            continue;
        }
        let overflow = bytes.len().saturating_add(count).saturating_sub(max_bytes);
        if overflow > 0 {
            bytes.drain(..overflow);
            truncated = true;
        }
        bytes.extend_from_slice(&chunk[..count]);
    }
    Ok(BoundedStreamCapture {
        bytes,
        total_bytes,
        truncated,
    })
}

fn utf8_safe_tail(input: &[u8]) -> String {
    let mut start = 0;
    while start < input.len() && (input[start] & 0b1100_0000) == 0b1000_0000 {
        start += 1;
    }
    String::from_utf8_lossy(&input[start..]).into_owned()
}

fn wait_with_timeout(
    child: &mut Child,
    timeout: Duration,
    started: Instant,
) -> anyhow::Result<ExitStatus> {
    loop {
        if let Some(status) = child
            .try_wait()
            .context("tidas_execution_failed: poll tidas process")?
        {
            return Ok(status);
        }
        if started.elapsed() >= timeout {
            let _ = child.kill();
            let _ = child.wait();
            return Err(anyhow::anyhow!(
                "tidas_timeout: unified tidas process exceeded {} seconds",
                timeout.as_secs()
            ));
        }
        thread::sleep(PROCESS_POLL_INTERVAL);
    }
}

fn validate_operation_report(report: &Value) -> anyhow::Result<()> {
    if report.get("schema_version").and_then(Value::as_str) != Some(TIDAS_OPERATION_REPORT_SCHEMA) {
        return Err(anyhow::anyhow!(
            "tidas_report_invalid: expected {TIDAS_OPERATION_REPORT_SCHEMA}"
        ));
    }
    for field in [
        "command",
        "status",
        "exit_class",
        "completeness",
        "summary",
        "diagnostics",
        "artifacts",
        "next_actions",
    ] {
        if report.get(field).is_none() {
            return Err(anyhow::anyhow!(
                "tidas_report_invalid: operation report omitted {field}"
            ));
        }
    }
    Ok(())
}

fn require_success(report: &Value, operation: &str) -> anyhow::Result<()> {
    if report.get("status").and_then(Value::as_str) != Some("succeeded")
        || report.get("exit_class").and_then(Value::as_str) != Some("success")
        || report.get("completeness").and_then(Value::as_str) != Some("complete")
    {
        return Err(anyhow::anyhow!(
            "tidas_handshake_failed: {operation}: {}",
            diagnostic_summary(report, "")
        ));
    }
    Ok(())
}

fn diagnostic_summary(report: &Value, stderr: &str) -> String {
    let diagnostics = report
        .get("diagnostics")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let code = item.get("code").and_then(Value::as_str)?;
                    let message = item.get("message").and_then(Value::as_str)?;
                    Some(format!("{code}: {message}"))
                })
                .collect::<Vec<_>>()
                .join("; ")
        })
        .unwrap_or_default();
    if diagnostics.is_empty() {
        stderr.to_owned()
    } else if stderr.is_empty() {
        diagnostics
    } else {
        format!("{diagnostics}; stderr: {stderr}")
    }
}

pub fn read_jsonl(path: &Path) -> anyhow::Result<Vec<Value>> {
    let mut values = Vec::new();
    visit_jsonl(path, |value| {
        values.push(value);
        Ok(())
    })?;
    Ok(values)
}

pub fn visit_jsonl(
    path: &Path,
    mut visit: impl FnMut(Value) -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    visit_jsonl_raw(path, |value, _raw_line| visit(value))
}

pub fn visit_jsonl_raw(
    path: &Path,
    mut visit: impl FnMut(Value, &[u8]) -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    let file = File::open(path)
        .with_context(|| format!("tidas_spool_missing: open {}", path.display()))?;
    let mut reader = BufReader::new(file);
    let mut raw_line = Vec::new();
    let mut index = 0_usize;
    loop {
        raw_line.clear();
        if reader.read_until(b'\n', &mut raw_line).with_context(|| {
            format!(
                "tidas_spool_invalid: read line {} from {}",
                index + 1,
                path.display()
            )
        })? == 0
        {
            break;
        }
        index += 1;
        let json_bytes = raw_line.strip_suffix(b"\n").unwrap_or(raw_line.as_slice());
        let json_bytes = json_bytes.strip_suffix(b"\r").unwrap_or(json_bytes);
        if json_bytes.iter().all(u8::is_ascii_whitespace) {
            continue;
        }
        let value = serde_json::from_slice(json_bytes).with_context(|| {
            format!(
                "tidas_spool_invalid: parse line {} from {}",
                index,
                path.display()
            )
        })?;
        visit(value, &raw_line)?;
    }
    Ok(())
}

pub fn read_verified_jsonl(path: &Path, expected: &Value) -> anyhow::Result<Vec<Value>> {
    let mut events = Vec::new();
    visit_verified_jsonl(path, expected, |event| {
        events.push(event);
        Ok(())
    })?;
    Ok(events)
}

pub fn visit_verified_jsonl(
    path: &Path,
    expected: &Value,
    mut visit: impl FnMut(Value) -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    let expected_hash = expected
        .get("sha256")
        .and_then(Value::as_str)
        .ok_or_else(|| anyhow::anyhow!("tidas_report_invalid: spool summary omitted sha256"))?;
    let expected_bytes = expected
        .get("bytes")
        .and_then(Value::as_u64)
        .ok_or_else(|| anyhow::anyhow!("tidas_report_invalid: spool summary omitted bytes"))?;
    let expected_events = expected
        .get("event_count")
        .and_then(Value::as_u64)
        .ok_or_else(|| {
            anyhow::anyhow!("tidas_report_invalid: spool summary omitted event_count")
        })?;
    let file = File::open(path)
        .with_context(|| format!("tidas_spool_missing: open {}", path.display()))?;
    let mut reader = BufReader::new(file);
    let mut digest = Sha256::new();
    let mut actual_bytes = 0_u64;
    let mut actual_events = 0_u64;
    let mut line = Vec::new();
    loop {
        line.clear();
        let bytes_read = reader
            .read_until(b'\n', &mut line)
            .with_context(|| format!("tidas_spool_invalid: read {}", path.display()))?;
        if bytes_read == 0 {
            break;
        }
        digest.update(&line);
        actual_bytes = actual_bytes
            .checked_add(
                u64::try_from(bytes_read)
                    .context("tidas_spool_invalid: line byte length does not fit u64")?,
            )
            .ok_or_else(|| anyhow::anyhow!("tidas_spool_invalid: spool byte length overflow"))?;
        let text = std::str::from_utf8(&line)
            .with_context(|| format!("tidas_spool_invalid: non-UTF-8 line in {}", path.display()))?
            .trim();
        if text.is_empty() {
            continue;
        }
        let event = serde_json::from_str(text).with_context(|| {
            format!(
                "tidas_spool_invalid: parse line {} from {}",
                actual_events + 1,
                path.display()
            )
        })?;
        visit(event)?;
        actual_events = actual_events
            .checked_add(1)
            .ok_or_else(|| anyhow::anyhow!("tidas_spool_invalid: event count overflow"))?;
    }
    let actual_hash = format!("{:x}", digest.finalize());
    if actual_hash != expected_hash || actual_bytes != expected_bytes {
        return Err(anyhow::anyhow!(
            "tidas_spool_hash_mismatch: expected {expected_hash}/{expected_bytes}, got {actual_hash}/{actual_bytes}"
        ));
    }
    if actual_events != expected_events {
        return Err(anyhow::anyhow!(
            "tidas_spool_count_mismatch: expected {expected_events}, got {actual_events}"
        ));
    }
    Ok(())
}

pub fn verify_artifact(path: &Path, expected: &Value) -> anyhow::Result<()> {
    let mut file = File::open(path)
        .with_context(|| format!("tidas_spool_missing: open {}", path.display()))?;
    let mut digest = Sha256::new();
    let mut actual_bytes = 0_u64;
    let mut buffer = vec![0_u8; 64 * 1024].into_boxed_slice();
    loop {
        let bytes_read = file
            .read(&mut buffer)
            .with_context(|| format!("tidas_spool_invalid: read {}", path.display()))?;
        if bytes_read == 0 {
            break;
        }
        digest.update(&buffer[..bytes_read]);
        actual_bytes = actual_bytes
            .checked_add(
                u64::try_from(bytes_read)
                    .context("tidas_spool_invalid: artifact byte length does not fit u64")?,
            )
            .ok_or_else(|| anyhow::anyhow!("tidas_spool_invalid: artifact byte length overflow"))?;
    }
    let actual_hash = format!("{:x}", digest.finalize());
    let expected_hash = expected
        .get("sha256")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            anyhow::anyhow!("tidas_report_invalid: artifact reference omitted sha256")
        })?;
    let expected_bytes = expected
        .get("bytes")
        .and_then(Value::as_u64)
        .ok_or_else(|| anyhow::anyhow!("tidas_report_invalid: artifact reference omitted bytes"))?;
    if actual_hash != expected_hash || actual_bytes != expected_bytes {
        return Err(anyhow::anyhow!(
            "tidas_spool_hash_mismatch: expected {expected_hash}/{expected_bytes}, got {actual_hash}/{actual_bytes}"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jsonl_visitor_streams_non_empty_values_in_order() {
        let temp = tempfile::TempDir::new().unwrap();
        let path = temp.path().join("events.jsonl");
        std::fs::write(&path, b"{\"index\":1}\n\n{\"index\":2}\n").unwrap();
        let mut indexes = Vec::new();
        visit_jsonl(&path, |value| {
            indexes.push(value.get("index").and_then(Value::as_u64).unwrap());
            Ok(())
        })
        .unwrap();
        assert_eq!(indexes, vec![1, 2]);
    }

    #[test]
    fn raw_jsonl_visitor_preserves_field_order_and_line_framing() {
        let temp = tempfile::TempDir::new().unwrap();
        let path = temp.path().join("events.jsonl");
        let bytes = b"{\"z\":1,\"a\":2}\n";
        std::fs::write(&path, bytes).unwrap();
        let mut observed = Vec::new();
        visit_jsonl_raw(&path, |value, raw_line| {
            assert_eq!(value.get("z").and_then(Value::as_u64), Some(1));
            observed.extend_from_slice(raw_line);
            Ok(())
        })
        .unwrap();
        assert_eq!(observed, bytes);
    }

    #[test]
    fn operation_report_requires_stable_schema_and_fields() {
        let report = serde_json::json!({
            "schema_version": TIDAS_OPERATION_REPORT_SCHEMA,
            "command": "version",
            "status": "succeeded",
            "exit_class": "success",
            "completeness": "complete",
            "summary": {},
            "diagnostics": [],
            "artifacts": [],
            "next_actions": []
        });
        validate_operation_report(&report).unwrap();
        let mut invalid = report;
        invalid["schema_version"] = Value::String("future".to_owned());
        assert!(validate_operation_report(&invalid).is_err());
    }

    #[test]
    fn binary_defaults_to_unified_command() {
        if std::env::var_os("TIDAS_BIN").is_none() {
            assert_eq!(binary_path(), "tidas");
        }
    }

    #[test]
    fn governed_release_version_is_the_runtime_default() {
        assert_eq!(DEFAULT_TIDAS_VERSION, "0.3.4");
        if std::env::var_os("TIDAS_EXPECTED_VERSION").is_none() {
            assert_eq!(expected_version(), DEFAULT_TIDAS_VERSION);
        }
    }

    #[test]
    #[ignore = "requires an installed release tidas binary selected by TIDAS_BIN"]
    fn release_binary_completes_version_and_protocol_handshake() {
        let handshake = handshake().expect("release tidas handshake");
        assert_eq!(handshake.binary_version, expected_version());
        assert!(
            handshake
                .validation_describe
                .get("asset_fingerprint")
                .and_then(Value::as_str)
                .is_some()
        );
    }

    #[test]
    #[ignore = "requires a prior release binary selected by TIDAS_BIN and expected 0.3.4"]
    fn previous_release_binary_is_rejected_by_exact_version_handshake() {
        let error = handshake().expect_err("prior release must not pass 0.3.4 handshake");
        assert!(error.to_string().contains("tidas_version_mismatch"));
    }

    #[test]
    #[ignore = "requires TIDAS_VALIDATION_REPORT and TIDAS_ISSUE_SPOOL from a real validation run"]
    fn release_issue_spool_verifies_with_streaming_memory() {
        let report_path =
            std::env::var("TIDAS_VALIDATION_REPORT").expect("TIDAS_VALIDATION_REPORT");
        let spool_path = std::env::var("TIDAS_ISSUE_SPOOL").expect("TIDAS_ISSUE_SPOOL");
        let report: Value = serde_json::from_reader(
            File::open(&report_path).expect("open release validation report"),
        )
        .expect("parse release validation report");
        let expected = report
            .pointer("/summary/validation/issue_spool")
            .expect("release validation issue spool summary");
        let mut count = 0_u64;
        visit_verified_jsonl(Path::new(&spool_path), expected, |_| {
            count += 1;
            Ok(())
        })
        .expect("stream-verify release issue spool");
        assert_eq!(
            Some(count),
            expected.get("event_count").and_then(Value::as_u64)
        );
    }

    #[test]
    fn run_json_drains_large_stdout_and_stderr_without_pipe_deadlock() {
        // Emit >256 KiB to both stderr and stdout (far exceeding the 64 KiB OS pipe buffer).
        // Before concurrent pipe draining, waiting for exit first deadlocked until timeout.
        let script = r#"
pad=$(printf '%262144s' '' | tr ' ' 'x')
printf '%s\n' "$pad" >&2
printf '{"schema_version":"tidas.operation-report.v1","command":"ruleset","status":"succeeded","exit_class":"success","completeness":"complete","summary":{"pad":"%s"},"diagnostics":[],"artifacts":[],"next_actions":[]}\n' "$pad"
"#;
        let output = run_json_with(
            "/bin/sh",
            &["-c", script],
            Duration::from_secs(5),
            MAX_TIDAS_STDOUT_BYTES,
            MAX_TIDAS_STDERR_BYTES,
        )
        .expect("large stdout/stderr should drain without deadlocking");
        assert!(output.status.success());
        assert_eq!(
            output
                .report
                .pointer("/summary/pad")
                .and_then(Value::as_str)
                .map(str::len),
            Some(262_144)
        );
    }

    #[test]
    fn run_json_rejects_stdout_exceeding_capture_cap_without_deadlock() {
        let script = r"printf '%131072s' '' | tr ' ' 'a'";
        let err = run_json_with(
            "/bin/sh",
            &["-c", script],
            Duration::from_secs(5),
            4096,
            4096,
        )
        .expect_err("oversized stdout must fail cleanly");
        assert!(
            err.to_string()
                .contains("tidas_report_invalid: tidas stdout exceeded 4096 bytes"),
            "unexpected error: {err:#}"
        );
    }

    #[test]
    fn run_json_kills_timed_out_child_process() {
        let err = run_json_with(
            "/bin/sh",
            &["-c", "sleep 5"],
            Duration::from_millis(150),
            MAX_TIDAS_STDOUT_BYTES,
            MAX_TIDAS_STDERR_BYTES,
        )
        .expect_err("sleeping child must time out");
        assert!(
            err.to_string().contains("tidas_timeout"),
            "unexpected error: {err:#}"
        );
    }
}
