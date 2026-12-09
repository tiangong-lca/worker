---
title: "RFC: Explicit Exchange Default Provider Linking and Multi-Output Co-Product Resolution"
docType: design
scope: repo
status: active
authoritative: false
owner: worker
language: en
whenToUse:
  - when planning the cross-repository rollout of exchange-level explicit defaultProvider linking beyond opt-in Worker support
  - when evaluating native multi-output co-product matrix columns versus upstream child-process materialization
  - when coordinating schema, database, edge, portal, and worker contract bumps for signed-flow-balance-v2 or multi-output allocation
whenToUpdate:
  - when the tidas-spec exchange defaultProvider schema, TIDAS_BIN validator contract, or database provider/scope-closure constraints advance
  - when a cross-repository decision selects matrix-axis widening versus upstream child-process materialization
  - when explicit provider hints move from opt-in to default runtime behavior
checkPaths:
  - docs/rfc-explicit-provider-and-multi-output.md
  - docs/provider-linking.md
  - docs/provider-linking.en.md
  - crates/solver-worker/src/bin/snapshot_builder.rs
  - crates/solver-worker/src/compiled_graph.rs
  - crates/solver-worker/src/tidas_process_semantics.rs
lastReviewedAt: 2026-12-10
lastReviewedCommit: 1b2af94b3d2be242fe3afe5d1f2b7ed02393cee1
lastReviewedNote: "Worker #414: aligned net technosphere exchange merging to partition by explicit_provider only when opt-in allow_explicit_provider_hints is true so ignored hints never split net merges under default linking; explicit provider hints remain opt-in and multi-output co-product non-crediting is unchanged."
related:
  - AGENTS.md
  - docs/provider-linking.md
  - docs/provider-linking.en.md
  - docs/implicit-regional-supply-mix-modeling.en.md
  - docs/lca-api-contract.md
  - docs/scope-closure-contract.md
---

# RFC: Explicit Exchange Default Provider Linking and Multi-Output Co-Product Resolution

- **Status:** Proposed (Worker opt-in primitives landed in `tiangong-lca/worker#401`; default `signed-flow-balance-v1` and `tidas-reference-allocation-v5` runtime contracts remain unchanged)
- **Owners:** `worker` (compute semantics & RFC author), with required cross-repository alignment in `tidas-spec`, `tidas-toolkit` (`TIDAS_BIN`), `database`, `edge-functions`, and `web-portal` / `platform`

## 1. Motivation (USLCI Empirical Evidence)

Under the active `signed-flow-balance-v1` and `tidas-reference-allocation-v5` contracts:

1. **Flow-UUID-only linking:** Open technosphere exchanges link strictly by `(Flow UUID, resolved version)` and opposite quantitative-reference sign. When multiple eligible processes supply the same Flow revision in the same geographic tier, `split_by_process_volume` distributes demand by annual production volume rather than binding a modeler-specified supplier.
2. **One-process-one-reference-flow axis:** Each complete TIDAS Process revision occupies exactly one matrix column (`(process_id, process_version)`), keyed to a single `quantitativeReference.referenceToReferenceFlow`. Non-reference co-products cannot supply downstream exchanges independently.

Importing the USLCI public library exposed the operational cost of these two invariants:

- **1,273 synthetic provider-scoped flows** had to be minted solely to preserve explicit exchange-to-provider bindings (where upstream openLCA/ILCD datasets carried exchange-level `defaultProvider` links to a specific regional or technology-specific unit process sharing a generic product Flow UUID).
- **51 synthetic co-product processes** had to be cloned and materialized upstream solely because multi-output unit processes (producing `k >= 2` co-products with valid physical, economic, or causal allocation matrices) cannot expose independent co-product columns under the 1-process-1-reference-flow constraint.

Minting synthetic flows fragments Flow identity across libraries and weakens cross-dataset interoperability, while cloning co-product processes duplicates upstream maintenance and creates provenance drift against source publications.

## 2. Scope Landed in Worker `#401` (Opt-In, Zero Breaking Change)

To de-risk future cross-repository adoption without perturbing live snapshots, calculation contracts, or database constraints, `worker#401` introduces two strictly opt-in primitives while keeping default runtime behavior 100% unchanged:

1. **Opt-in explicit `defaultProvider` parsing and resolution (`snapshot_builder.rs`, `compiled_graph.rs`, `readiness.rs`):**
   - `parse_process_chunk` parses optional `common:other -> tiangong:defaultProvider` (`@refObjectId` / `refObjectId` UUID and optional `@version` / `version`) into `ParsedExchange.explicit_provider`. Absent or malformed hints never fail default parsing.
   - `resolve_exchange_provider_with_hint(...)` is wired into both matrix balance compilation (`compile_signed_flow_balances_with_options`) and request-root BFS closure (`resolve_process_selection_with_options`), gated behind `allow_explicit_provider_hints: bool` (defaulting to `false`).
   - When enabled and a hint is present, Worker verifies that the target `(process_id, optional version)` exists uniquely inside the admitted numerical snapshot scope (excluding `state_code = 120` published Result Processes and out-of-scope rows) and exposes an opposite-sign quantitative reference port for the exact `(flow_id, flow_version)`. Valid hints bind deterministically with `w = 1.0` (`resolution_strategy = explicit_provider`), bypassing volume splitting. Missing targets, ambiguous omitted versions, incompatible ports, and malformed hints fail closed (`explicit_provider_missing`, `explicit_provider_ambiguous_version`, `explicit_provider_incompatible_port`, `explicit_provider_invalid_hint`) rather than silently falling back.
2. **Multi-output co-product allocation vector resolver (`tidas_process_semantics.rs`):**
   - `resolve_all_co_product_allocations(exchanges, reference_internal_ids)` resolves deterministic `BTreeMap<String, ResolvedCoProductAllocation>` vectors across all `k >= 1` quantitative reference flows (supporting explicit targeted physical/economic/causal matrices, sparse zeros, and legacy output shares).
   - Enforces 100.000% conservation across all declared co-products for every non-reference exchange within TIDAS three-decimal `Perc` tolerance (`ALLOCATION_SUM_TOLERANCE`), failing closed on missing, unbalanced, ambiguous, or leaked co-product allocations.
   - Existing single-reference `resolve_tidas_process_allocations` and `tidas-reference-allocation-v5` remain untouched.

## 3. Cross-Repository Prerequisites Before Enabling by Default

Neither explicit provider linking nor native multi-output matrix columns may be enabled by default in Worker alone. Every layer below must advance in coordinated order while preserving read compatibility for historical snapshots and certificates.

### 3.1 `tidas-spec` and `TIDAS_BIN` (`tidas-toolkit`)

1. **Formalize exchange-level `defaultProvider` in `tidas_processes.json`:**
   - Today `tidas_processes.json` allows arbitrary namespaced XML extensions under `exchange.common:other` (`CommonOther`), which is sufficient for transitional `tiangong:defaultProvider` experiments, but provides no schema-level type enforcement for `@refObjectId`, `@version`, or `type="process data set"`.
   - Define a versioned TIDAS schema extension (either a standardized `common:other` child contract or a formal `referenceToDefaultProvider` GlobalReferenceType field) requiring a valid Process UUID and specifying whether `@version` is mandatory under strict authoring and Scope Closure rules.
   - Clarify `quantitativeReference.referenceToReferenceFlow` array semantics for `k >= 2` co-products alongside mandatory process-wide allocation closure rules.
2. **Update `TIDAS_BIN` validator and governed expected version:**
   - Add structural and referential validation rules in the Rust `tidas` validator so `document-validation-batch.v1` validates explicit provider references (target UUID/version syntax, non-Result eligibility expectations where applicable) and multi-output allocation conservation before snapshot compilation.
   - Bump `TIDAS_EXPECTED_VERSION` and release asset fingerprints across Worker and Scope Closure qualification suites.
   - Update `snapshot_source_closure.rs` (`source-reference-policy`) so explicit provider references participate explicitly in frozen source closure provenance rather than remaining opaque extension attributes.

### 3.2 `database` (Durable Schema, Constraints, and Scope Closure Normalization)

1. **Snapshot provider-rule constraint (`private.lca_network_snapshots_provider_rule_chk`):**
   - `public.lca_network_snapshots` / `private.lca_network_snapshots` enforces a `CHECK` constraint enumerating allowed `provider_matching_rule` strings (`strict_unique_provider`, `best_provider_strict`, `split_by_evidence`, `split_by_evidence_hybrid`, `split_equal`, `equal_split_multi_provider`, `custom_weighted_provider`, `split_by_process_volume`).
   - If explicit provider hints are exposed as a new `provider_matching_rule` mode or a separate explicit-hint policy column on `lca_network_snapshots`, add an additive migration updating `lca_network_snapshots_provider_rule_chk` and persisting the opt-in flag in `SnapshotBuildConfig` and `source_fingerprint` so snapshots built with and without explicit hints never collide on reuse lookup.
2. **Scope Closure request normalization (`private.lcia_scope_closure_normalize_request`):**
   - Currently freezes `linkPolicy.linkSemanticsVersion = 'signed-flow-balance-v1'` and `linkPolicy.allocationSemanticsVersion = 'tidas-reference-allocation-v5'`, rejecting unknown versions.
   - Enabling explicit default-provider linking by default changes matrix `A` edges and request-root BFS closure; it therefore requires a version bump (for example `signed-flow-balance-v2` and, if multi-output columns are introduced, `tidas-reference-allocation-v6`) plus a coordinated Worker `calculation_contract::descriptor()` activation (`lca.calculation-contract.v1` digest rollout) while keeping historical v1/v5 certificates and artifacts untouched and readable.
3. **Numerical eligibility invariant:**
   - Preserve exact `state_code = 100` public eligibility (and actor-owned `0` under `public_plus_owner_draft`). An explicit provider hint naming a `state_code = 120` published Result Process or foreign draft must never bypass admission checks.

### 3.3 `worker` + `edge-functions` + `web-portal` / `platform`: Multi-Output Axis Architecture Trade-Off

Enabling `k >= 2` co-products in the calculation stack forces an explicit architectural choice between two options:

| Dimension | Option A: Matrix-axis identity widening `(process_id, process_version, reference_exchange_internal_id)` | Option B: Upstream child-process materialization (1-process-1-reference-flow preserved) |
| --- | --- | --- |
| **Technosphere matrix `A` & snapshot index** | Widens `SnapshotProcessMapEntry`, `CompiledProcess`, `lca_results`, HDF5 query v1/v2 indexes, and Calculation Bundle process axis to a 3-tuple `(process_id, process_version, reference_exchange_internal_id)` (defaulting/omitting for `k = 1`). | Matrix axis stays `(process_id, process_version)`. Materializer derives one allocated single-reference child Process revision per co-product using `resolve_all_co_product_allocations`. |
| **`edge-functions` & API surface** | Every solve, contribution-path, cache-key, and result-query endpoint must accept an optional `referenceExchangeInternalId` discriminator whenever a Process has `k >= 2` references; existing UUID+version URLs become ambiguous for multi-output processes. | Zero API breaking change for `solve_one`, `solve_all_unit`, `contribution_path`, and `result_query_service`. |
| **`web-portal` / `platform` & Portal LCIA Projection (`portal.lcia-projection.v1`)** | Requires schema v2 for Portal LCIA projection records, database unique keys, URL routes, and Process detail pages to display per-co-product LCIA vectors under one Process dataset. | Existing Portal LCIA projection (`(process_id, process_version)`), unique keys, and Result HDF5 v2 work unchanged; UI optionally links sibling co-product datasets via provenance metadata. |
| **Dataset fidelity & source maintenance** | Highest source fidelity: one TIDAS Process XML/JSON document represents the multi-output unit process natively without cloning (eliminates the 51 USLCI synthetic co-product processes). | Retains cloned/derived single-reference datasets (or generated virtual revisions) that must be regenerated whenever upstream allocations change. |
| **Rollout blast radius** | High — touches `worker`, `database`, `edge-functions`, `release-workflows`, `tidas-toolkit`, `web-portal`, and `platform` simultaneously. | Low — localized to `foundry` / import pipeline using Worker's verified `resolve_all_co_product_allocations` conservation math, with zero solver/Portal/Edge axis migration. |

#### Recommended Phased Path

1. **Phase 1 (Near-term, low blast radius):** Standardize and roll out exchange-level `defaultProvider` across `tidas-spec` -> `TIDAS_BIN` -> `database` -> `worker` (`signed-flow-balance-v2` opt-in then default). This immediately eliminates the dominant USLCI workaround (**1,273** synthetic provider-scoped flows) without widening the matrix process axis.
2. **Phase 2 (Medium-term, co-product materialization vs axis widening):** Use `resolve_all_co_product_allocations` immediately as the single authoritative conservation verifier for multi-output TIDAS processes (both for upstream materialization audits in `foundry`/importers and for future native matrix compilation). Defer matrix-axis widening `(process_id, process_version, reference_exchange_internal_id)` until `database`, `edge-functions`, `release-workflows`, and `web-portal` agree on a unified multi-output result identity contract (e.g., `portal.lcia-projection.v2` and Result HDF5 v3).

## 4. Backward-Compatibility & Rollout Invariants

- Historical snapshots built under `signed-flow-balance-v1` and `tidas-reference-allocation-v5` must remain byte-identical, decodable, and readable.
- Any rollout enabling `allow_explicit_provider_hints` in persisted snapshots must bind the setting into `SnapshotBuildConfig`, `source_fingerprint`, `calculation_contract::descriptor()`, and `private.lcia_scope_closure_normalize_request` before activation.
- Explicit provider hints must always fail closed on out-of-scope targets, `state_code = 120` Result Processes, ambiguous omitted versions, and incompatible reference ports; silent fallback to volume splitting would hide broken supply-chain bindings.
