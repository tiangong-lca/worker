//! Worker-owned calculation semantics. Other services only store/compare the digest.
use std::sync::OnceLock;

pub const DEFAULT_PROVIDER_LINEAGE_POLICY: &str = "volume-lineage-evidence-v2";
pub const BIOSPHERE_AXIS_POLICY: &str = "flow-version-direction-v1";
pub const SOLVER_SEMANTICS_VERSION: &str = "sparse-signed-flow-balance.v2";

#[must_use]
pub fn descriptor() -> String {
    serde_json::json!({
        "schema": "lca.calculation-contract.v1",
        "engine": "solver-worker",
        "numerical_policy": crate::NUMERICAL_SNAPSHOT_POLICY_VERSION,
        "allocation_semantics": crate::tidas_process_semantics::TIDAS_ALLOCATION_SEMANTICS_VERSION,
        "source_fingerprint_schema": crate::NUMERICAL_SOURCE_FINGERPRINT_SCHEMA,
        "lcia_selection": crate::lcia_nonregional::POLICY,
        "lcia_defaults_sha256": crate::calculation_evidence::sha256_bytes(crate::lcia_nonregional::DEFAULTS),
        "default_provider_lineage_policy": DEFAULT_PROVIDER_LINEAGE_POLICY,
        "biosphere_axis_policy": BIOSPHERE_AXIS_POLICY,
        "solver_semantics": SOLVER_SEMANTICS_VERSION
    }).to_string()
}

#[must_use]
pub fn fingerprint() -> &'static str {
    static FINGERPRINT: OnceLock<String> = OnceLock::new();
    FINGERPRINT.get_or_init(|| crate::calculation_evidence::sha256_bytes(descriptor().as_bytes()))
}

pub fn ensure_current(recorded: Option<&str>) -> anyhow::Result<()> {
    anyhow::ensure!(
        recorded == Some(fingerprint()),
        "calculation_contract_mismatch: rebuild with the requested calculation implementation"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn descriptor_is_stable_and_bound_to_executable_defaults() {
        let descriptor = super::descriptor();
        assert_eq!(
            super::fingerprint(),
            crate::calculation_evidence::sha256_bytes(descriptor.as_bytes())
        );
        let value: serde_json::Value = serde_json::from_str(&descriptor).unwrap();
        assert_eq!(
            value["default_provider_lineage_policy"],
            super::DEFAULT_PROVIDER_LINEAGE_POLICY
        );
        assert_eq!(value["biosphere_axis_policy"], super::BIOSPHERE_AXIS_POLICY);
        assert_eq!(value["solver_semantics"], super::SOLVER_SEMANTICS_VERSION);
        assert_ne!(
            super::fingerprint(),
            "6eeab56848fd76adc35c821825c3a0706cd5a854841f511ff50d6029ff12de36"
        );
        assert_eq!(value["lcia_selection"], crate::lcia_nonregional::POLICY);
        assert_eq!(
            value["lcia_defaults_sha256"],
            crate::calculation_evidence::sha256_bytes(crate::lcia_nonregional::DEFAULTS)
        );
        super::ensure_current(Some(super::fingerprint())).unwrap();
        assert!(super::ensure_current(None).is_err());
        assert!(super::ensure_current(Some("other-implementation")).is_err());
    }
}
