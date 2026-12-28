---
title: worker Architecture Notes
docType: guide
scope: repo
status: active
authoritative: false
owner: worker
language: en
whenToUse:
  - when you need a compact mental model of the solver stack before editing crates, workers, or runtime SQL expectations
  - when deciding which crate or binary owns a behavior change
  - when snapshot build, package flow, or contribution-path analysis is mentioned without exact paths
whenToUpdate:
  - when major crate boundaries or job families change
  - when result persistence or runtime SQL boundaries move
  - when the current map becomes misleading
checkPaths:
  - docs/agents/repo-architecture.md
  - .docpact/config.yaml
  - Cargo.toml
  - crates/**
  - scripts/**
  - tools/bw25-validator/**
  - supabase/migrations/**
  - docs/lca-api-contract.md
  - docs/scope-closure-contract.md
  - docs/matrix-readiness-report-contract.md
  - docs/review-quality-diagnostic-contract.md
  - docs/ai-worker-contract.md
  - docs/provider-linking.md
  - docs/implicit-regional-supply-mix-modeling.md
  - docs/implicit-regional-supply-mix-modeling.en.md
  - docs/tidas-package-contract.md
  - docs/agents/contracts/scope-closure-memory-and-result-contract.md
  - .githooks/pre-push
  - scripts/docpact
  - scripts/docpact-gate.sh
  - scripts/install-git-hooks.sh
lastReviewedAt: "2026-12-29"
lastReviewedCommit: "330e458484806a46205798ab2e5c7a0347ae611f"
lastReviewedNote: "Consolidated ci.yml into compile-once rust-verify on isolated local Linux pool with local PG16 and sccache, switched python-validator to uv, and replaced cargo install docpact with verified prebuilt 0.1.9."
related:
  - ../../AGENTS.md
  - ../../.docpact/config.yaml
  - ./repo-validation.md
  - ../../docs/lca-api-contract.md
  - ../../docs/scope-closure-contract.md
  - ../../docs/matrix-readiness-report-contract.md
  - ../../docs/review-quality-diagnostic-contract.md
  - ../../docs/ai-worker-contract.md
  - ./contracts/scope-closure-memory-and-result-contract.md
  - ./contracts/portal-lcia-projection-contract.md
---

## Repo Shape

This repo is a Rust workspace with three core layers:

- `crates/suitesparse-ffi`
- `crates/solver-core`
- `crates/solver-worker`

The runtime solves sparse systems asynchronously and keeps heavy compute out of the API layer.

`study/analysis.rs` verifies frozen prepared/result pairs and emits Worker-owned
contribution/comparison facts through the existing Study native runtime. Its
config/facts schemas are separate from P1 model/input/calculation identities;
report authorization, persistence and signed export stay with their owners.
`study/analysis_advanced.rs` independently recompiles frozen-source OAT and bounded
uncertainty profiles under a single aggregate budget. The separate v2 schemas
and native action do not operationally admit a hosted profile.

## Core Solver Invariants

The [source-bound method assessment](contracts/study-method-assessment-contract.md)
is an independent family with an offline candidate and a separately gated
private method-job adapter. Its pinned PCR module and verified frozen source/C
evidence do not grant job registration, actor/source rights or professional
approval. Public API/report adoption and actual complete-industry-study
acceptance remain separately qualified.

The [Study P0 profile](contracts/study-p0-calculation-profile.md) owns an offline
qualification baseline and common rational fixtures under
`crates/solver-worker/tests/fixtures/study_p0`. Its Python oracle and Rust core /
allocation test do not add a production compiler or enable Study execution.
Consumers bind the existing Worker calculation fingerprint through an opaque
`calculationContractRef`; the profile is separate from that executable identity.
The bounded real cement projection and read-only source/static-cache verifier
exercise declared inventory and partial characterized arithmetic only; they are
not production model inputs, prepared-model identities or a qualified Study run.

Keep these constraints in mind before editing `crates/solver-core/**` or worker solve flows:

- Ordinary Worker solves and readiness and review probes use the exact-zero solver factory in `calculation_contract.rs`. Preserve finite nonzero coefficients during sparse assembly and after duplicate accumulation. A small input can matter after multiplication by an activity level or characterization factor. The legacy core constructors retain their original threshold.
- The runtime solves the sparse system `Mx = b` with `M = I - A`; preserve that modeling contract when reshaping matrix-build code.
- Biosphere matrix `B` rows and LCIA matrix `C` columns are indexed by `(flow_id, flow_version, exchangeDirection)` (`BIOSPHERE_AXIS_POLICY = "flow-version-direction-v1"`), eliminating both undirected wrong-direction characterization and snapshot-wide bidirectional flow wiping.
- Non-reference technosphere exchanges sharing `(process_idx, flow_id, flow_version, direction, location)` — plus `explicit_provider` only when explicit provider hints are enabled — are net-merged before provider linking (`sparse-signed-flow-balance.v3`), skipping exact zero rows, failing closed on floating-point overflow, and cancelling opposing-sign floating-point dust within pure relative `SIGNED_FLOW_CLOSURE_TOLERANCE * max_abs_amount` (preserving small same-sign sums). Controlled avoided-burden negative technosphere credits (`BalanceSignMode::AvoidedBurdenSameSign`) apply exclusively to negative `Product` `Input` and negative `Waste` `Output` exchanges while keeping positive non-reference co-product `Output` exchanges strictly `OppositeSignOnly` and preserving QRef/singular/self-loop safeguards.
- Only global, non-user, non-subset builds (`include_user_id.is_none()`, blank/absent `data_scope`, empty `request_roots`) may update `private.lca_active_snapshots(scope)`; user-scoped `public_plus_owner_draft` and subset builds never overwrite the global active snapshot pointer. Snapshot reuse (`reusable_snapshot_policy_matches`) also verifies the current `calculation_fingerprint`.
- Each LCIA method contributes only its applicable factors to `C`. In multi-method LCA an elementary flow normally has no factor for unrelated categories. This leaves its inventory amount in `B` and produces no missing-factor finding. Both ordinary builds and review overlays validate direction and normalized amount when resolving biosphere axes. Malformed elementary exchanges stop compilation. Sample solves still count non-finite values.
- For each demand, the UMFPACK wrapper checks the compensated f64 residual of the original system. When its infinity norm exceeds machine epsilon times the demand infinity norm, one correction solve reuses the numeric factorization. The returned activity vector feeds both inventory and impact calculations. This refines the solution of the same signed-flow equations under the existing calculation fingerprint.
- Do not introduce explicit matrix inversion for solve paths. Reuse factorization or sparse-solve flows instead.
- Heavy recomputation belongs in async worker jobs, not inline request handlers or API-edge adapters.
- If a change affects factorization reuse, provider matching, or snapshot payload shape, review worker and persistence paths together.
- `solve_all_unit` treats Calculation Bundle partitions plus manifest as the complete result. Optional presentation exports are independent explicit jobs and never gate readiness. Its query artifact is a bounded deterministic chunk index, while the retained HDF5 result row is only a compatibility descriptor; neither path may reconstruct a process-by-impact `h_matrix`.
- The factorization cache accounts retained CSC capacities plus UMFPACK's workload-reported symbolic/numeric object sizes, enforces a hard byte capacity with deterministic LRU eviction, and releases invalidated entries immediately. Pre-factorization admission uses deployment-tuned fill-in headroom and must not be described as input-independent constant memory.

## JSON number decoding

The shared `serde_json` configuration enables `float_roundtrip` for finite binary64 values. A snapshot HDF5 file contains serialized JSON envelope bytes. Its file checksum protects those bytes, while the reader must also recover the same numerical coefficients. Source-closure documents retain their original hash check after decoding. Study keeps its separate bounded parser and duplicate-key checks. Numeric JSON tokens, quoted strings and explicit binary arrays have different input paths. The calculation descriptor binds `json_number_policy` so earlier inputs cannot be mistaken for current computation.

## Signed readiness check

The core factorization validator records signed diagonal facts without changing the general LU solver. Worker `diagonal.rs` aggregates the routed supply diagonal and checks the resulting net diagonal independently of sampling or factorization. Both fresh snapshot coverage and matrix readiness consume the same calculation. Scope Closure receives bounded findings via its existing readiness projection.

## Offline productivity diagnostic

The optional `matrix_readiness --preflight` path binds the original bytes and request before applying the existing readiness checks. `solver-core/src/productivity.rs` owns a private copy of the supply operator, SCC bounds and the checked block solver. `solver-worker/src/preflight.rs` binds the graph, applies diagnostic policy and reports demand-specific exposure. The preflight and snapshot builder share the pure geography helpers in `provider_geography.rs`. Only the preflight uses `provider_volume.rs`. No job, stored snapshot, fingerprint or HTTP response consumes the new diagnostic automatically.

## Stable Path Map

| Path group | Role |
| --- | --- |
| `crates/suitesparse-ffi/**` | CSC matrix representation and SuiteSparse bindings |
| `crates/solver-core/**` | matrix build, factorization cache, solve orchestration, provider matching |
| `crates/solver-worker/src/**` | queue workers, package worker, snapshot builder, matrix-readiness verification, result persistence |
| `crates/solver-worker/src/resource.rs` | shared `worker.resource-profile.v1` admission, cancellation, Linux RSS/cgroup telemetry, and owned/temp/object/cache counters |
| `crates/solver-worker/src/storage.rs` | S3-compatible object operations plus byte-capped, hash-verified, cancellable file download/upload primitives |
| `crates/solver-worker/src/snapshot_artifacts.rs` | numerical HDF5 envelope, Review projections, release-metadata/source-closure descriptor chain, and legacy graph/v1 readers |
| `crates/solver-worker/src/calculation_bundle.rs` | canonical content-addressed Calculation Bundle shards and frozen method axis; optional exports live in `calculation_bundle/exports.rs` |
| `crates/solver-worker/src/calculation_bundle/query_artifact/**` and `src/bin/result_artifact_builder.rs` | Retained v1 Bundle projection plus explicit v2 reader for Release-owned final Result HDF5; exact frozen axes, dense LCIA / CSR LCI, no solver invocation |
| `crates/solver-worker/src/result_query/**` and `src/bin/result_query_service.rs` | Independent signed v1 Process/v2 Result reads, bounded immutable cache, scope-bound pagination and restricted staging probes; no queue or database startup |
| `crates/solver-worker/src/calculation_contract.rs` and `src/bin/calculation_contract.rs` | Worker-owned numerical descriptor/digest and explicit CAS activation; generic storage/orchestration consume only opaque identity |
| `crates/solver-worker/src/lcia_nonregional.rs` and `lcia_nonregional_defaults.json` | source-bound nonregional default selection; exact Flow versions; no geographic eligibility filter |
| `scripts/build_lcia_nonregional_defaults.py` and `scripts/lcia_nonregional_sources.json` | read-only original XML/cache multiset verification and deterministic preparation of additive defaults |
| `crates/solver-worker/src/lcia_method_metadata.rs` | canonical/legacy LCIA display-name fields, localized text selection and method result-quantity labels; no factor conversion or source-reference resolution |
| `crates/solver-worker/src/portal_lcia_projection.rs` | V3-only typed Process/Impact/Value spool, canonical decimals, int32be hashes, verified LCIA shard reader, and bounded Database batches |
| `crates/solver-worker/src/artifact_gc.rs` | generic artifact lifecycle candidate validation and object-first retry-safe GC state machine |
| `crates/solver-worker/src/scope_closure.rs` | frozen-release closure traversal, TIDAS validation, canonical v3 issue partitions, compact root-impact/witness evidence, staged artifact publication, scan reuse, and package certificate verification |
| `scripts/scope_closure_qualification.py` and `scripts/run_scope_closure_*_qualification.sh` | fail-closed Linux orchestration for the real external package and isolated non-production provider child-result contracts consumed by the root qualification adapter |
| `docs/agents/contracts/scope-closure-*-result.v1.schema.json` | compatibility snapshots for the root child-result envelopes and the owning-repository provider fragment boundary |
| `crates/solver-worker/src/tidas_cli.rs` | single-binary Rust tidas version/protocol handshake, bounded command execution, report validation, and spool hash/count verification |
| `crates/solver-worker/src/ai/**` | generic AI provider boundary, integrity-bound ruleset loading, versioned handler registry, and AI queue runner |
| `crates/solver-worker/src/bin/ai_worker.rs` | queue-only `ai-worker` process entrypoint |
| `crates/solver-worker/src/signed_flow.rs` | direction-neutral signed coefficient, reference pivot, boundary policy, and balance-closure primitives |
| `scripts/**` | manual validation, debug, diagnostics, and snapshot helpers |
| `tools/bw25-validator/**` | manual Brightway comparison tooling |
| `supabase/migrations/**` | local runtime-facing SQL expectations referenced by the worker runtime |
| `docs/lca-api-contract.md` | shared jobs/results/payload/status contract for edge and frontend consumers |
| `docs/scope-closure-contract.md` | closure traversal, immutable source, validation, artifact, reuse, and build-binding contract |
| `docs/agents/contracts/scope-closure-memory-and-result-contract.md` | canonical v4 bounded artifact shape with v3 issue semantics, compact root-impact/witness representation, memory/cancellation invariants, and Database #316 staged-publication handshake |
| `docs/agents/contracts/portal-lcia-projection-contract.md` | V3 opt-in, typed records, cross-language hashes, lease-fenced staging, and exact package-manifest binding |
| `docs/matrix-readiness-report-contract.md` | worker-owned matrix-readiness report schema, blocker/finding codes, and next-action contract |
| `docs/review-quality-diagnostic-contract.md` | worker-owned manual Review Admin diagnostic, joint pending-review matrix, and informational report contract |
| `docs/ai-worker-contract.md` | generic AI queue and versioned handler contract |
| `docs/edge-function-integration.md` | edge-facing enqueue, polling, and service-role integration contract |
| `docs/frontend-integration.md` | frontend-side solve/result interaction contract |
| `docs/provider-linking.md` | current provider-link runtime decision order, default rule, candidate eligibility, and diagnostics contract |
| `docs/implicit-regional-supply-mix-modeling.md` / `docs/implicit-regional-supply-mix-modeling.en.md` | Chinese and English modeling notes for implicit regional supply mix, exchange-location supply-region anchors, and annual-volume provider share semantics |
| `docs/tidas-package-contract.md` | package-worker async import/export contract |

## Current Runtime Families

### Solve and queue jobs

The worker currently covers families such as:

- `prepare_factorization`
- `solve_one`
- `solve_batch`
- `solve_all_unit`
- `invalidate_factorization`
- `rebuild_factorization`
- `analyze_contribution_path`
- `build_snapshot`
- `lcia_result_package_build`
- `lcia.scope_closure_check`

These flows belong to the worker runtime, not to the API repo.

The main solver worker uses `SOLVER_QUEUE_BACKEND=worker-jobs`. It claims `private.worker_jobs` rows from `worker_queue=solver`, maps `job_kind=lca.*`, `job_kind=lcia_result.package_build`, and `job_kind=lcia.scope_closure_check` payloads back to internal `JobPayload` variants, heartbeats `phase/progress`, and records lease-fenced terminal results. Terminal failures use explicit retryable/non-retryable/unclassified disposition; pure lease renewal creates no event, while phase and 5%-bucket progress changes form the bounded event history. Its explicit multi-thread runtime preserves configured/available host parallelism while enforcing a two-thread minimum before AppState initialization; `TOKIO_WORKER_THREADS<2` or malformed values fail closed. Ordinary solve jobs link LCA domain rows and use `private.worker_record_job_result`; scope closure uses its V2 result or reuse-finalizer RPC because that same transaction persists issue provenance, evidence, certificate state, and the terminal Worker result. LCIA result package builds use `private.lca_results` plus `private.lca_latest_all_unit_results` as Worker-produced artifacts and then mark `private.lcia_result_packages` preview-ready through the database service-role command. Request V3 alone additionally derives a locator-free typed LCIA projection from the same frozen Calculation Bundle, writes it through lease-fenced Database RPCs, verifies the returned hashes/counts, and binds the exact projection ID/content hash into the package artifact manifest. The queue wraps that V3-only lazy package future in a separate periodic renewal task spanning authoritative readback through ready-marking; renewals preserve phase/progress/diagnostics, and an active renewal completes or reaches its timeout before work completion can return. V1/V2 do not enter either branch. The retired `lca_jobs` lifecycle and matrix-table fallback are not compatibility surfaces: selecting `SOLVER_QUEUE_BACKEND=pgmq` or encountering a snapshot without a ready artifact fails closed. The independent `pgmq` extension remains available to unrelated consumers.

The shared claim transport lives in `crates/solver-worker/src/worker_jobs/claim.rs`; it bounds acquisition/response waits, rolls back unseen claims and reconciles uncertain commits before polling again. See the shared claim contract in `docs/lca-api-contract.md`.

### Generic AI jobs

`crates/solver-worker/src/ai/runner.rs` and `crates/solver-worker/src/bin/ai_worker.rs` own the reusable `worker_queue=ai` runtime. The runner claims only the dedicated AI queue, maintains lease heartbeats, dispatches exact job-kind/schema pairs, and writes versioned terminal results. It uses a queue-only database pool and does not instantiate solver S3/AppState.

`ai.tidas_suggestion` is the first handler, not the process identity. It loads Process and Flow strict-authoring rules from the integrity-locked unified Rust `tidas` CLI before claiming work, binds exact ruleset/catalog/model configuration versions into results, and calls an OpenAI-compatible provider through bounded `reqwest` requests. Each existing rule path is processed independently with bounded Tokio concurrency; valid successful paths survive other path failures, while all-path failure preserves the original dataset. This is advisory transformation only and never writes Process/Flow rows. See `docs/ai-worker-contract.md`.

### Exact roots of a request-scoped build

The ordinary builder first loads its default eligible candidates. `snapshot_builder/requested_versions.rs` separately retrieves any missing exact Process root under the same scope, verifies its eligibility and records its identity and source digest in the build configuration. A supplemental Process can anchor the requested calculation without entering unrelated implicit provider pools. The final axis is checked before fingerprinting and reuse. The frozen certificate path retains its existing manifest-bound selection.

### Selection evidence before pruning

For request-root traversal the builder collects bounded evidence from actual candidate and exclusion decisions. Implicit selection observes only eligible ports. Explicit hints retain their independent controls. After a valid selection, the builder may write a private local diagnostic before compilation and calculation evidence validation. A failed later build may therefore have this file without a ready matrix or a published snapshot. No object upload, new response type or cache identity follows from the report.

### Scope closure and certificate-bound build

`crates/solver-worker/src/scope_closure.rs` owns deterministic union traversal and report production for `lcia.scope_closure_check`. It reads only exact identities from `lcia.scope-closure-data-snapshot.v2`, which is populated from the current public release manifest. Every fetched document is rehashed; an allowlisted missing row, a hash-drifted row, or a live-only row makes the scan incomplete. Bounded breadth-first traversal remains cycle-safe and non-fail-fast, while accepted transitive process providers become part of the effective scope. Successful snapshot discovery crosses the child-process boundary through a parent-owned, size/SHA-256-verified temporary JSON file containing the process axis and compact readiness projection; captured stdout carries only its bounded terminal descriptor.

The closure graph retains administrative identities and evidence. The numerical Process universe starts at exact Process roots, follows accepted provider edges and retains the exact results of signed-flow discovery. A lineage or model-composition path alone never admits a Process to that universe. The effective scope and the axis-drift check consume the numerical subset.

Qualification preserves the same ownership boundary. Worker owns real payload
collection, TIDAS/spool verification, four-mode capacity replay, resource
sampling, and child-envelope validation. Database, Storage, Edge, and Next own
their provider-facing assertions and expose only aggregate, locator-free
fragments through git-tracked exact-checkout adapters. The Worker aggregator
cannot turn a missing owner fragment into passed evidence and cannot infer a
foreign business assertion from its own mocks.

The same module invokes TIDAS `document-validation-batch.v1` through `tidas_cli.rs`. The adapter accepts one `TIDAS_BIN`, requires the exact expected Rust release version, verifies `validate --describe`, hashes issue events from their original NDJSON lines before parsing, and rejects any SHA-256/byte/count or asset-fingerprint drift. Validation evidence lookup is capped at 256 keys, uncached execution at 64 documents, and cache writes at 8 MiB. Traversal writes canonical document payloads and full reference evidence to temporary random-access/sorted spools, retains only document metadata plus a numeric-ID graph, and reloads payloads only for uncached validation windows. Canonical v3 issue coalescing uses bounded issue/source/occurrence external sort, one source reachability state, one current-issue root union, issue-level compact root ordinals, and one frozen reverse graph; it never emits issue×root×full-witness partitions. Fresh v4 publication preserves those semantics, compresses ordinary administrative scan/resolution records into deterministic 25,000-record/32 MiB partitions, and replaces the monolithic closure bundle with a small relation-hash binding manifest. A single record above that window is represented by one canonical index and contiguous fixed 8 MiB canonical-byte chunks; the layout stream interleaves that logical record with ordinary partitions, so reconstruction hashes the original record bytes plus newline without redefining relation identity. The exact TIDAS event stream is compressed once, coalesced issue records are globally ordered once into final zstd partitions, and historical readers remain version-dispatched. Every object is file-backed and admitted below a 256 MiB ceiling before Database #316 write-set creation; bounded XLSX, temporary-space reserve, automatic cleanup, RSS/cgroup telemetry, and lease-driven cancellation remain in force. Database #316 pre-registers descriptors in bounded batches and atomically seals an exact artifact map before Worker uploads any object; finalization is the only transition to `ready`. The snapshot builder still runs first for non-persisting signed-flow discovery and persists a bound HDF5 numerical snapshot only after the discovered Process axis is rescanned and blocker-free. It takes the exact LCIA method axis from the frozen Scope Closure request and uses one active C-factor selection for both matrix construction and numerical source closure. Blocked or incomplete checks produce no numerical snapshot or certificate. Reuse preserves immutable evidence but creates a current-run XLSX, summary, report binding, and certificate. Before `lcia_result.package_build`, the queue validates the full certificate/scope/HDF5/index/build-contract/bundle/report binding against the database and reads bundle binding fields from a bounded local file. See `docs/scope-closure-contract.md` and the narrow memory/result contract for exact behavior.

Versioned `public_plus_owner_draft` snapshot builds keep actor visibility limited to process/flow rows and load LCIA methods from the reviewed, release-pinned static cache through `crates/solver-worker/src/static_lcia_cache.rs`. That module owns trusted-base retrieval, byte/decompression limits, raw and canonical hash verification, method/locator alias validation, and streaming factor normalization. `calculation_evidence.rs` validates the actor-specific `scope_manifest` and its canonical SHA-256, then binds `scope_manifest_sha256` and `lcia_method_factor_source` to the v2 evidence schema. Build, reuse and solve paths enforce these identities. Historical readers ignore extra fields from older producers. Build-snapshot terminal projection comes from canonical `private.worker_jobs` diagnostics, including reuse-resolved snapshot ID and evidence. Singular/factorization diagnostics use only the exact process/version pairs in the snapshot index.

Certificate-grade Scope Closure accepts only a frozen `cutoff` technosphere boundary. Provider gaps and A-write coverage remain auditable warnings, while any non-cutoff frozen input is rejected before scan publication. This binding is specific to Scope Closure; generic snapshot and readiness diagnostics retain their explicit `closed/open/cutoff` surface.

### Snapshot builder and provider matching

The snapshot builder path owns sparse payload generation, provider matching, and snapshot artifact metadata.
`CompiledGraph` is compiler IR, not a durable snapshot schema. A fresh ordinary snapshot persists only numerical payload/config/coverage in `snapshot-hdf5:v1`. Its descriptor binds `snapshot-release-evidence-json-zstd:v2`, which contains Calculation Bundle metadata and a second descriptor for the content-addressed `snapshot-source-closure-json-zstd:v1`; neither metadata sidecar contains source documents twice. Both encoders borrow compiler data and stream to zstd-backed temporary files before bounded multipart upload. Ordinary solve loads only the numerical artifact; Calculation Bundle materialization explicitly hydrates and verifies the two-level descriptor chain. Historical HDF5 numerical payloads remain readable even when an embedded compiler schema has drifted: graph decoding is isolated, incompatible metadata is ignored for ordinary solve, and a purpose-specific consumer reports rebuild guidance. Compatible embedded graphs and v1 full-evidence sidecars remain readable. Legacy review-submit baseline/overlay artifacts retain consumer-owned `SnapshotReviewBaseline` / `SnapshotReviewGateEvidence` projections instead of compiler IR.
The current provider-link runtime contract lives in `docs/provider-linking.md`. The modeling basis for implicit regional supply mix, exchange-location supply-region anchors, and annual-volume provider shares lives in `docs/implicit-regional-supply-mix-modeling.md` and `docs/implicit-regional-supply-mix-modeling.en.md`.

The process-column contract is one complete TIDAS Process revision per snapshot matrix column. `quantitativeReference.referenceToReferenceFlow` selects that column's signed normalization pivot; it does not require Product, Output, or a positive amount. Non-reference exchanges do not create derived matrix columns. When another exchange needs an independent activity pivot, upstream must publish another complete Process revision.

### Numerical Process eligibility

Public numerical eligibility is exactly `state_code = 100`; the reserved publication segment `100..=199` is a read/display range, not a computation capability. No public entrypoint—offline `snapshot-builder` default, queued `lca.build_snapshot`, package input manifest, certificate-owned axis, or cached snapshot reuse—may widen that set, and an unknown or newly reserved public state fails closed. A published Result Process (reserved state `120`) is never a numerical root, provider or matrix axis, and is not exposed through generic product reads, references or exports (including `open_data` packages); its only readback is the authorization-bound Database publication receipt. Its exclusion is enforced independently at every entrypoint rather than by one shared range filter, and the reserved `100..=199` segment grants no generic display right either. `crates/solver-worker/src/lib.rs` owns the state literals and the eligibility predicate, and `docs/lca-api-contract.md` owns the consumer-facing scope contract.

Owner drafts are a separate authorization, not a state value: state `0` is admitted only by the versioned `public_plus_owner_draft` scope and only for the actor whose `user_id` owns the row, and the materialized rows are rechecked against that actor after selection. The dedicated Review Admin quality diagnostic is the single intentional numeric exception (in-review `20` plus public `100`) and never dispatches through a generic job path. Administrative, export/import and lineage reads are outside this predicate and keep their own visibility rules.

Every newly built numerical snapshot records a global versioned numerical-policy marker, `public-numerical-state-100-excluding-result-120:v1`, and the marker participates in the source fingerprint that drives snapshot/cache identity. New compute execution and snapshot reuse require that exact marker and fail closed when it is missing or stale, which is what fences ordinary global/subset snapshots that may have been selected under the retired `100..199` membership; historical artifacts stay byte-identical and readable through readers that never consult the marker. Closure-bound snapshots additionally record `lcia.numerical-snapshot-build-contract.v1`, a binding hash over the exact scope-closure evidence, snapshot identity and artifact format matching the Database-side derivation; that hash is supplementary and can never replace the global marker. Certified package reuse additionally requires a current Database eligibility predicate: an artifact selected under a retired reserved-range predicate (or declaring none) must be rebuilt, not silently re-executed.

The process-state literals consumed from Database are `candidate-public-state-code-100:v2` for the no-current-release closure candidate universe and `published-state-code-100:latest-per-id:v2` for the eligible-input manifest; `current-public-release-manifest:v2` remains the separate formal-release membership contract.

`crates/solver-worker/src/signed_flow.rs` owns the direction-neutral math: `coefficient = direction_sign * amount`, signed unit reference pivots, opposite-sign weighted balance, non-negative activity requirements, closure checks, and explicit `closed/open/cutoff` boundary identifiers. `snapshot_builder` maps Product/Waste to technosphere, Elementary to biosphere, and Other to reporting; full snapshots, request-root closure, and review-submit overlays share the same technosphere balance compiler. Candidate eligibility is exact same-flow, different-process, quantitative-reference, and opposite-sign—not Product/Waste or Input/Output semantics.

`crates/solver-worker/src/tidas_process_semantics.rs` owns target-aware allocation. Explicit targets must identify unique Input or Output exchanges whose exact Flow revisions declare `Product flow` or `Waste flow`; the reference pivot is never multiplied by allocation, while non-reference residuals are. Legacy targetless output shares form one process-wide vector, and mixing them with targeted vectors is rejected. A scalar `{}` remains the bounded undeclared fallback, and one full targetless Input/treatment entry is inferred only when the reference exchange/ID is unique and no output-share or targeted vector exists. Multiple quantitative references remain unsupported in default single-column snapshot compilation; `resolve_all_co_product_allocations` provides a pure opt-in multi-output conservation resolver for `k >= 1` co-products, and `snapshot_builder` stages strictly opt-in `common:other -> tiangong:defaultProvider` hint resolution (disabled by default; see `docs/rfc-explicit-provider-and-multi-output.md`). Snapshot compilation keys version-sensitive metadata, reference ports, flow axes, and diagnostics by `(Flow UUID, resolved version)`, while pruning unreferenced historical revisions before compact indexing. Selected LCIA Method factor references are resolved separately in bounded batches: factor-only Elementary Flow revisions enter frozen source closure as support and recursively close their supporting documents, but never enter the inventory-derived matrix/provider Flow universe. Build identity records `tidas-reference-allocation-v5`, `signed-flow-balance-v1`, boundary policy, `exact-flow-version-reference-unit-v2`, and `selected-lcia-factor-flow-support-v1`; coverage is `snapshot_coverage.v3`.

`crates/solver-worker/src/readiness.rs` owns the worker-side verification gate for automated data production. It turns coverage, sparse payloads, and optional reference-port/balance evidence into `matrix_readiness_report.v2`. `closed` boundaries block unresolved technosphere coefficients; explicit `open/cutoff` boundaries retain them as auditable warnings. Callers must not reimplement balance/routing, singular-risk, LCIA, or factorization checks outside the worker.

`crates/solver-worker/src/review_quality_diagnostic_runner.rs`, `crates/solver-worker/src/worker_jobs.rs`, and `crates/solver-worker/src/bin/review_quality_diagnostic_runner.rs` own the current Review Admin quality-diagnostic runtime. The runner claims `review.quality_diagnostic` jobs, reads all active Root/Reference Review targets, places every pending Process into one request-root closure snapshot, and projects matrix-readiness completeness and compute facts into `clear / findings / not_evaluable`. Data findings always complete as informational reports with empty worker blocker fields; only runtime failures use `failed`, and no result mutates Review state.

`review_submit_gate.rs` remains only as an offline fixture. The production `review_submit_gate_runner` binary and worker-job adapter have been removed. Current product submission never enqueues or waits for a Gate result; review-quality behavior belongs in the diagnostic runner.

### Maintenance worker

`crates/solver-worker/src/bin/maintenance_enqueue.rs` is the operator/timer entrypoint that enqueues worker maintenance jobs through `private.worker_enqueue_job`. `crates/solver-worker/src/bin/maintenance_worker.rs` is the `worker_jobs` consumer for maintenance work that should be observable through the shared job lifecycle. It claims `worker_queue=maintenance` and dispatches these job kinds:

- `lca.snapshot_gc`
- `lca.result_gc`
- `worker.artifact_gc`
- `tidas.package_artifact_gc`
- `national_carbon.process_flow_graph_cache_build`

The maintenance worker is intentionally a thin orchestrator over the existing `snapshot_gc`, `result_gc`, `package_gc`, and `process_flow_graph_cache_builder` binaries. Those binaries keep their own safety rules, object-first behavior, active snapshot/package protections, cache-prefix contracts, and PostgreSQL advisory locks where applicable. Package GC fixes one `as_of` per run, rechecks each artifact before object deletion, then performs bounded stale-cache/export-detail cleanup without deleting canonical `worker_jobs` history; its checked-in systemd timer enqueues dry-run work by default. The process-flow graph builder emits the national-carbon global non-elementary process/flow graph, binary adjacency/edge payloads, worker-computed layouts, geo-map views, and browser lookup indexes; its `expanded2d` layout is grouped by level-3 classification before being fitted to a relation-first topology and uniform overview silhouette so the frontend does not derive layout coordinates at runtime. Cache v2 nodes and metadata expose separate level-1 and level-3 cluster ids/labels, while geo-map views include worker-derived process links, scoped graph indexes, and world/china projected layouts. The `worker_jobs` layer records dry-run/execute intent, phase/heartbeat, exit status, stdout/stderr tails, parsed `[summary]` metrics, and an operator-only `maintenance_gc_report` artifact metadata row for operator visibility. Child stdout and stderr are drained concurrently into independent fixed 1 MiB tail buffers; diagnostics record total observed bytes and truncation flags, so a verbose maintenance binary cannot make orchestrator memory grow with total log volume.

The `result_gc` binary rechecks each candidate under a row lock and stages the database deletion before attempting storage removal. The [result contract](../lca-api-contract.md#历史结果保留与清理) describes retained references and uncertain outcomes. The maintenance worker continues to consume the existing batch summary.

Generic `artifact_gc` consumes only bounded Database Engine #309 scope-closure candidates under the current maintenance-job lease and database claim token. It validates and deletes the configured bucket-relative object only for `object_delete` claims, treats object absence as idempotent success, and repeats bounded detail cleanup while the token remains valid. After process loss following a partial tombstone, Database reclaims the pending row under a fresh token as `detail_cleanup` with no locator and `objectDeleteRequired=false`, so Worker completes details without deleting again. Object-delete failures are reported for retry without premature tombstoning.

### Shared resource and object-I/O primitives

`crates/solver-worker/src/resource.rs` defines the reusable `worker.resource-profile.v1` contract. Heavy job families can admit owned-memory estimates, temporary bytes, object download/upload bytes, cache bytes, stage-window bytes, and concurrency before work begins. Rejections expose stable `resource_admission_rejected`, `artifact_limit_exceeded`, and `operation_cancelled` classes. Phase measurements separate owned estimates from process RSS and Linux cgroup v2 `anon`, `file`, `memory.current`, and `memory.peak`.

`crates/solver-worker/src/storage.rs` retains the existing byte-returning and file-upload methods for compatibility. New or migrated heavy paths must prefer `download_object_url_to_file` and `upload_object_key_file_bounded`, pass an explicit task-specific byte cap, and optionally pass an expected SHA-256 and cancellation token. Downloads stream into an adjacent temporary file and publish the destination only after limit/hash/cancellation checks pass. Multipart uploads hash and admit the source before network work, use a fixed part buffer, and abort the multipart upload on a detected cancellation or failure. Calculation Bundle release evidence now uses this file path; the smaller numerical HDF5, package, graph-cache, and solve paths retain their existing transport until separately migrated.

### Package worker

The package worker handles:

- `export_package`
- `import_package`

It also owns package-job artifacts and diagnostics. V2 imports filter exact review-field diagnostics after unchanged validation, then choose whole-package atomic insertion when every record passes or the existing root-group fallback otherwise. Database #654 owns bounded staging/finalization; Toolkit #205 supplies structured required-property diagnostics. Full reports retain ignored issues and skipped existing identities. Import validation uses the same `tidas_cli.rs` adapter and a streaming hash/count-verified issue spool before conflict checks or inserts; the report retains a deterministic bounded issue sample plus complete counts, never the entire large spool in memory. There is no Python validator or command fallback. `PACKAGE_QUEUE_BACKEND=worker-jobs` claims `private.worker_jobs` rows from `worker_queue=package`, maps `job_kind=tidas.export_package|tidas.import_package` into the same `PackageJobPayload` variants, heartbeats package progress, records terminal `worker_jobs` results, and links package artifacts / export items / request-cache rows back to the canonical `worker_jobs` id. The retired `lca_package_jobs` lifecycle is not optional compatibility: selecting `PACKAGE_QUEUE_BACKEND=pgmq` fails closed before consuming a message.

### Result persistence

Result artifacts are persisted through the worker and supporting runtime storage flows instead of inlining heavy compute payloads into the API layer.

`crates/solver-worker/src/calculation_bundle.rs` owns canonical `tiangong.calculation-bundle.v2` generation. Its technosphere edge schema uses dependent/residual/balancing/reference/routing/activity fields rather than assuming consumer Input and provider Output. Solver evidence records allocation and link semantics versions, boundary policy, and exact flow identity policy. The frozen source-document closure and directional LCI release guarantees remain unchanged; older snapshots without exact signed-flow release evidence must be rebuilt.

Calculation Bundle reads exact release evidence from the current integrity-bound v2 metadata + v1 source-closure chain, the transitional v1 full-evidence sidecar, or a schema-compatible legacy embedded `compiled_graph.release_evidence`. Incompatible embedded evidence fails with explicit rebuild guidance without making the numerical payload unreadable. Compatibility is read-only: new snapshots never serialize the complete graph. Publication uploads source closure, release metadata, numerical HDF5 and index before the database ready record becomes visible; failed pre-publication uploads remain unreferenced objects under the same snapshot directory and are removed by directory-level snapshot/orphan GC.

## Operational Baseline

- Solve result persistence is S3-only; treat `lca_results` as artifact metadata plus diagnostics, not as an inline result store.
- The worker uses a main DB pool plus an optional control-plane pool. The main pool is configured through `DATABASE_URL` / `CONN`, `DB_MAX_CONNECTIONS`, `DB_MIN_CONNECTIONS`, and `DB_ACQUIRE_TIMEOUT_SECONDS`; it must remain on a session/direct connection or session pooler when compute paths use SQLx bound queries. Supabase's known `:6543` transaction endpoint is rejected for the main pool at startup. The control-plane pool is configured through `QUEUE_DATABASE_URL` / `QUEUE_CONN`, `QUEUE_DB_MAX_CONNECTIONS`, `QUEUE_DB_MIN_CONNECTIONS`, and `QUEUE_DB_ACQUIRE_TIMEOUT_SECONDS`; it owns worker-job claim, heartbeat, and terminal-result RPCs. If no queue URL is set it reuses the main pool.
- `WORKER_ID`, `WORKER_JOBS_CLAIM_LIMIT`, and `WORKER_JOBS_LEASE_SECONDS` control solver `worker_jobs` claim diagnostics, batch size, and lease renewal. `TOKIO_WORKER_THREADS` may override solver executor parallelism only with an integer of at least two; unset uses `max(available_parallelism, 2)`. Keep the lease longer than a normal solve/snapshot heartbeat interval and use `BUILD_SNAPSHOT_MAX_CONCURRENCY` for actual snapshot build throttling.
- `snapshot_builder` execution across `lca.build_snapshot`, `review.quality_diagnostic`, `lcia.scope_closure_check`, and legacy live `lcia_result.package_build` is globally throttled via the short-transaction `worker_jobs` phase-lease slot (`phase = 'build_snapshot'`, bounded by `BUILD_SNAPSHOT_MAX_CONCURRENCY`, default `1`, serialized only during millisecond-level slot acquisition with `pg_try_advisory_xact_lock`, and released by transitioning phase on builder exit so no DB transaction stays idle during builds).
- Runtime SQLx queries use non-persistent prepared statements so the worker does not reuse named prepared statements across PostgreSQL session reuse boundaries. Worker-job control-plane RPCs use the control-plane pool plus simple-query SQL, so they can run through Supabase's 6543 transaction pooler without moving compute, package, snapshot, or artifact queries onto that pooler. Terminal-result writes retry only bounded database/transport failures; an identical same-lease database replay is idempotent.
- Snapshot-builder local reports under `reports/snapshot-coverage` are guarded optional diagnostics, not durable artifacts. `SNAPSHOT_REPORT_MODE`, `SNAPSHOT_REPORT_RETENTION_DAYS`, `SNAPSHOT_REPORT_MAX_FILES`, and `SNAPSHOT_REPORT_MIN_FREE_BYTES` control local report writes, retention, and low-disk skipping; object-store snapshot artifacts remain the durable compute payload.
- Queue enqueue and protected writes stay on service-side runtime paths guarded by existing RLS and `service_role` boundaries.
- Worker and snapshot paths require DB connectivity plus the required S3 env set before runtime validation is meaningful.
- Worker-owned DB pools set explicit PostgreSQL `application_name` values for observability. `snapshot_builder` also applies `SNAPSHOT_DB_STATEMENT_TIMEOUT_SECONDS` as a bounded statement timeout; `0` is reserved for targeted manual recovery, not normal production operation.
- TIDAS validation semantics belong to the published Rust tool. Worker retains lease/heartbeat/cancellation, timeout, deterministic evidence, and terminal error projection; it never reimplements those operations in deployment or API repositories.

## Runtime SQL Boundary

This repo still documents and depends on runtime SQL expectations, but durable schema governance belongs in `database-engine`.

Use this rule:

- runtime compute truth here
- durable schema, migration, RPC, and policy truth there

## Cross-Repo Boundaries

- `edge-functions` owns request normalization, auth, enqueue, and polling API behavior
- `database-engine` owns durable schema governance
- `lca-workspace` owns root delivery completion after a child PR merges

## Common Misreads

- API behavior does not belong in the solver repo
- local migrations here are not the workspace-wide schema source of truth
- a merged child PR does not finish workspace delivery

## Local Docpact Push Gate

This repository has a versioned local `pre-push` hook under `.githooks/pre-push` that delegates to `scripts/docpact-gate.sh` and then runs `make check`. The gate resolves the CLI through `scripts/docpact`, so local agent shells do not need bare `docpact` on `PATH`. The hook is the local guard for docpact config validation, enforced doc-governance linting, and worker runtime tests; the GitHub `ci` workflow runs for pull requests targeting `main` and also supports manual dispatch.

### Study explicit model compiler

`src/study` is under `crates/solver-worker`: strict source/normalized/input/result contracts, exact TIDAS document resolution, instance/product-view compiler and existing sparse core execution. Its artifact and semantic identities are separate from ordinary snapshot Process columns. See [the contract](contracts/study-compiler-contract.md). `study_compile` is a local source compiler/executor, not a hosted source exporter or job adapter.

### Study owned runtime

`study::runtime` branches from the existing calculator solver queue, using service-owned source/read/completion RPCs and private Study Storage. Separate default-off method jobs use `method_runtime_contracts` and supervised method native execution; evidence recording and method scalars remain distinct from professional approval. `study_native` isolates preload/compile/solve; `runtime_process` supervises kill/reap and sampled RSS. Scenario uses frozen base factors and inherited base overrides; no live factor/background reload. See [runtime authority, cleanup and qualification](contracts/study-runtime-contract.md).

## Local Model calculation adapter

`study/local.rs` adapts editable canonical Model inputs and explicit aggregated backgrounds into the existing graph/compiler/core. `bin/model_calculate.rs` loads verified local factors and writes an independent Run. Local runtime budgets do not redefine hosted Study bounds or authorization. The [compiler contract](contracts/study-compiler-contract.md#independent-local-model-input) owns the local input and scientific boundary; `scripts/package_model_runtime.py` owns native package production, with Linux/Windows dependency relocation in `scripts/model_native_platforms.py` and independent numerical qualification in `scripts/qualify_model_runtime.py`, while CLI owns local installation and configuration. Shared compiler/core behavior remains independent of installation.

Public local Model distribution is owned by `.github/workflows/model-runtime.yml`,
with corresponding-source collection and complete-matrix verification in
`scripts/collect_model_release_sources.py` and `scripts/verify_model_release_assets.py`.
The [release runbook](model-runtime-release.md) keeps publication separate from hosted execution.

The `snapshot_builder --provider-impact-input` entry runs native provider selection over a frozen document set and compares candidate content with its baseline. The report includes downstream Processes and Models that reference them. [Frozen input and report contract](../provider-impact-diagnostic-contract.md)

The local diagnostic accepts either the original bounded JSON input or a framed stream with explicit document, model and overlay counts. Both use the same source validation and two native matrix assemblies. The framed writer serializes the complete evidence of each phase before releasing copied document bodies. Its bounded summary binds the remaining records by byte length and digest. The consumer owns any authenticated directory checks and verification against the complete reviewed file.

The provider-impact entry selects its dedicated argument parser from raw argv before parsing online environment-backed options. Frozen source reads use the compiled source-closure byte limit. Database-backed snapshot reads retain deployment-selected limits through the same source boundary.

## Historical result materialization

`historical_result_producer` and `historical_correction` own explicit byte-bound historical operator replay and source-bound method material. They use a dedicated executable descriptor and retain original source selection and compilation policies. The ordinary Worker calculation contract is unchanged. The [historical producer contract](contracts/historical-result-production-contract.md) owns input and file semantics.
