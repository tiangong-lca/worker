//! Shared TIDAS process calculation semantics.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::BuildHasher;

use anyhow::{Context, bail};
use serde_json::Value;

/// Versioned allocation semantics applied before signed-flow linking.
pub const TIDAS_ALLOCATION_SEMANTICS_VERSION: &str = "tidas-reference-allocation-v5";

/// Versioned signed-flow linking semantics applied after allocation.
pub const SIGNED_FLOW_LINK_SEMANTICS_VERSION: &str = "signed-flow-balance-v1";

/// Backward-compatible name for the active allocation semantics identity.
pub const TIDAS_PROCESS_SEMANTICS_VERSION: &str = TIDAS_ALLOCATION_SEMANTICS_VERSION;

// TIDAS `Perc` permits at most three decimal places. Allow a one-unit difference
// in the least-significant percentage digit when checking a closed allocation
// vector (for example, 33.333 + 33.333 + 33.333 = 99.999).
const ALLOCATION_SUM_TOLERANCE: f64 = 0.000_010_000_001;

/// Allocation selected for one process quantitative reference.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TidasAllocationResolution {
    /// The exchange has no `allocations` container.
    Undeclared,
    /// A legacy scalar `allocation: {}` placeholder is treated as undeclared.
    LegacyEmptyUndeclared,
    /// The allocation vector explicitly contains the quantitative reference.
    Explicit { fraction: f64 },
    /// A single targetless full allocation was safely inferred for the unique reference pivot.
    LegacyInferredReference { fraction: f64 },
    /// The closed sparse vector omits the quantitative reference, implying zero.
    SparseZero,
}

impl TidasAllocationResolution {
    /// Effective numeric allocation multiplier for a non-reference exchange.
    #[must_use]
    pub const fn effective_fraction(self) -> f64 {
        match self {
            Self::Undeclared | Self::LegacyEmptyUndeclared => 1.0,
            Self::Explicit { fraction } | Self::LegacyInferredReference { fraction } => fraction,
            Self::SparseZero => 0.0,
        }
    }
}

/// Process-wide interpretation, before reference normalization and flow linking.
#[derive(Debug)]
pub struct TidasProcessAllocation {
    /// One resolution per source exchange, in the original order.
    pub exchanges: Vec<TidasAllocationResolution>,
    /// Explicit Product/Waste targets whose exact Flow revisions must be verified by the caller.
    pub allocation_target_indices: Vec<usize>,
}

/// Resolved allocation vector for one quantitative reference co-product in a multi-output process.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedCoProductAllocation {
    /// Exchange `@dataSetInternalID` of this co-product reference.
    pub reference_internal_id: String,
    /// Zero-based index of this co-product reference exchange in the input `exchanges` slice.
    pub reference_exchange_index: usize,
    /// Per-exchange allocation resolution, in the original `exchanges` order.
    pub exchanges: Vec<TidasAllocationResolution>,
    /// Effective numeric allocation fraction (`0.0..=1.0`) per exchange in original order.
    ///
    /// For this co-product's own reference exchange, the fraction is `1.0`. For other co-product
    /// reference exchanges in `reference_internal_ids`, the fraction is `0.0`. For every
    /// non-reference exchange, the sum across all resolved co-products is verified to conserve
    /// 100.000% within `ALLOCATION_SUM_TOLERANCE`.
    pub fractions: Vec<f64>,
    /// Indices of explicit Product/Waste allocation targets referenced by the process.
    pub allocation_target_indices: Vec<usize>,
}

/// Resolve legacy output shares as one process-wide vector, never as independent
/// exchange multipliers. Canonical vectors remain exchange-specific. This does
/// not modify source documents or synthesize new Process identities.
pub fn resolve_tidas_process_allocations(
    exchanges: &[&Value],
    reference_internal_id: &str,
) -> anyhow::Result<TidasProcessAllocation> {
    let reference_internal_id = reference_internal_id.trim();
    let ids = exchanges
        .iter()
        .map(|exchange| match exchange.get("@dataSetInternalID") {
            Some(Value::String(id)) => Some(id.trim().to_owned()),
            Some(Value::Number(id)) => Some(id.to_string()),
            _ => None,
        })
        .collect::<Vec<_>>();
    let mut all_ids = HashSet::new();
    for id in ids.iter().flatten() {
        if id.is_empty() || !all_ids.insert(id.clone()) {
            bail!("invalid or duplicate exchange internal ID={id}");
        }
    }
    let reference_count = ids
        .iter()
        .filter(|id| id.as_deref() == Some(reference_internal_id))
        .count();
    if reference_internal_id.is_empty() || reference_count != 1 {
        bail!("quantitative reference must identify exactly one Process exchange");
    }
    let ProcessAllocationDeclarations { targets, legacy } =
        collect_process_allocation_declarations(exchanges)?;
    if !targets.is_empty() && !legacy.is_empty() {
        bail!("targeted allocations and legacy output shares must not be mixed in one Process");
    }
    let is_output = |index: usize| {
        exchanges[index]
            .get("exchangeDirection")
            .and_then(Value::as_str)
            .is_some_and(|direction| direction.trim() == "Output")
    };
    if let Some(target) = targets
        .iter()
        .filter(|target| !all_ids.contains(*target))
        .min()
    {
        bail!("allocation target {target} must identify an existing unique exchange");
    }
    for (index, id) in ids.iter().enumerate() {
        if id.as_ref().is_some_and(|id| targets.contains(id))
            && !exchanges[index]
                .get("exchangeDirection")
                .and_then(Value::as_str)
                .is_some_and(|direction| matches!(direction.trim(), "Input" | "Output"))
        {
            bail!(
                "allocation target {} requires Input or Output exchangeDirection",
                id.as_ref().unwrap()
            );
        }
    }
    let allocation_target_indices = ids
        .iter()
        .enumerate()
        .filter(|(_, id)| id.as_ref().is_some_and(|id| targets.contains(id)))
        .map(|(index, _)| index)
        .collect();
    // Preserve the bounded historical full-allocation fallback on Input/treatment
    // exchanges only when no legacy output vector or targeted declaration exists.
    if legacy.iter().any(|(index, _)| is_output(*index)) {
        if legacy.iter().any(|(index, _)| !is_output(*index)) {
            bail!("legacy product shares must be declared on Output exchanges only");
        }
        if legacy.iter().any(|(index, _)| ids[*index].is_none()) {
            bail!("legacy output share is missing its exchange internal ID");
        }
        let sum: f64 = legacy.iter().map(|(_, fraction)| fraction).sum();
        if (sum - 1.0).abs() > ALLOCATION_SUM_TOLERANCE {
            bail!(
                "legacy output shares must sum to 100%; actual sum is {}%",
                sum * 100.0
            );
        }
        // Matches the Model reference-default rule when the reference output has
        // no share. Other product views are materialized upstream, not inferred here.
        let fraction = legacy
            .iter()
            .find(|(index, _)| ids[*index].as_deref() == Some(reference_internal_id))
            .map_or(1.0, |(_, fraction)| *fraction);
        return Ok(TidasProcessAllocation {
            exchanges: vec![TidasAllocationResolution::Explicit { fraction }; exchanges.len()],
            allocation_target_indices,
        });
    }
    let resolutions = exchanges
        .iter()
        .map(|exchange| {
            resolve_tidas_exchange_allocation(
                exchange,
                reference_internal_id,
                &all_ids,
                reference_count,
            )
        })
        .collect::<anyhow::Result<Vec<_>>>()?;
    Ok(TidasProcessAllocation {
        exchanges: resolutions,
        allocation_target_indices,
    })
}

/// Resolves allocation vectors for all `k >= 1` quantitative reference flows in a TIDAS process.
///
/// Returns a deterministic `BTreeMap` keyed by each co-product's trimmed `@dataSetInternalID`.
/// Every non-reference exchange is verified to conserve 100.000% across the declared co-products
/// within `ALLOCATION_SUM_TOLERANCE`; missing, unbalanced, ambiguous, or leaked allocations fail
/// closed. Does not modify source documents or alter single-reference
/// `resolve_tidas_process_allocations` behavior.
pub fn resolve_all_co_product_allocations(
    exchanges: &[&Value],
    reference_internal_ids: &[&str],
) -> anyhow::Result<BTreeMap<String, ResolvedCoProductAllocation>> {
    if reference_internal_ids.is_empty() {
        bail!("co-product allocation requires at least one quantitative reference internal ID");
    }

    let (ids, all_ids) = collect_exchange_internal_ids(exchanges)?;
    let reference_indices = resolve_co_product_reference_indices(&ids, reference_internal_ids)?;
    let reference_exchange_index_set: HashSet<usize> =
        reference_indices.values().copied().collect();
    let co_product_count = reference_indices.len();

    let ProcessAllocationDeclarations { targets, legacy } =
        collect_process_allocation_declarations(exchanges)?;
    if !targets.is_empty() && !legacy.is_empty() {
        bail!("targeted allocations and legacy output shares must not be mixed in one Process");
    }
    let allocation_target_indices =
        validate_explicit_allocation_targets(exchanges, &ids, &all_ids, &targets)?;

    let is_output = |index: usize| {
        exchanges[index]
            .get("exchangeDirection")
            .and_then(Value::as_str)
            .is_some_and(|direction| direction.trim() == "Output")
    };

    let result = if legacy.iter().any(|(index, _)| is_output(*index)) {
        resolve_legacy_co_product_allocations(
            exchanges.len(),
            &ids,
            &legacy,
            is_output,
            &reference_indices,
            &reference_exchange_index_set,
            &allocation_target_indices,
        )?
    } else {
        resolve_targeted_co_product_allocations(
            exchanges,
            &ids,
            &all_ids,
            &reference_indices,
            &reference_exchange_index_set,
            &allocation_target_indices,
        )?
    };

    verify_co_product_conservation(
        &ids,
        &reference_exchange_index_set,
        co_product_count,
        &result,
    )?;

    Ok(result)
}

fn collect_exchange_internal_ids(
    exchanges: &[&Value],
) -> anyhow::Result<(Vec<Option<String>>, HashSet<String>)> {
    let ids = exchanges
        .iter()
        .map(|exchange| match exchange.get("@dataSetInternalID") {
            Some(Value::String(id)) => Some(id.trim().to_owned()),
            Some(Value::Number(id)) => Some(id.to_string()),
            _ => None,
        })
        .collect::<Vec<_>>();
    let mut all_ids = HashSet::new();
    for id in ids.iter().flatten() {
        if id.is_empty() || !all_ids.insert(id.clone()) {
            bail!("invalid or duplicate exchange internal ID={id}");
        }
    }
    Ok((ids, all_ids))
}

fn resolve_co_product_reference_indices(
    ids: &[Option<String>],
    reference_internal_ids: &[&str],
) -> anyhow::Result<BTreeMap<String, usize>> {
    let mut reference_indices = BTreeMap::new();
    for raw_ref_id in reference_internal_ids {
        let ref_id = raw_ref_id.trim();
        if ref_id.is_empty() {
            bail!("quantitative reference internal ID is empty");
        }
        let Some(index) = ids.iter().position(|id| id.as_deref() == Some(ref_id)) else {
            bail!(
                "quantitative reference internal ID {ref_id} must identify an existing Process exchange"
            );
        };
        if reference_indices.insert(ref_id.to_owned(), index).is_some() {
            bail!("duplicate quantitative reference internal ID {ref_id}");
        }
    }
    Ok(reference_indices)
}

fn validate_explicit_allocation_targets(
    exchanges: &[&Value],
    ids: &[Option<String>],
    all_ids: &HashSet<String>,
    targets: &HashSet<String>,
) -> anyhow::Result<Vec<usize>> {
    if let Some(target) = targets
        .iter()
        .filter(|target| !all_ids.contains(*target))
        .min()
    {
        bail!("allocation target {target} must identify an existing unique exchange");
    }
    for (index, id) in ids.iter().enumerate() {
        if let Some(id) = id.as_ref()
            && targets.contains(id)
            && !exchanges[index]
                .get("exchangeDirection")
                .and_then(Value::as_str)
                .is_some_and(|direction| matches!(direction.trim(), "Input" | "Output"))
        {
            bail!("allocation target {id} requires Input or Output exchangeDirection");
        }
    }
    Ok(ids
        .iter()
        .enumerate()
        .filter(|(_, id)| id.as_ref().is_some_and(|id| targets.contains(id)))
        .map(|(index, _)| index)
        .collect())
}

fn resolve_legacy_co_product_allocations<F>(
    exchange_count: usize,
    ids: &[Option<String>],
    legacy: &[(usize, f64)],
    is_output: F,
    reference_indices: &BTreeMap<String, usize>,
    reference_exchange_index_set: &HashSet<usize>,
    allocation_target_indices: &[usize],
) -> anyhow::Result<BTreeMap<String, ResolvedCoProductAllocation>>
where
    F: Fn(usize) -> bool,
{
    if legacy.iter().any(|(index, _)| !is_output(*index)) {
        bail!("legacy product shares must be declared on Output exchanges only");
    }
    if legacy.iter().any(|(index, _)| ids[*index].is_none()) {
        bail!("legacy output share is missing its exchange internal ID");
    }
    let total_sum: f64 = legacy.iter().map(|(_, fraction)| *fraction).sum();
    if !total_sum.is_finite() || (total_sum - 1.0).abs() > ALLOCATION_SUM_TOLERANCE {
        bail!(
            "legacy output shares must sum to 100%; actual sum is {}%",
            total_sum * 100.0
        );
    }

    let legacy_by_index: HashMap<usize, f64> = legacy.iter().copied().collect();
    let co_product_count = reference_indices.len();
    let mut co_product_share_sum = 0.0;
    let mut result = BTreeMap::new();

    for (ref_id, &ref_idx) in reference_indices {
        let share = if co_product_count == 1 {
            legacy_by_index.get(&ref_idx).copied().unwrap_or(1.0)
        } else {
            legacy_by_index.get(&ref_idx).copied().ok_or_else(|| {
                anyhow::anyhow!(
                    "legacy output share is missing for quantitative reference co-product {ref_id}"
                )
            })?
        };
        co_product_share_sum += share;
        let fractions = (0..exchange_count)
            .map(|exchange_index| {
                if exchange_index == ref_idx {
                    1.0
                } else if reference_exchange_index_set.contains(&exchange_index) {
                    0.0
                } else {
                    share
                }
            })
            .collect();
        result.insert(
            ref_id.clone(),
            ResolvedCoProductAllocation {
                reference_internal_id: ref_id.clone(),
                reference_exchange_index: ref_idx,
                exchanges: vec![
                    TidasAllocationResolution::Explicit { fraction: share };
                    exchange_count
                ],
                fractions,
                allocation_target_indices: allocation_target_indices.to_vec(),
            },
        );
    }

    if !co_product_share_sum.is_finite()
        || (co_product_share_sum - 1.0).abs() > ALLOCATION_SUM_TOLERANCE
    {
        bail!(
            "legacy output shares across {co_product_count} quantitative reference co-products must sum to 100%; actual sum is {}%",
            co_product_share_sum * 100.0
        );
    }

    Ok(result)
}

fn resolve_targeted_co_product_allocations(
    exchanges: &[&Value],
    ids: &[Option<String>],
    all_ids: &HashSet<String>,
    reference_indices: &BTreeMap<String, usize>,
    reference_exchange_index_set: &HashSet<usize>,
    allocation_target_indices: &[usize],
) -> anyhow::Result<BTreeMap<String, ResolvedCoProductAllocation>> {
    let co_product_count = reference_indices.len();
    let mut result = BTreeMap::new();

    for (ref_id, &ref_idx) in reference_indices {
        let mut resolutions = Vec::with_capacity(exchanges.len());
        let mut fractions = Vec::with_capacity(exchanges.len());

        for (exchange_index, exchange) in exchanges.iter().enumerate() {
            let resolution =
                resolve_tidas_exchange_allocation(exchange, ref_id, all_ids, co_product_count)?;
            let effective = if exchange_index == ref_idx {
                1.0
            } else if reference_exchange_index_set.contains(&exchange_index) {
                0.0
            } else {
                if co_product_count > 1
                    && matches!(
                        resolution,
                        TidasAllocationResolution::Undeclared
                            | TidasAllocationResolution::LegacyEmptyUndeclared
                    )
                {
                    bail!(
                        "multi-output process requires explicit co-product allocation on non-reference exchange index={exchange_index} (id={})",
                        ids[exchange_index].as_deref().unwrap_or("unknown")
                    );
                }
                resolution.effective_fraction()
            };
            resolutions.push(resolution);
            fractions.push(effective);
        }

        result.insert(
            ref_id.clone(),
            ResolvedCoProductAllocation {
                reference_internal_id: ref_id.clone(),
                reference_exchange_index: ref_idx,
                exchanges: resolutions,
                fractions,
                allocation_target_indices: allocation_target_indices.to_vec(),
            },
        );
    }

    Ok(result)
}

fn verify_co_product_conservation(
    ids: &[Option<String>],
    reference_exchange_index_set: &HashSet<usize>,
    co_product_count: usize,
    resolved: &BTreeMap<String, ResolvedCoProductAllocation>,
) -> anyhow::Result<()> {
    for (exchange_index, id) in ids.iter().enumerate() {
        if reference_exchange_index_set.contains(&exchange_index) {
            continue;
        }
        let sum: f64 = resolved
            .values()
            .map(|allocation| allocation.fractions[exchange_index])
            .sum();
        if !sum.is_finite() || (sum - 1.0).abs() > ALLOCATION_SUM_TOLERANCE {
            bail!(
                "co-product allocations must conserve 100% on non-reference exchange index={exchange_index} (id={}); actual sum across {co_product_count} co-products is {}%",
                id.as_deref().unwrap_or("unknown"),
                sum * 100.0
            );
        }
    }
    Ok(())
}

struct ProcessAllocationDeclarations {
    targets: HashSet<String>,
    legacy: Vec<(usize, f64)>,
}

fn collect_process_allocation_declarations(
    exchanges: &[&Value],
) -> anyhow::Result<ProcessAllocationDeclarations> {
    let mut targets = HashSet::new();
    let mut legacy = Vec::new();
    for (index, exchange) in exchanges.iter().enumerate() {
        let Some(container) = exchange.get("allocations") else {
            continue;
        };
        let allocation = container
            .as_object()
            .context("allocations must be an object")?
            .get("allocation")
            .context("allocations.allocation is missing")?;
        if allocation
            .as_object()
            .is_some_and(serde_json::Map::is_empty)
        {
            continue;
        }
        let entries = match allocation {
            Value::Object(_) => vec![allocation],
            Value::Array(entries) if !entries.is_empty() => entries.iter().collect(),
            _ => bail!("allocations.allocation must be a non-empty object or array"),
        };
        for entry in &entries {
            let entry = entry
                .as_object()
                .context("allocation entry must be an object")?;
            if let Some(target) = entry.get("@internalReferenceToCoProduct") {
                let target = target
                    .as_str()
                    .map(str::trim)
                    .filter(|id| !id.is_empty())
                    .context("allocation target must be a non-empty internal ID")?;
                targets.insert(target.to_owned());
            } else {
                if entries.len() != 1 {
                    bail!("multiple-entry targetless allocation is ambiguous");
                }
                let value = entry
                    .get("@allocatedFraction")
                    .context("targetless allocation fraction is missing")?;
                let canonical = value.as_str().map(|text| {
                    Value::String(
                        text.trim()
                            .strip_suffix('%')
                            .unwrap_or(text.trim())
                            .trim()
                            .to_owned(),
                    )
                });
                legacy.push((
                    index,
                    parse_tidas_perc(canonical.as_ref().unwrap_or(value))?,
                ));
            }
        }
    }
    Ok(ProcessAllocationDeclarations { targets, legacy })
}

/// Resolves one exchange allocation for the process quantitative reference.
///
/// TIDAS stores `@allocatedFraction` as `Perc`, so both JSON strings and numbers
/// are interpreted as percentages and divided by 100. A declared allocation is
/// accepted only when its object/array is non-empty, every target is a unique
/// known exchange, every fraction is finite and within 0..=100, and the complete
/// vector sums to 100% within the three-decimal `Perc` tolerance. Two bounded
/// legacy shapes are normalized: a scalar empty object is undeclared, and one
/// targetless full allocation is attributed to the quantitative reference only
/// when the reference internal ID uniquely resolves to one Process exchange.
pub fn resolve_tidas_exchange_allocation<S: BuildHasher>(
    exchange: &Value,
    reference_internal_id: &str,
    valid_exchange_internal_ids: &HashSet<String, S>,
    reference_exchange_count: usize,
) -> anyhow::Result<TidasAllocationResolution> {
    let reference_internal_id = reference_internal_id.trim();
    if reference_internal_id.is_empty() {
        bail!("quantitative reference internal ID is empty");
    }

    let Some(allocations) = exchange.get("allocations") else {
        return Ok(TidasAllocationResolution::Undeclared);
    };
    let allocations = allocations
        .as_object()
        .context("allocations must be an object")?;
    let allocation = allocations
        .get("allocation")
        .context("allocations.allocation is missing")?;

    if allocation
        .as_object()
        .is_some_and(serde_json::Map::is_empty)
    {
        return Ok(TidasAllocationResolution::LegacyEmptyUndeclared);
    }

    let entries = match allocation {
        Value::Object(_) => vec![allocation],
        Value::Array(entries) if !entries.is_empty() => entries.iter().collect(),
        Value::Array(_) => bail!("allocations.allocation must not be an empty array"),
        _ => bail!("allocations.allocation must be an object or array"),
    };

    if entries.len() == 1 {
        let entry = entries[0]
            .as_object()
            .context("allocations.allocation[0] must be an object")?;
        if !entry.contains_key("@internalReferenceToCoProduct") {
            if reference_exchange_count != 1
                || !valid_exchange_internal_ids.contains(reference_internal_id)
            {
                bail!(
                    "targetless allocation can only be inferred when the quantitative reference uniquely identifies one Process exchange"
                );
            }
            let raw_fraction = entry.get("@allocatedFraction").context(
                "allocations.allocation[0].@allocatedFraction is missing for targetless allocation",
            )?;
            let fraction = parse_legacy_targetless_full_fraction(raw_fraction).context(
                "invalid allocations.allocation[0].@allocatedFraction for targetless allocation",
            )?;
            return Ok(TidasAllocationResolution::LegacyInferredReference { fraction });
        }
    }

    let mut seen_targets = HashSet::with_capacity(entries.len());
    let mut selected_fraction = None;
    let mut fraction_sum = 0.0;

    for (index, entry) in entries.into_iter().enumerate() {
        let entry = entry
            .as_object()
            .with_context(|| format!("allocations.allocation[{index}] must be an object"))?;
        let target = entry
            .get("@internalReferenceToCoProduct")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|target| !target.is_empty())
            .with_context(|| {
                format!(
                    "allocations.allocation[{index}].@internalReferenceToCoProduct is missing or invalid"
                )
            })?;

        if !valid_exchange_internal_ids.contains(target) {
            bail!(
                "allocations.allocation[{index}] references unknown exchange internal ID {target}"
            );
        }
        if !seen_targets.insert(target.to_owned()) {
            bail!("duplicate allocation target internal ID {target}");
        }

        let raw_fraction = entry.get("@allocatedFraction").with_context(|| {
            format!("allocations.allocation[{index}].@allocatedFraction is missing")
        })?;
        let fraction = parse_tidas_perc(raw_fraction).with_context(|| {
            format!("invalid allocations.allocation[{index}].@allocatedFraction")
        })?;
        fraction_sum += fraction;
        if !fraction_sum.is_finite() {
            bail!("allocation fraction sum is non-finite");
        }

        if target == reference_internal_id {
            selected_fraction = Some(fraction);
        }
    }

    if (fraction_sum - 1.0).abs() > ALLOCATION_SUM_TOLERANCE {
        bail!(
            "allocation fractions must sum to 100%; actual sum is {}%",
            fraction_sum * 100.0
        );
    }

    Ok(
        selected_fraction.map_or(TidasAllocationResolution::SparseZero, |fraction| {
            TidasAllocationResolution::Explicit { fraction }
        }),
    )
}

/// Returns the exchange amount value used for calculation, in TIDAS precedence.
#[must_use]
pub fn preferred_calculation_amount_value(exchange: &Value) -> Option<&Value> {
    exchange
        .get("resultingAmount")
        .or_else(|| exchange.get("meanAmount"))
        .or_else(|| exchange.get("meanValue"))
}

fn parse_tidas_perc(value: &Value) -> anyhow::Result<f64> {
    let percentage = match value {
        Value::String(text) => {
            let trimmed = text.trim();
            if trimmed.is_empty() {
                bail!("percentage is empty");
            }
            if trimmed.contains('%') {
                bail!("percentage must not include a percent sign");
            }
            trimmed
                .parse::<f64>()
                .context("percentage string is not numeric")?
        }
        Value::Number(number) => number
            .as_f64()
            .context("percentage number cannot be represented as f64")?,
        _ => bail!("percentage must be a string or number"),
    };

    if !percentage.is_finite() {
        bail!("percentage is non-finite");
    }
    if !(0.0..=100.0).contains(&percentage) {
        bail!("percentage must be within 0..=100");
    }
    Ok(percentage / 100.0)
}

fn parse_legacy_targetless_full_fraction(value: &Value) -> anyhow::Result<f64> {
    if value.as_str().is_some_and(|text| text.trim() == "100%") {
        return Ok(1.0);
    }

    let fraction = parse_tidas_perc(value)?;
    if fraction.to_bits() != 1.0_f64.to_bits() {
        bail!("targetless allocation fraction must be exactly 100%");
    }
    Ok(1.0)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use serde_json::{Value, json};

    use super::{
        SIGNED_FLOW_LINK_SEMANTICS_VERSION, TIDAS_ALLOCATION_SEMANTICS_VERSION,
        TIDAS_PROCESS_SEMANTICS_VERSION, TidasAllocationResolution,
        preferred_calculation_amount_value,
        resolve_tidas_exchange_allocation as resolve_tidas_exchange_allocation_with_count,
    };

    fn outputs(ids: &[&str]) -> HashSet<String> {
        ids.iter().map(|id| (*id).to_owned()).collect()
    }

    fn resolve_tidas_exchange_allocation(
        exchange: &Value,
        reference_internal_id: &str,
        valid_exchange_internal_ids: &HashSet<String>,
    ) -> anyhow::Result<TidasAllocationResolution> {
        resolve_tidas_exchange_allocation_with_count(
            exchange,
            reference_internal_id,
            valid_exchange_internal_ids,
            usize::from(valid_exchange_internal_ids.contains(reference_internal_id)),
        )
    }

    fn assert_fraction(resolution: TidasAllocationResolution, expected: f64) {
        let TidasAllocationResolution::Explicit { fraction } = resolution else {
            panic!("expected explicit allocation, got {resolution:?}");
        };
        assert!((fraction - expected).abs() <= f64::EPSILON);
    }

    fn process_allocations(
        rows: &Value,
        reference: &str,
    ) -> anyhow::Result<super::TidasProcessAllocation> {
        super::resolve_tidas_process_allocations(
            &rows.as_array().unwrap().iter().collect::<Vec<_>>(),
            reference,
        )
    }

    fn legacy_process() -> Value {
        json!([
            {"@dataSetInternalID":"a", "exchangeDirection":"Output", "allocations":{"allocation":{"@allocatedFraction":"70%"}}},
            {"@dataSetInternalID":"b", "exchangeDirection":"Output", "allocations":{"allocation":[{"@allocatedFraction":30}]}},
            {"@dataSetInternalID":"input", "exchangeDirection":"Input"},
            {"@dataSetInternalID":"emission", "exchangeDirection":"Output"}
        ])
    }

    #[test]
    fn process_legacy_shares_apply_to_every_exchange_without_mutating_source() {
        let rows = legacy_process();
        let original = rows.clone();
        for (reference, expected) in [("a", 0.7), ("b", 0.3)] {
            let result = process_allocations(&rows, reference).unwrap();
            for resolved in result.exchanges {
                assert_fraction(resolved, expected);
            }
            assert_eq!(result.allocation_target_indices, [] as [usize; 0]);
        }
        assert_eq!(rows, original);
    }

    #[test]
    fn process_legacy_reference_default_zero_and_rounding_are_preserved() {
        let mut rows = legacy_process();
        rows[0]["allocations"]["allocation"]["@allocatedFraction"] = json!(0);
        rows[1]["allocations"]["allocation"][0]["@allocatedFraction"] = json!(100);
        assert_fraction(process_allocations(&rows, "a").unwrap().exchanges[2], 0.0);
        assert_fraction(
            process_allocations(&rows, "emission").unwrap().exchanges[2],
            1.0,
        );
        rows[0]["allocations"]["allocation"]["@allocatedFraction"] = json!(33.333);
        rows[1]["allocations"]["allocation"][0]["@allocatedFraction"] = json!(66.666);
        assert!(process_allocations(&rows, "a").is_ok());
    }

    #[test]
    fn process_legacy_invalid_or_mixed_declarations_fail_closed() {
        for fraction in [
            json!(""),
            json!("NaN"),
            json!("70%%"),
            json!(-1),
            json!(101),
            json!(69),
        ] {
            let mut rows = legacy_process();
            rows[0]["allocations"]["allocation"]["@allocatedFraction"] = fraction;
            assert!(process_allocations(&rows, "a").is_err(), "{rows}");
        }
        let mut rows = legacy_process();
        rows[2]["allocations"] =
            json!({"allocation":{"@internalReferenceToCoProduct":"a", "@allocatedFraction":100}});
        assert!(
            process_allocations(&rows, "a")
                .unwrap_err()
                .to_string()
                .contains("mixed")
        );
        rows[2]["allocations"] = json!({"allocation":{"@allocatedFraction":100}});
        assert!(process_allocations(&rows, "a").is_err());
        let mut rows = legacy_process();
        rows[1]["exchangeDirection"] = json!("Input");
        assert!(process_allocations(&rows, "a").is_err());
    }

    #[test]
    fn process_targeted_vectors_validate_either_direction_targets_and_keep_sparse_defaults() {
        let mut rows = legacy_process();
        rows[0].as_object_mut().unwrap().remove("allocations");
        rows[1].as_object_mut().unwrap().remove("allocations");
        rows[2]["allocations"] =
            json!({"allocation":{"@internalReferenceToCoProduct":"b", "@allocatedFraction":100}});
        let result = process_allocations(&rows, "a").unwrap();
        assert_eq!(result.exchanges[2], TidasAllocationResolution::SparseZero);
        assert_eq!(result.exchanges[3], TidasAllocationResolution::Undeclared);
        assert_eq!(result.allocation_target_indices, vec![1]);
        rows[2]["allocations"]["allocation"]["@internalReferenceToCoProduct"] = json!("input");
        assert_eq!(
            process_allocations(&rows, "input")
                .unwrap()
                .allocation_target_indices,
            vec![2]
        );
        rows[2]["allocations"]["allocation"]["@internalReferenceToCoProduct"] = json!("missing");
        assert!(process_allocations(&rows, "a").is_err());
    }

    #[test]
    fn explicit_targets_reject_missing_duplicate_and_invalid_direction_identities() {
        let rows = json!([
            {"@dataSetInternalID":"ref", "exchangeDirection":"Input"},
            {"@dataSetInternalID":"residual", "exchangeDirection":"Output",
             "allocations":{"allocation":{"@internalReferenceToCoProduct":"ref", "@allocatedFraction":100}}}
        ]);
        assert!(process_allocations(&rows, "ref").is_ok());
        for direction in [json!(null), json!("unknown"), json!("output")] {
            let mut invalid = rows.clone();
            invalid[0]["exchangeDirection"] = direction;
            assert!(
                process_allocations(&invalid, "ref")
                    .unwrap_err()
                    .to_string()
                    .contains("exchangeDirection")
            );
        }
        let mut duplicate = rows.clone();
        duplicate[1]["@dataSetInternalID"] = json!("ref");
        assert!(
            process_allocations(&duplicate, "ref")
                .unwrap_err()
                .to_string()
                .contains("duplicate")
        );
        let mut missing = rows;
        missing[0]
            .as_object_mut()
            .unwrap()
            .remove("@dataSetInternalID");
        assert!(
            process_allocations(&missing, "residual")
                .unwrap_err()
                .to_string()
                .contains("existing unique")
        );
    }

    #[test]
    fn process_input_reference_and_bounded_legacy_full_fallback_remain_valid() {
        let rows = json!([
            {"@dataSetInternalID":"input", "exchangeDirection":"Input"},
            {"@dataSetInternalID":"emission", "exchangeDirection":"Output"}
        ]);
        assert_eq!(
            process_allocations(&rows, "input").unwrap().exchanges[0],
            TidasAllocationResolution::Undeclared
        );
        let mut rows = rows;
        rows[0]["allocations"] = json!({"allocation":{"@allocatedFraction":"100%"}});
        assert!(matches!(
            process_allocations(&rows, "input").unwrap().exchanges[0],
            TidasAllocationResolution::LegacyInferredReference { .. }
        ));
        rows[0]["allocations"]["allocation"]["@allocatedFraction"] = json!(70);
        assert!(process_allocations(&rows, "input").is_err());
    }

    #[test]
    fn semantics_version_is_stable() {
        assert_eq!(
            TIDAS_PROCESS_SEMANTICS_VERSION,
            "tidas-reference-allocation-v5"
        );
        assert_eq!(
            TIDAS_ALLOCATION_SEMANTICS_VERSION,
            "tidas-reference-allocation-v5"
        );
        assert_eq!(SIGNED_FLOW_LINK_SEMANTICS_VERSION, "signed-flow-balance-v1");
    }

    #[test]
    fn missing_allocations_container_is_undeclared() {
        let resolution = resolve_tidas_exchange_allocation(&json!({}), "1", &outputs(&["1"]))
            .expect("resolve undeclared");
        assert_eq!(resolution, TidasAllocationResolution::Undeclared);
    }

    #[test]
    fn scalar_empty_allocation_is_legacy_undeclared() {
        let resolution = resolve_tidas_exchange_allocation(
            &json!({ "allocations": { "allocation": {} } }),
            "1",
            &outputs(&["1"]),
        )
        .expect("resolve legacy empty placeholder");
        assert_eq!(resolution, TidasAllocationResolution::LegacyEmptyUndeclared);
    }

    #[test]
    fn targetless_full_allocation_is_inferred_for_the_unique_reference_exchange() {
        for fraction in [json!("100"), json!("100.000"), json!(100), json!("100%")] {
            let exchange = json!({
                "allocations": {
                    "allocation": { "@allocatedFraction": fraction }
                }
            });
            let resolution = resolve_tidas_exchange_allocation(&exchange, "1", &outputs(&["1"]))
                .expect("infer targetless full allocation");
            let TidasAllocationResolution::LegacyInferredReference { fraction } = resolution else {
                panic!("expected legacy inferred allocation, got {resolution:?}");
            };
            assert!((fraction - 1.0).abs() <= f64::EPSILON);
        }
    }

    #[test]
    fn one_element_targetless_array_is_inferred_when_unambiguous() {
        let exchange = json!({
            "allocations": {
                "allocation": [{ "@allocatedFraction": "100" }]
            }
        });
        let resolution = resolve_tidas_exchange_allocation(&exchange, "1", &outputs(&["1"]))
            .expect("infer one targetless array entry");
        assert_eq!(
            resolution,
            TidasAllocationResolution::LegacyInferredReference { fraction: 1.0 }
        );
    }

    #[test]
    fn targetless_allocation_requires_exactly_one_reference_exchange() {
        let exchange = json!({
            "allocations": {
                "allocation": { "@allocatedFraction": "100" }
            }
        });
        let valid_outputs = outputs(&["1"]);

        for reference_exchange_count in [0, 2] {
            let error = resolve_tidas_exchange_allocation_with_count(
                &exchange,
                "1",
                &valid_outputs,
                reference_exchange_count,
            )
            .expect_err("reject non-unique reference exchange");
            assert!(error.to_string().contains("uniquely identifies"));
        }

        let error = resolve_tidas_exchange_allocation_with_count(&exchange, "2", &valid_outputs, 1)
            .expect_err("reject unique output that is not the reference");
        assert!(error.to_string().contains("quantitative reference"));
    }

    #[test]
    fn targetless_non_full_or_malformed_allocations_are_rejected() {
        for fraction in [
            Some(json!("0")),
            Some(json!("1.5")),
            Some(json!("60")),
            Some(json!("94%")),
            Some(json!("99.999")),
            Some(json!("")),
            None,
        ] {
            let mut entry = serde_json::Map::new();
            if let Some(fraction) = fraction {
                entry.insert("@allocatedFraction".to_owned(), fraction);
            } else {
                entry.insert("legacyNote".to_owned(), json!(true));
            }
            let exchange = json!({
                "allocations": {
                    "allocation": Value::Object(entry)
                }
            });
            assert!(resolve_tidas_exchange_allocation(&exchange, "1", &outputs(&["1"])).is_err());
        }
    }

    #[test]
    fn targetless_reference_inference_does_not_depend_on_other_exchange_directions() {
        let multiple_exchanges = json!({
            "allocations": {
                "allocation": { "@allocatedFraction": "100" }
            }
        });
        assert_eq!(
            resolve_tidas_exchange_allocation(&multiple_exchanges, "1", &outputs(&["1", "2"]))
                .expect("infer unique reference among multiple exchanges"),
            TidasAllocationResolution::LegacyInferredReference { fraction: 1.0 }
        );
    }

    #[test]
    fn multiple_targetless_entries_remain_invalid() {
        let multiple_entries = json!({
            "allocations": {
                "allocation": [
                    { "@allocatedFraction": "60" },
                    { "@allocatedFraction": "40" }
                ]
            }
        });
        assert!(
            resolve_tidas_exchange_allocation(&multiple_entries, "1", &outputs(&["1"])).is_err()
        );
    }

    #[test]
    fn object_allocation_resolves_explicit_reference() {
        let exchange = json!({
            "allocations": {
                "allocation": {
                    "@internalReferenceToCoProduct": "1",
                    "@allocatedFraction": "100.000"
                }
            }
        });
        let resolution = resolve_tidas_exchange_allocation(&exchange, "1", &outputs(&["1"]))
            .expect("resolve object");
        assert_fraction(resolution, 1.0);
    }

    #[test]
    fn string_half_percent_is_divided_by_one_hundred() {
        let exchange = json!({
            "allocations": {
                "allocation": [
                    {
                        "@internalReferenceToCoProduct": "1",
                        "@allocatedFraction": "0.500"
                    },
                    {
                        "@internalReferenceToCoProduct": "2",
                        "@allocatedFraction": "99.500"
                    }
                ]
            }
        });
        let resolution = resolve_tidas_exchange_allocation(&exchange, "1", &outputs(&["1", "2"]))
            .expect("resolve half percent");
        assert_fraction(resolution, 0.005);
    }

    #[test]
    fn numeric_one_percent_is_divided_by_one_hundred() {
        let exchange = json!({
            "allocations": {
                "allocation": [
                    {
                        "@internalReferenceToCoProduct": "1",
                        "@allocatedFraction": 1
                    },
                    {
                        "@internalReferenceToCoProduct": "2",
                        "@allocatedFraction": 99
                    }
                ]
            }
        });
        let resolution = resolve_tidas_exchange_allocation(&exchange, "1", &outputs(&["1", "2"]))
            .expect("resolve one percent");
        assert_fraction(resolution, 0.01);
    }

    #[test]
    fn array_selects_reference_target_independent_of_order() {
        let forward = json!({
            "allocations": {
                "allocation": [
                    {
                        "@internalReferenceToCoProduct": "1",
                        "@allocatedFraction": "60.000"
                    },
                    {
                        "@internalReferenceToCoProduct": "2",
                        "@allocatedFraction": "40.000"
                    }
                ]
            }
        });
        let reversed = json!({
            "allocations": {
                "allocation": [
                    {
                        "@internalReferenceToCoProduct": "2",
                        "@allocatedFraction": "40.000"
                    },
                    {
                        "@internalReferenceToCoProduct": "1",
                        "@allocatedFraction": "60.000"
                    }
                ]
            }
        });
        let valid_outputs = outputs(&["1", "2"]);

        assert_fraction(
            resolve_tidas_exchange_allocation(&forward, "1", &valid_outputs)
                .expect("resolve forward A"),
            0.6,
        );
        assert_fraction(
            resolve_tidas_exchange_allocation(&reversed, "1", &valid_outputs)
                .expect("resolve reversed A"),
            0.6,
        );
        assert_fraction(
            resolve_tidas_exchange_allocation(&forward, "2", &valid_outputs).expect("resolve B"),
            0.4,
        );
    }

    #[test]
    fn closed_vector_without_reference_is_sparse_zero() {
        let exchange = json!({
            "allocations": {
                "allocation": {
                    "@internalReferenceToCoProduct": "2",
                    "@allocatedFraction": "100.000"
                }
            }
        });
        let resolution = resolve_tidas_exchange_allocation(&exchange, "1", &outputs(&["1", "2"]))
            .expect("resolve sparse zero");
        assert_eq!(resolution, TidasAllocationResolution::SparseZero);
    }

    #[test]
    fn explicit_zero_for_reference_is_valid() {
        let exchange = json!({
            "allocations": {
                "allocation": [
                    {
                        "@internalReferenceToCoProduct": "1",
                        "@allocatedFraction": "0"
                    },
                    {
                        "@internalReferenceToCoProduct": "2",
                        "@allocatedFraction": "100"
                    }
                ]
            }
        });
        let resolution = resolve_tidas_exchange_allocation(&exchange, "1", &outputs(&["1", "2"]))
            .expect("resolve explicit zero");
        assert_fraction(resolution, 0.0);
    }

    #[test]
    fn three_decimal_rounding_tolerance_accepts_99_999_percent() {
        let exchange = json!({
            "allocations": {
                "allocation": [
                    {
                        "@internalReferenceToCoProduct": "1",
                        "@allocatedFraction": "33.333"
                    },
                    {
                        "@internalReferenceToCoProduct": "2",
                        "@allocatedFraction": "33.333"
                    },
                    {
                        "@internalReferenceToCoProduct": "3",
                        "@allocatedFraction": "33.333"
                    }
                ]
            }
        });
        let resolution =
            resolve_tidas_exchange_allocation(&exchange, "1", &outputs(&["1", "2", "3"]))
                .expect("accept three-decimal rounding");
        assert_fraction(resolution, 0.333_33);
    }

    #[test]
    fn duplicate_target_is_rejected() {
        let exchange = json!({
            "allocations": {
                "allocation": [
                    {
                        "@internalReferenceToCoProduct": "1",
                        "@allocatedFraction": "60"
                    },
                    {
                        "@internalReferenceToCoProduct": "1",
                        "@allocatedFraction": "40"
                    }
                ]
            }
        });
        let error = resolve_tidas_exchange_allocation(&exchange, "1", &outputs(&["1"]))
            .expect_err("reject duplicate target");
        assert!(error.to_string().contains("duplicate"));
    }

    #[test]
    fn unknown_target_is_rejected() {
        let exchange = json!({
            "allocations": {
                "allocation": {
                    "@internalReferenceToCoProduct": "2",
                    "@allocatedFraction": "100"
                }
            }
        });
        let error = resolve_tidas_exchange_allocation(&exchange, "1", &outputs(&["1"]))
            .expect_err("reject unknown target");
        assert!(error.to_string().contains("unknown exchange"));
    }

    #[test]
    fn empty_array_is_rejected() {
        let exchange = json!({ "allocations": { "allocation": [] } });
        let error = resolve_tidas_exchange_allocation(&exchange, "1", &outputs(&["1"]))
            .expect_err("reject empty array");
        assert!(error.to_string().contains("empty array"));
    }

    #[test]
    fn malformed_allocation_shapes_and_fields_are_rejected() {
        let cases = [
            json!({ "allocations": {} }),
            json!({ "allocations": { "allocation": "100" } }),
            json!({ "allocations": { "allocation": [{}] } }),
            json!({
                "allocations": {
                    "allocation": {
                        "@internalReferenceToCoProduct": null,
                        "@allocatedFraction": "100"
                    }
                }
            }),
            json!({
                "allocations": {
                    "allocation": {
                        "@internalReferenceToCoProduct": "",
                        "@allocatedFraction": "100"
                    }
                }
            }),
            json!({
                "allocations": {
                    "allocation": {
                        "@internalReferenceToCoProduct": "1"
                    }
                }
            }),
        ];

        for exchange in cases {
            assert!(resolve_tidas_exchange_allocation(&exchange, "1", &outputs(&["1"])).is_err());
        }
    }

    #[test]
    fn allocation_sum_mismatch_is_rejected() {
        let exchange = json!({
            "allocations": {
                "allocation": [
                    {
                        "@internalReferenceToCoProduct": "1",
                        "@allocatedFraction": "60"
                    },
                    {
                        "@internalReferenceToCoProduct": "2",
                        "@allocatedFraction": "30"
                    }
                ]
            }
        });
        let error = resolve_tidas_exchange_allocation(&exchange, "1", &outputs(&["1", "2"]))
            .expect_err("reject sum mismatch");
        assert!(error.to_string().contains("sum to 100%"));
    }

    #[test]
    fn percent_sign_is_rejected() {
        let exchange = json!({
            "allocations": {
                "allocation": {
                    "@internalReferenceToCoProduct": "1",
                    "@allocatedFraction": "100%"
                }
            }
        });
        let error = resolve_tidas_exchange_allocation(&exchange, "1", &outputs(&["1"]))
            .expect_err("reject percent sign");
        assert!(format!("{error:#}").contains("percent sign"));
    }

    #[test]
    fn non_finite_and_out_of_range_percentages_are_rejected() {
        for fraction in [
            json!("NaN"),
            json!("Infinity"),
            json!("-0.001"),
            json!("100.001"),
        ] {
            let exchange = json!({
                "allocations": {
                    "allocation": {
                        "@internalReferenceToCoProduct": "1",
                        "@allocatedFraction": fraction
                    }
                }
            });
            assert!(resolve_tidas_exchange_allocation(&exchange, "1", &outputs(&["1"])).is_err());
        }
    }

    #[test]
    fn preferred_amount_uses_resulting_then_mean_then_legacy_mean_value() {
        let all = json!({
            "resultingAmount": "3",
            "meanAmount": "2",
            "meanValue": "1"
        });
        let mean = json!({ "meanAmount": "2", "meanValue": "1" });
        let legacy = json!({ "meanValue": "1" });

        assert_eq!(
            preferred_calculation_amount_value(&all),
            Some(&Value::String("3".to_owned()))
        );
        assert_eq!(
            preferred_calculation_amount_value(&mean),
            Some(&Value::String("2".to_owned()))
        );
        assert_eq!(
            preferred_calculation_amount_value(&legacy),
            Some(&Value::String("1".to_owned()))
        );
        assert_eq!(preferred_calculation_amount_value(&json!({})), None);
    }

    fn all_co_product_allocations(
        rows: &Value,
        references: &[&str],
    ) -> anyhow::Result<std::collections::BTreeMap<String, super::ResolvedCoProductAllocation>>
    {
        super::resolve_all_co_product_allocations(
            &rows.as_array().unwrap().iter().collect::<Vec<_>>(),
            references,
        )
    }

    #[test]
    fn multi_output_two_co_product_physical_allocation_conserves_100_percent() {
        let rows = json!([
            {"@dataSetInternalID": "1", "exchangeDirection": "Output"},
            {"@dataSetInternalID": "2", "exchangeDirection": "Output"},
            {
                "@dataSetInternalID": "3",
                "exchangeDirection": "Input",
                "allocations": {
                    "allocation": [
                        {"@internalReferenceToCoProduct": "1", "@allocatedFraction": "60.000"},
                        {"@internalReferenceToCoProduct": "2", "@allocatedFraction": "40.000"}
                    ]
                }
            },
            {
                "@dataSetInternalID": "4",
                "exchangeDirection": "Output",
                "allocations": {
                    "allocation": [
                        {"@internalReferenceToCoProduct": "1", "@allocatedFraction": 60},
                        {"@internalReferenceToCoProduct": "2", "@allocatedFraction": 40}
                    ]
                }
            }
        ]);

        let resolved =
            all_co_product_allocations(&rows, &["2", "1"]).expect("resolve 2 co-products");
        assert_eq!(resolved.keys().cloned().collect::<Vec<_>>(), vec!["1", "2"]);

        let first = &resolved["1"];
        let second = &resolved["2"];
        assert_eq!(first.reference_exchange_index, 0);
        assert_eq!(second.reference_exchange_index, 1);
        assert_eq!(first.allocation_target_indices, vec![0, 1]);
        assert!((first.fractions[0] - 1.0).abs() <= f64::EPSILON);
        assert!((first.fractions[1] - 0.0).abs() <= f64::EPSILON);
        assert!((second.fractions[0] - 0.0).abs() <= f64::EPSILON);
        assert!((second.fractions[1] - 1.0).abs() <= f64::EPSILON);

        for exchange_index in [2, 3] {
            assert!((first.fractions[exchange_index] - 0.6).abs() <= f64::EPSILON);
            assert!((second.fractions[exchange_index] - 0.4).abs() <= f64::EPSILON);
            let sum = first.fractions[exchange_index] + second.fractions[exchange_index];
            assert!((sum - 1.0).abs() <= 1e-12);
        }
    }

    #[test]
    fn multi_output_three_co_product_economic_and_causal_allocation_matrix() {
        let rows = json!([
            {"@dataSetInternalID": "p1", "exchangeDirection": "Output"},
            {"@dataSetInternalID": "p2", "exchangeDirection": "Output"},
            {"@dataSetInternalID": "p3", "exchangeDirection": "Output"},
            {
                "@dataSetInternalID": "electricity",
                "exchangeDirection": "Input",
                "allocations": {
                    "allocation": [
                        {"@internalReferenceToCoProduct": "p1", "@allocatedFraction": "33.333"},
                        {"@internalReferenceToCoProduct": "p2", "@allocatedFraction": "33.333"},
                        {"@internalReferenceToCoProduct": "p3", "@allocatedFraction": "33.333"}
                    ]
                }
            },
            {
                "@dataSetInternalID": "economic_feedstock",
                "exchangeDirection": "Input",
                "allocations": {
                    "allocation": [
                        {"@internalReferenceToCoProduct": "p1", "@allocatedFraction": "50.000"},
                        {"@internalReferenceToCoProduct": "p2", "@allocatedFraction": "35.000"},
                        {"@internalReferenceToCoProduct": "p3", "@allocatedFraction": "15.000"}
                    ]
                }
            },
            {
                "@dataSetInternalID": "causal_packaging",
                "exchangeDirection": "Input",
                "allocations": {
                    "allocation": {
                        "@internalReferenceToCoProduct": "p2",
                        "@allocatedFraction": "100.000"
                    }
                }
            }
        ]);

        let resolved =
            all_co_product_allocations(&rows, &["p1", "p2", "p3"]).expect("resolve 3 co-products");
        assert_eq!(
            resolved.keys().cloned().collect::<Vec<_>>(),
            vec!["p1", "p2", "p3"]
        );

        // Shared electricity with 3-decimal rounding (99.999% within tolerance)
        assert!((resolved["p1"].fractions[3] - 0.333_33).abs() <= 1e-12);
        assert!((resolved["p2"].fractions[3] - 0.333_33).abs() <= 1e-12);
        assert!((resolved["p3"].fractions[3] - 0.333_33).abs() <= 1e-12);

        // Economic feedstock
        assert!((resolved["p1"].fractions[4] - 0.50).abs() <= 1e-12);
        assert!((resolved["p2"].fractions[4] - 0.35).abs() <= 1e-12);
        assert!((resolved["p3"].fractions[4] - 0.15).abs() <= 1e-12);

        // Causal packaging: 100% to p2, sparse zero to p1 and p3
        assert_eq!(
            resolved["p1"].exchanges[5],
            TidasAllocationResolution::SparseZero
        );
        assert_fraction(resolved["p2"].exchanges[5], 1.0);
        assert_eq!(
            resolved["p3"].exchanges[5],
            TidasAllocationResolution::SparseZero
        );
        assert!((resolved["p1"].fractions[5] - 0.0).abs() <= f64::EPSILON);
        assert!((resolved["p2"].fractions[5] - 1.0).abs() <= f64::EPSILON);
        assert!((resolved["p3"].fractions[5] - 0.0).abs() <= f64::EPSILON);

        for exchange_index in 3..6 {
            let sum: f64 = resolved
                .values()
                .map(|alloc| alloc.fractions[exchange_index])
                .sum();
            assert!((sum - 1.0).abs() <= super::ALLOCATION_SUM_TOLERANCE);
        }
    }

    #[test]
    fn multi_output_legacy_output_shares_conserve_across_co_products() {
        let rows = legacy_process();
        let resolved =
            all_co_product_allocations(&rows, &["a", "b"]).expect("resolve legacy co-products");
        assert!((resolved["a"].fractions[0] - 1.0).abs() <= f64::EPSILON);
        assert!((resolved["a"].fractions[1] - 0.0).abs() <= f64::EPSILON);
        assert!((resolved["a"].fractions[2] - 0.7).abs() <= f64::EPSILON);
        assert!((resolved["a"].fractions[3] - 0.7).abs() <= f64::EPSILON);

        assert!((resolved["b"].fractions[0] - 0.0).abs() <= f64::EPSILON);
        assert!((resolved["b"].fractions[1] - 1.0).abs() <= f64::EPSILON);
        assert!((resolved["b"].fractions[2] - 0.3).abs() <= f64::EPSILON);
        assert!((resolved["b"].fractions[3] - 0.3).abs() <= f64::EPSILON);
    }

    #[test]
    fn multi_output_single_reference_preserves_undeclared_and_legacy_full_semantics() {
        let rows = json!([
            {"@dataSetInternalID": "1", "exchangeDirection": "Output"},
            {"@dataSetInternalID": "2", "exchangeDirection": "Input"},
            {
                "@dataSetInternalID": "3",
                "exchangeDirection": "Input",
                "allocations": {"allocation": {"@allocatedFraction": "100%"}}
            }
        ]);
        let resolved = all_co_product_allocations(&rows, &["1"]).expect("resolve single ref");
        assert_eq!(resolved.len(), 1);
        assert!((resolved["1"].fractions[0] - 1.0).abs() <= f64::EPSILON);
        assert!((resolved["1"].fractions[1] - 1.0).abs() <= f64::EPSILON);
        assert!((resolved["1"].fractions[2] - 1.0).abs() <= f64::EPSILON);
    }

    #[test]
    fn multi_output_fails_closed_on_missing_unbalanced_leaked_and_invalid_co_product_allocations() {
        // 1. Missing allocation on a non-reference exchange in a 2-co-product process
        let missing_alloc = json!([
            {"@dataSetInternalID": "1", "exchangeDirection": "Output"},
            {"@dataSetInternalID": "2", "exchangeDirection": "Output"},
            {"@dataSetInternalID": "3", "exchangeDirection": "Input"}
        ]);
        let err = all_co_product_allocations(&missing_alloc, &["1", "2"])
            .expect_err("reject missing allocation on multi-output non-reference exchange");
        assert!(err.to_string().contains("explicit co-product allocation"));

        // 2. Legacy empty {} on a non-reference exchange in a 2-co-product process
        let empty_alloc = json!([
            {"@dataSetInternalID": "1", "exchangeDirection": "Output"},
            {"@dataSetInternalID": "2", "exchangeDirection": "Output"},
            {
                "@dataSetInternalID": "3",
                "exchangeDirection": "Input",
                "allocations": {"allocation": {}}
            }
        ]);
        let err = all_co_product_allocations(&empty_alloc, &["1", "2"])
            .expect_err("reject empty placeholder on multi-output non-reference exchange");
        assert!(err.to_string().contains("explicit co-product allocation"));

        // 3. Unbalanced vector (< 100%)
        let unbalanced = json!([
            {"@dataSetInternalID": "1", "exchangeDirection": "Output"},
            {"@dataSetInternalID": "2", "exchangeDirection": "Output"},
            {
                "@dataSetInternalID": "3",
                "exchangeDirection": "Input",
                "allocations": {
                    "allocation": [
                        {"@internalReferenceToCoProduct": "1", "@allocatedFraction": "60"},
                        {"@internalReferenceToCoProduct": "2", "@allocatedFraction": "35"}
                    ]
                }
            }
        ]);
        let err = all_co_product_allocations(&unbalanced, &["1", "2"])
            .expect_err("reject unbalanced allocation vector");
        assert!(err.to_string().contains("100%"));

        // 4. Allocation leaked to a non-reference exchange (sum across co-products < 100%)
        let leaked = json!([
            {"@dataSetInternalID": "1", "exchangeDirection": "Output"},
            {"@dataSetInternalID": "2", "exchangeDirection": "Output"},
            {
                "@dataSetInternalID": "3",
                "exchangeDirection": "Input",
                "allocations": {
                    "allocation": [
                        {"@internalReferenceToCoProduct": "1", "@allocatedFraction": "60"},
                        {"@internalReferenceToCoProduct": "3", "@allocatedFraction": "40"}
                    ]
                }
            }
        ]);
        let err = all_co_product_allocations(&leaked, &["1", "2"])
            .expect_err("reject allocation leaked to non-reference exchange");
        assert!(err.to_string().contains("conserve 100%"));

        // 5. Targetless 100% on Input exchange when k >= 2
        let targetless_input = json!([
            {"@dataSetInternalID": "1", "exchangeDirection": "Output"},
            {"@dataSetInternalID": "2", "exchangeDirection": "Output"},
            {
                "@dataSetInternalID": "3",
                "exchangeDirection": "Input",
                "allocations": {"allocation": {"@allocatedFraction": "100"}}
            }
        ]);
        let err = all_co_product_allocations(&targetless_input, &["1", "2"])
            .expect_err("reject targetless allocation when k >= 2");
        assert!(err.to_string().contains("uniquely identifies"));

        // 6. Legacy output shares missing one declared co-product
        let legacy_missing = json!([
            {"@dataSetInternalID": "a", "exchangeDirection": "Output", "allocations": {"allocation": {"@allocatedFraction": "100%"}}},
            {"@dataSetInternalID": "b", "exchangeDirection": "Output"},
            {"@dataSetInternalID": "input", "exchangeDirection": "Input"}
        ]);
        let err = all_co_product_allocations(&legacy_missing, &["a", "b"])
            .expect_err("reject missing legacy output share for second co-product");
        assert!(err.to_string().contains("legacy output share is missing"));

        // 7. Empty, duplicate, or unknown reference_internal_ids
        assert!(all_co_product_allocations(&missing_alloc, &[]).is_err());
        assert!(all_co_product_allocations(&missing_alloc, &["1", "1"]).is_err());
        assert!(all_co_product_allocations(&missing_alloc, &["1", "999"]).is_err());
    }
}
