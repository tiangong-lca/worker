use crate::pgbouncer_sqlx::{self as sqlx, PgPool, Row};
use serde_json::Value;
use tracing::{instrument, warn};
use uuid::Uuid;

use crate::{
    artifacts::EncodedArtifact,
    db::AppState,
    package_artifacts::{PackageArtifactUploadMeta, package_artifact_meta_from_encoded},
    package_execution::{
        clear_runtime_export_traversal_cache, execute_export_package, execute_import_package,
    },
    package_retention::{default_package_artifact_retention_days, refresh_import_source_retention},
    package_types::{PackageArtifactKind, PackageJobPayload},
};

/// Package worker continuation after one execution pass.
#[derive(Debug, Clone, PartialEq)]
pub enum PackageJobContinuation {
    /// The package task reached a terminal domain status.
    Complete,
    /// The export task has more reference collection work to process.
    Continue {
        next_payload: PackageJobPayload,
        diagnostics: Value,
    },
}

/// Insert contract for one package artifact row.
#[derive(Debug, Clone)]
pub struct PackageArtifactInsert {
    /// Owning package job id.
    pub job_id: Uuid,
    /// Stored artifact role.
    pub artifact_kind: PackageArtifactKind,
    /// Object storage URL.
    pub artifact_url: String,
    /// Artifact checksum in hex.
    pub artifact_sha256: String,
    /// Artifact byte size.
    pub artifact_byte_size: u64,
    /// Artifact format identifier.
    pub artifact_format: &'static str,
    /// Artifact content type.
    pub content_type: &'static str,
    /// Additional JSON metadata for status APIs.
    pub metadata: Value,
    /// Row status.
    pub status: &'static str,
    /// Retention window in days; `None` leaves `expires_at` unset.
    pub retention_days: Option<i32>,
}

impl PackageArtifactInsert {
    /// Creates a ready artifact row from one prepared upload metadata payload.
    #[must_use]
    pub fn ready(
        job_id: Uuid,
        artifact_kind: PackageArtifactKind,
        artifact_url: String,
        meta: PackageArtifactUploadMeta,
        metadata: Value,
    ) -> Self {
        Self {
            job_id,
            artifact_kind,
            artifact_url,
            artifact_sha256: meta.sha256,
            artifact_byte_size: meta.byte_size,
            artifact_format: meta.format,
            content_type: meta.content_type,
            metadata,
            status: "ready",
            retention_days: Some(default_package_artifact_retention_days(artifact_kind)),
        }
    }

    /// Creates a ready artifact row from one in-memory encoded artifact payload.
    pub fn ready_from_encoded(
        job_id: Uuid,
        artifact_kind: PackageArtifactKind,
        artifact_url: String,
        encoded: &EncodedArtifact,
        metadata: Value,
    ) -> anyhow::Result<Self> {
        let meta = package_artifact_meta_from_encoded(encoded)?;
        Ok(Self::ready(
            job_id,
            artifact_kind,
            artifact_url,
            meta,
            metadata,
        ))
    }
}

/// Inserts one `lca_package_artifacts` row.
#[instrument(skip(pool, insert))]
pub async fn insert_package_artifact(
    pool: &PgPool,
    insert: PackageArtifactInsert,
) -> anyhow::Result<Uuid> {
    let artifact_kind = serde_json::to_value(insert.artifact_kind)?
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("failed to serialize artifact kind"))?
        .to_owned();
    let byte_size = i64::try_from(insert.artifact_byte_size)
        .map_err(|_| anyhow::anyhow!("artifact size exceeds i64"))?;

    let row = sqlx::query(
        r"
        INSERT INTO private.lca_package_artifacts (
            job_id,
            artifact_kind,
            status,
            artifact_url,
            artifact_sha256,
            artifact_byte_size,
            artifact_format,
            content_type,
            metadata,
            expires_at,
            created_at,
            updated_at
        )
        VALUES (
            $1,
            $2,
            $3,
            $4,
            $5,
            $6,
            $7,
            $8,
            $9::jsonb,
            CASE
              WHEN $10::integer IS NULL THEN NULL
              ELSE NOW() + make_interval(days => $10::integer)
            END,
            NOW(),
            NOW()
        )
        ON CONFLICT (job_id, artifact_kind) DO UPDATE
        SET status = EXCLUDED.status,
            artifact_url = EXCLUDED.artifact_url,
            artifact_sha256 = EXCLUDED.artifact_sha256,
            artifact_byte_size = EXCLUDED.artifact_byte_size,
            artifact_format = EXCLUDED.artifact_format,
            content_type = EXCLUDED.content_type,
            metadata = EXCLUDED.metadata,
            expires_at = EXCLUDED.expires_at,
            updated_at = NOW()
        RETURNING id
        ",
    )
    .bind(insert.job_id)
    .bind(artifact_kind)
    .bind(insert.status)
    .bind(insert.artifact_url)
    .bind(insert.artifact_sha256)
    .bind(byte_size)
    .bind(insert.artifact_format)
    .bind(insert.content_type)
    .bind(insert.metadata)
    .bind(insert.retention_days)
    .fetch_one(pool)
    .await?;

    Ok(row.try_get::<Uuid, _>("id")?)
}

/// Marks package request cache row as running for a given job.
#[instrument(skip(pool))]
pub async fn mark_package_request_cache_running(pool: &PgPool, job_id: Uuid) -> anyhow::Result<()> {
    let result = sqlx::query(
        r"
        UPDATE private.lca_package_request_cache
        SET status = 'running',
            updated_at = NOW(),
            last_accessed_at = NOW()
        WHERE job_id = $1
        ",
    )
    .bind(job_id)
    .execute(pool)
    .await;

    match result {
        Ok(_) => Ok(()),
        Err(err) if is_undefined_table(&err) => Ok(()),
        Err(err) => Err(err.into()),
    }
}

/// Marks package request cache row as ready and stores result artifact ids.
#[instrument(skip(pool))]
pub async fn mark_package_request_cache_ready(
    pool: &PgPool,
    job_id: Uuid,
    export_artifact_id: Option<Uuid>,
    report_artifact_id: Option<Uuid>,
) -> anyhow::Result<()> {
    let result = sqlx::query(
        r"
        UPDATE private.lca_package_request_cache
        SET status = 'ready',
            export_artifact_id = $2,
            report_artifact_id = $3,
            error_code = NULL,
            error_message = NULL,
            updated_at = NOW(),
            last_accessed_at = NOW()
        WHERE job_id = $1
        ",
    )
    .bind(job_id)
    .bind(export_artifact_id)
    .bind(report_artifact_id)
    .execute(pool)
    .await;

    match result {
        Ok(_) => Ok(()),
        Err(err) if is_undefined_table(&err) => Ok(()),
        Err(err) => Err(err.into()),
    }
}

/// Marks package request cache row as failed for a given job.
#[instrument(skip(pool))]
pub async fn mark_package_request_cache_failed(
    pool: &PgPool,
    job_id: Uuid,
    error_code: &str,
    error_message: &str,
) -> anyhow::Result<()> {
    let result = sqlx::query(
        r"
        UPDATE private.lca_package_request_cache
        SET status = 'failed',
            error_code = $2,
            error_message = $3,
            updated_at = NOW(),
            last_accessed_at = NOW()
        WHERE job_id = $1
        ",
    )
    .bind(job_id)
    .bind(error_code)
    .bind(error_message)
    .execute(pool)
    .await;

    match result {
        Ok(_) => Ok(()),
        Err(err) if is_undefined_table(&err) => Ok(()),
        Err(err) => Err(err.into()),
    }
}

/// Extracts `job_id` from a typed package payload.
#[must_use]
pub fn extract_package_job_id(payload: &PackageJobPayload) -> Uuid {
    match payload {
        PackageJobPayload::ExportPackage { job_id, .. }
        | PackageJobPayload::ImportPackage { job_id, .. } => *job_id,
    }
}

/// Returns whether one package job error is likely transient and worth retrying.
#[must_use]
pub fn is_retryable_package_job_error(err: &anyhow::Error) -> bool {
    if err.chain().any(|cause| {
        cause
            .downcast_ref::<sqlx::Error>()
            .is_some_and(is_retryable_sqlx_error)
    }) {
        return true;
    }

    let lowered = err.to_string().to_ascii_lowercase();
    lowered.contains("pool timed out while waiting for an open connection")
        || (lowered.contains("error communicating with database")
            && (lowered.contains("at eof")
                || lowered.contains("connection reset by peer")
                || lowered.contains("broken pipe")
                || lowered.contains("connection closed")
                || lowered.contains("unexpected eof")))
}

/// Executes one package payload to completion without re-enqueuing via a legacy queue.
#[instrument(skip(state))]
pub async fn handle_package_job_payload(
    state: &AppState,
    mut payload: PackageJobPayload,
) -> anyhow::Result<()> {
    loop {
        match handle_package_job_payload_once(state, payload).await? {
            PackageJobContinuation::Complete => return Ok(()),
            PackageJobContinuation::Continue { next_payload, .. } => {
                payload = next_payload;
            }
        }
    }
}

/// Executes one package payload pass without assuming a queue backend.
#[instrument(skip(state))]
#[allow(clippy::too_many_lines)]
pub async fn handle_package_job_payload_once(
    state: &AppState,
    payload: PackageJobPayload,
) -> anyhow::Result<PackageJobContinuation> {
    match payload {
        PackageJobPayload::ExportPackage {
            job_id,
            requested_by,
            scope,
            roots,
        } => {
            if let Err(err) = mark_package_request_cache_running(&state.pool, job_id).await {
                warn!(
                    error = %err,
                    job_id = %job_id,
                    "failed to mark package request cache running"
                );
            }

            let outcome =
                match execute_export_package(state, job_id, requested_by, scope, roots.as_slice())
                    .await
                {
                    Ok(outcome) => outcome,
                    Err(err) => {
                        clear_runtime_export_traversal_cache(job_id);
                        return Err(err);
                    }
                };
            if outcome.final_status == "running" {
                Ok(PackageJobContinuation::Continue {
                    next_payload: PackageJobPayload::ExportPackage {
                        job_id,
                        requested_by,
                        scope,
                        roots,
                    },
                    diagnostics: outcome.diagnostics,
                })
            } else {
                if let Err(err) = mark_package_request_cache_ready(
                    &state.pool,
                    job_id,
                    outcome.export_artifact_id,
                    outcome.report_artifact_id,
                )
                .await
                {
                    warn!(
                        error = %err,
                        job_id = %job_id,
                        "failed to mark package request cache ready"
                    );
                }

                clear_runtime_export_traversal_cache(job_id);
                Ok(PackageJobContinuation::Complete)
            }
        }
        PackageJobPayload::ImportPackage {
            job_id,
            requested_by,
            source_artifact_id,
        } => {
            if let Err(err) = mark_package_request_cache_running(&state.pool, job_id).await {
                warn!(
                    error = %err,
                    job_id = %job_id,
                    "failed to mark package request cache running"
                );
            }

            let outcome =
                execute_import_package(state, job_id, requested_by, source_artifact_id).await?;
            if let Err(err) = refresh_import_source_retention(&state.pool, source_artifact_id).await
            {
                warn!(
                    error = %err,
                    job_id = %job_id,
                    source_artifact_id = %source_artifact_id,
                    "failed to refresh import source artifact retention"
                );
            }
            if let Err(err) = mark_package_request_cache_ready(
                &state.pool,
                job_id,
                outcome.export_artifact_id,
                outcome.report_artifact_id,
            )
            .await
            {
                warn!(
                    error = %err,
                    job_id = %job_id,
                    "failed to mark package request cache ready"
                );
            }

            Ok(PackageJobContinuation::Complete)
        }
    }
}

fn is_retryable_sqlx_error(err: &sqlx::Error) -> bool {
    match err {
        sqlx::Error::Io(io_err) => matches!(
            io_err.kind(),
            std::io::ErrorKind::ConnectionReset
                | std::io::ErrorKind::ConnectionAborted
                | std::io::ErrorKind::BrokenPipe
                | std::io::ErrorKind::TimedOut
                | std::io::ErrorKind::UnexpectedEof
        ),
        sqlx::Error::PoolTimedOut
        | sqlx::Error::PoolClosed
        | sqlx::Error::WorkerCrashed
        | sqlx::Error::Protocol(_) => true,
        _ => false,
    }
}

fn is_undefined_table(err: &sqlx::Error) -> bool {
    match err {
        sqlx::Error::Database(db_err) => db_err.code().as_deref() == Some("42P01"),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use anyhow::anyhow;
    use uuid::Uuid;

    use super::{extract_package_job_id, is_retryable_package_job_error};
    use crate::package_types::{PackageExportScope, PackageJobPayload};

    #[test]
    fn extract_job_id_from_typed_export_payload() {
        let payload = PackageJobPayload::ExportPackage {
            job_id: Uuid::nil(),
            requested_by: Uuid::nil(),
            scope: PackageExportScope::CurrentUser,
            roots: Vec::new(),
        };

        assert_eq!(extract_package_job_id(&payload), Uuid::nil());
    }

    #[test]
    fn retryable_package_error_matches_sqlx_pool_timeout() {
        let err = anyhow::Error::new(sqlx::Error::PoolTimedOut);
        assert!(is_retryable_package_job_error(&err));
    }

    #[test]
    fn retryable_package_error_matches_eof_message() {
        let err = anyhow!(
            "error communicating with database: expected to read 9784 bytes, got 6812 bytes at EOF"
        );
        assert!(is_retryable_package_job_error(&err));
    }
}
