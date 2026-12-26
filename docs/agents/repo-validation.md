---
title: worker Validation Guide
docType: guide
scope: repo
status: active
authoritative: false
owner: worker
language: en
whenToUse:
  - when a tiangong-lca-worker change is ready for local validation
  - when deciding the minimum proof required for solver, worker, script, runtime-contract, or docpact changes
  - when writing PR validation notes for tiangong-lca-worker work
whenToUpdate:
  - when the repo gains new canonical validation wrappers
  - when change categories require different proof
  - when runtime SQL or parity-validation expectations change
checkPaths:
  - docs/agents/repo-validation.md
  - .docpact/config.yaml
  - .env.example
  - Cargo.toml
  - Makefile
  - crates/**
  - scripts/**
  - tools/bw25-validator/**
  - supabase/migrations/**
  - docs/lca-api-contract.md
  - docs/scope-closure-contract.md
  - docs/matrix-readiness-report-contract.md
  - docs/review-quality-diagnostic-contract.md
  - docs/ai-worker-contract.md
  - docs/edge-function-integration.md
  - docs/frontend-integration.md
  - docs/provider-linking.md
  - docs/implicit-regional-supply-mix-modeling.md
  - docs/implicit-regional-supply-mix-modeling.en.md
  - docs/tidas-package-contract.md
  - docs/agents/contracts/scope-closure-memory-and-result-contract.md
  - .github/workflows/**
  - .githooks/pre-push
  - scripts/docpact
  - scripts/docpact-gate.sh
  - scripts/install-git-hooks.sh
lastReviewedAt: 2026-12-27
lastReviewedCommit: a04a45dda851f5c5b7caaf3518ac0bdef7788205
lastReviewedNote: "Reviewed fail-closed opt-in darwin-arm64 CI_LOCAL_PLATFORMS routing in model-runtime.yml; ordinary worker and publication contracts retain their existing rules."
related:
  - ../../AGENTS.md
  - ../../.docpact/config.yaml
  - ./repo-architecture.md
  - ../../docs/lca-api-contract.md
  - ../../docs/scope-closure-contract.md
  - ../../docs/matrix-readiness-report-contract.md
  - ../../docs/review-quality-diagnostic-contract.md
  - ../../docs/ai-worker-contract.md
  - ../../docs/tidas-package-contract.md
  - ./contracts/scope-closure-memory-and-result-contract.md
  - ./contracts/portal-lcia-projection-contract.md
---

The periodic lease heartbeat timing test uses Tokio 1.50.0 paused virtual time through the dev-only `test-util` feature. The initial heartbeat and four periodic renewals remain required; production timers and missed-tick behavior are unchanged. This isolates the assertion from host scheduling while retaining cancellation tests.

## Study runtime qualification boundaries

Use the [Study runtime contract](contracts/study-runtime-contract.md) for the
real actor API, source resolver, native child, Storage and fenced callback
qualification. The sanitized PostgreSQL service-seam observation under
`crates/solver-worker/tests/fixtures/study-runtime` checks exact producer names
and ordered arguments; naming symmetry is not a database API contract.

Keep ordinary source-to-Run receipts separate from fault-controlled cancellation
proof. A loopback server holding an exact real LCIA asset can establish that a
running native preload is cancelled and reaped before publication; the induced
delay is not throughput or production timing evidence. Component RSS/kill/reap
receipts do not establish per-job RSS measurements when terminal job records no
longer retain intermediate heartbeat diagnostics. Production containment and
capacity require their own evidence.

The standard-library qualification helpers use `zip(..., strict=True)` and need
Python 3.10 or later. Check the selected `python3` before `make check`; macOS's
Apple Python 3.9 does not satisfy that language requirement. The local Study
verification used the existing Homebrew Python 3.13 without dependency changes.

## Default Baseline

Unless the change is doc-only repo-maintenance work, the default baseline is:

```bash
make check
cargo clippy -p solver-worker --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
```

Treat the last two commands as non-negotiable hard gates after code changes.

### Exact requested Process revisions

Run `cargo test -p solver-worker --bin snapshot_builder` and `cargo test -p solver-worker --test provider_impact_cli`. Include older public roots with newer public or actor-owned draft versions, permitted owner drafts, changed ownership, review and team restrictions, excluded states, duplicate identities, same-UUID background conflicts and missing versions. Compare the selected axis and reference ports in dependency traversal and final compilation. Check stable legacy configuration bytes with no supplemental root, and fingerprint sensitivity to a supplemental source change. An unchanged aggregate score alone cannot establish root identity.

### Closure decisions and excluded candidates

Run `cargo test -p solver-worker --bin snapshot_builder closure_diagnostics_` and `cargo test -p solver-worker --lib local_reports::`. Compare the full and selected graphs under the same policy. Cover strict ambiguity, overlapping lineage, default volume, an enabled hint that fails, a root-only revision, an invalid supplier, an unavailable exact Flow revision and a genuinely empty pool. Check the selected row identities, actual allocations and matrix terms separately from diagnostic counts. Verify redactions, event and byte limits, private creation, collisions, retention, low disk space, disabled reporting and a later coverage failure.

### Routed self-supply and readiness

Run `cargo test -p solver-core validator`, `cargo test -p solver-worker --lib diagonal` and `cargo test -p solver-worker --bin snapshot_builder`. Compare self-supply of 1.5, 1, a small positive input, a large signed credit and a pre-routing ratio diluted across providers. Exercise cutoff and tolerance boundaries, duplicate triplets, both risk waivers, disabled factorization, missing evidence, private identities and sample truncation. An invertible matrix with a non-positive routed diagonal must not pass readiness. Repeat on the original frozen operator before interpreting any historical difference.

### Offline productivity and provider diagnostics

```bash
cargo test -p solver-core productivity
cargo test -p solver-worker --lib provider_volume
cargo test -p solver-worker --test productivity_preflight
cargo test -p solver-worker --bin snapshot_builder
cargo test -p solver-worker --test provider_impact_cli
```

Exercise both the unchanged default command and the explicit request in the [matrix readiness contract](../matrix-readiness-report-contract.md). Check the nested policy outcome, independent LU state, forward and transpose residuals, signed evidence, unchanged frozen shares and protected infrastructure. A successful CLI invocation only confirms report generation. Replaying a sparse archive cannot establish provider or publication readiness.

### Study method assessment qualification

`make study-method-check` checks the exact adopted portable source and isolated
sixteen-primary-category arithmetic with an independent 80-digit Decimal oracle,
plus adversarial provenance, mapping, scale, unknown-factor and decomposition
cases. Rust tests compare the native output with that oracle-checked fixture.
`make study-method-native-check` additionally writes fresh native output under
`reports/study-method` and runs the independent oracle over it. The fixture is
explicitly isolated arithmetic, never a source-complete Study or conformity case.
No external Python package is needed for these gates.

For a bounded actual replay use the [method assessment contract](contracts/study-method-assessment-contract.md)
and exact original prepared/result/SourceSnapshot bytes plus read-only canonical
baseline metadata. Bind all original and emitted byte hashes and retain the
private candidate/facts outside Git. Check all twenty separate requirements,
known cutoffs/coverage gaps and false qualification flags. Negative cases must
reject byte/source substitutions, unknown approval/job fields and output-path
replacement. Original artifacts must stay unchanged. The existing two-method,
four-cutoff cement Study remains an actual incomplete/negative case; a complete
real positive case and professional judgment are still unavailable. A successful
offline invocation is not Database/Edge/report/authorization qualification.
The separately gated method runtime additionally needs exact service-context,
three-artifact download/current-rights recheck, native selected-factor budget,
immutable publication, lost-ack retention and formal reconciliation proof.
Run `make study-method-check` for the independent scalar/catalog oracle and
reproducible closed schemas; actual cross-owner qualification remains separate.

The 2026-11-04 bounded source/native assessment at exact source
`6d33613e2ed969e76a9cb42ab7bf6e9a70b9e352` used a locked macOS arm64 debug
build with SHA256
`4f161bf96ed9f0dc1cb49c187d2b15bb65d8388856f66dc99536d8b671780b07`.
A synthetic 25-method × 128-axis shape completed with 3,200 evidence records,
2,129,770 facts bytes, 28.64 seconds and 202,211,328 bytes sampled peak RSS.
A 3,199-record admitted ceiling rejected that shape before source expansion.
The 8,175-record shape failed closed with `resource_limit`; its evidence rows
alone cannot fit the 4 MiB envelope. The absolute 8,192-pair cap does not promise
successful execution for every metadata/dimension combination. No supervisor
stop was required and every owned child was reaped.

These measurements use actual pinned factor values with synthetic model/unit
support and are not source-unit suitability, hosted capacity or real-study
qualification. The same native pipeline produced six matched factors and ten
gaps for one axis with all sixteen primary methods; N/W remained unavailable.
See the [structural coverage limit](contracts/study-method-assessment-contract.md#material-p1-coverage-limit)
for why current exact-source complete-sixteen eligibility is unreachable.
Keep server admission, byte caps, outer containment and real actor/job/Storage
qualification separately evidenced; never replace them with this local table.

### Study P0 offline qualification

The Worker-owned [P0 profile](contracts/study-p0-calculation-profile.md) is an
offline baseline with `runtimeEnabled=false`. Run the independent exact oracle
and its adversarial checks with `make study-p0-check` (also included in `make
check` and the Rust CI workflow). The scripts use only the Python standard
library. `make study-p0-native-check` additionally runs the existing Rust
core/allocation test and validates its fresh native result file, stopping if
either fails. The equivalent commands, followed by focused legacy-stage checks:

```bash
mkdir -p reports/study-p0
STUDY_P0_NATIVE_OUTPUT="$PWD/reports/study-p0/native.json" cargo test -p solver-worker --test study_p0_benchmarks
python3 scripts/check_study_p0_benchmarks.py --native-results reports/study-p0/native.json
cargo test -p solver-worker --lib tidas_process_semantics
cargo test -p solver-worker --lib signed_flow
cargo test -p solver-worker --bin snapshot_builder allocation_
cargo test -p solver-worker --bin snapshot_builder factor_coverage_
cargo test -p solver-worker --bin snapshot_builder release_metadata_
cargo test -p solver-worker --bin snapshot_builder nonregional_
```

Record the actual command, source revision, toolchain and native-library setup.
The small core and allocation cases do not qualify a Study model compiler or
business pilot. Offline diagnostic expectations are not evidence that a new
runtime request path rejects those inputs. The existing snapshot tests cover
their own parser/coverage/metadata stage. The historical cement candidate remains
unqualified; no production payload or account access is needed for these tests.
Retain or remove `reports/study-p0` explicitly after preserving needed evidence.
No container, database or storage resources are created by these commands.

The separate real-data projection is checked by `scripts/check_study_p0_cement.py`
and ten negative tests, also included in `make study-p0-check`. Its direct
characterized subtotals are not complete LCIA scores or business qualification.
To repeat source verification, supply an explicitly retained, read-only packet
containing `cement-process-exact.json`, the nine exact `flow-<id>-<version>.json`
responses and `support-public/{flowproperties,unitgroups}.jsonl`. These inputs
stay outside Git because API wrappers can contain account metadata. The checker
prints only aggregate pass/fail scope and never copies the packet. Optional
public method verification checks the pinned compressed/decompressed cache,
original method XML and exact source defaults:

```bash
python3 scripts/check_study_p0_cement.py \
  --source-packet /absolute/private/read-only-packet \
  --static-cache /absolute/platform/public/lciamethods \
  --data-root /absolute/data
```

Without those optional inputs the check proves only committed projection
consistency and independent arithmetic; its output explicitly marks source
verification as false. With them it proves the declared acquisition-packet and
static-source binding, not a hosted runtime, full provenance closure, licensed
paper redistribution or scientific review. Preserve the reference-scale and
source-review-status findings rather than treating public state as review.

### HDF5 result query projections

Run `cargo test -p solver-worker --lib query_artifact` and
`cargo test -p solver-worker --lib result_query` plus the default baseline.
The v2 fixture under `crates/solver-worker/tests/fixtures/final-result-v2` is
produced by the actual Release encoder, not by Worker. Preserve its canonical
inputs, file/manifest receipts and independent expected negative, sub-epsilon,
zero and exact-version values. The reader must reject cross-format receipts,
corrupt files/indexes and duplicate CSR columns across page boundaries. Loopback
v2 tests cover signature-before-storage, precise Result identity, publication vs
privileged-readiness cursor binding, filter/version changes, withheld ancestor
metadata and cache format conflicts. Readiness responses bind the actual running
executable digest. These tests do not prove consumer authorization or deployment.

`libz-sys` 1.1.31 is required by the qualified lock for native compressed readback:
1.1.24 disabled default allocators when HDF5 selected only static/zlib features.
Do not replace these cross-process compressed fixtures with same-process
write/read-only tests; optional compression can otherwise hide this failure.

Canonical fixtures cover zero/negative/sub-epsilon bit parity, multiple versions,
258 processes across the 256-row boundary, directional/location CSR pagination,
missing/duplicate/out-of-range records, decompression/output budgets and corrupt
source/query files. Loopback object-store/HTTP tests cover authentication before
storage, exact cursor binding, concurrent preparation deduplication, active-read
pins, capacity refusal and disposable-cache ownership/cleanup. They use synthetic
credentials and do not target hosted storage or a database.

Record build, local first-open and warm-read timing with declared sample counts;
a local synthetic result is not production S3 latency or full-library capacity
proof. Actual rollout also requires Database/Edge exact-publication/subset
permission tests, revocation and download-range tests, consumer browser checks,
representative real Bundle capacity measurements and infrastructure qualification.
The service's memory admission estimate is not a measured hard RSS guarantee.

Run the opt-in local timing with `cargo test -p solver-worker --lib
synthetic_query_layout_timing -- --ignored --nocapture`. On macOS ARM64 with the
debug build on 2026-10-30, 4,096 processes × 25 impacts, one inventory item and
3,510 LCI nonzeros produced 1,214,929 artifact bytes: build/readback 1,761 ms,
verified local open 77 ms, and 1,000 paired LCI/LCIA warm reads p50/p95 135/148 μs.
This very sparse synthetic sample excludes S3 transfer, HTTP, production-scale
inventory diversity and RSS qualification; it establishes no production SLA.

### Worker claim recovery

Run the baseline plus `WORKER_CLAIM_TEST_PORT=<isolated-loopback-port>
./scripts/test_worker_claim_recovery.sh`. The runner creates and drops only its
own uniquely named synthetic database; it requires PostgreSQL client tools and
an isolated local server accepting the `postgres` user. CI runs this gate against
PostgreSQL 17. The real TCP proxy covers a lost claim response, lost COMMIT
acknowledgement, delayed COMMIT across multiple reconciliation deadlines,
COMMIT rollback, connection-return ping loss, caller cancellation, saturated-pool acquisition, lease expiry
and replacement, one-attempt recovery, and preservation of another checked-out
connection. The ordinary unit suite marks this infrastructure test ignored; the
explicit CI gate must run it. It does not prove hosted-pooler deployment.

### JSON number precision

Run `cargo test -p solver-worker --lib roundtrip` with the locked dependency graph. Check a small positive and negative value, adjacent binary64 values, subnormals, signed zero, finite extremes and integer bounds. Exercise actual HDF5 encode/decode, the compressed source-closure sidecar and the canonical bundle writer. Preserve the stored digest while changing an input by one representable step in each direction. Both alterations must fail. Compare frozen operators by coordinate and full unit-demand scores before inferring materiality. Measure input parsing separately from solver time. Use `calculation_contract` with no arguments to inspect the identity offline.

### Nonregional LCIA source defaults

Run the baseline gates plus the `nonregional_`, `c01_`, and `c02_` snapshot-builder tests and the library `lcia_nonregional`, `calculation_contract`, `calculation_evidence`, `signed_flow`, `readiness`, `db`, `queue`, and `snapshot_source_closure` tests. Cover exact `(flow_id, flow_version, exchangeDirection)` biosphere `B` / LCIA `C` axis separation across both Mode A (`directional_lcia = false`) and Mode B (`directional_lcia = true`), dual-direction opposite-sign CFs (e.g., Water use), zero wrong-direction characterization on Output-only CFs, preservation of historical `unique_supported_direction_by_flow` replay only when `biosphere_axis_policy` is absent, fatal (`unsupported_direction > 0`, `invalid > 0`) versus normal (`unmatched > 0`) LCIA coverage separation across readiness/build/reuse/solve gates, isolation of global `private.lca_active_snapshots` from `include_user_id`/`data_scope`/`request_roots` builds, same-process net exchange merging and controlled avoided-burden balancing (`BalanceSignMode::AvoidedBurdenSameSign` for negative Product Input and negative Waste Output while leaving positive co-product Outputs uncredited and preserving singular/self-loop safeguards), and calculation contract fingerprint invalidation.

For `sparse-signed-flow-balance.v3` with `lcia_static_cache 1.2.5`, inspect the built `calculation_contract` binary with no arguments and verify `c786725f43ea793a8752fe18fe262f59b2d6991a55a2217e4fa54fb9f7ede51d`. Run the `annual_volume_` and `split_by_process_volume_` tests. Verify that both explicit missing markers fall back to 1 when no language supplies a value and that 9999 remains a valid measured quantity. Check rejection of `a04ab5d9…`, `00cd4be0…` and `63db28fd…` for new computation, reuse and Study prepared inputs, with historical snapshot decoding intact. Run the `small_nonzero_entries` and `c01_ordinary_solver` tests to exercise tiny signed coefficients, exact cancellation, amplification, cached unit and batch solves, and both coverage settings. Keep deployment and activation separate from these offline checks.

Verify the checked-in prepared defaults against the original Data checkout and unchanged Platform cache (both are read-only):

```bash
python3 scripts/build_lcia_nonregional_defaults.py --data-root /absolute/data --cache-dir /absolute/platform/public/lciamethods --output crates/solver-worker/src/lcia_nonregional_defaults.json --verify
LCIA_TEST_STATIC_CACHE_DIR=/absolute/platform/public cargo test -p solver-worker --bin snapshot_builder nonregional_real_bundle -- --ignored
```

The generator refuses overwrites unless verifying existing bytes. It checks all 25 original XML hashes, the exact cache asset and complete numeric multisets, then requires one native absent/blank default per group. Source/default corruption must fail verification. This qualification covers the full method bundle and mixed inventory selection, not a full production Process library, hosted DB/Storage execution, cache migration or deployment. Record those limits separately; existing completed upstream scans require a fresh request under the explicitly activated calculation contract; historical evidence is retained.

### LCIA method metadata and existing snapshots

For canonical metadata changes, run `cargo test -p solver-worker lcia_method_metadata`,
`cargo test -p solver-worker --bin snapshot_builder`, and
`cargo test -p solver-worker calculation_bundle` as well as the baseline. Cover
canonical and legacy localized names, method-specific result labels, missing/invalid
text, unchanged factor/identity data, CSV/XLSX values and Portal's frozen-name check.
The source-fingerprint regression must distinguish the old ordinary snapshot cache.

Native candidate qualification additionally requires a separately isolated DB/queue
and Storage plus the actual consumer/Edge configuration and exact original public-100
Manager BuildV2 inputs. Retain a completed scan under calculation identity A and its
old snapshot/package, then explicitly activate identity B with the Worker-owned
descriptor and an exact expected-A precondition. A normal new check with unchanged
source/scope/policy must create a distinct B scan and new snapshot/certificate/build
evidence; another identical B request must share that B scan. A retry of the original
request token must remain bound to A. Preserve all A evidence and prove actual
candidate/builder identities. The scanner identity stays unchanged for calculation-only
changes; the historical R4-to-R5 metadata migration is not the algorithm rollout mechanism. `WORKER_ID` does not isolate a shared solver queue;
`SNAPSHOT_BUILDER_BIN` has fallback candidates, so record the program actually used.
A new token alone can reuse a completed scan and its old snapshot. Verify the
versioned warm-history recovery through actual preview and CSV/XLSX downloads; a
cold-only empty-environment run does not qualify it. Owner-draft admission, Portal
publication and unrelated Process saves are outside this original R1 validation. Local unit
tests and synthetic E2E fixtures do not establish original-consumer acceptance or a
production deployment.

The local `pre-push` hook runs the docpact gate first and then runs `make check`. The GitHub `ci` workflow runs for pull requests targeting `main` and also supports manual dispatch. Check for an existing run at the submitted head before dispatching another run.

### CI dependency cache qualification

Rust CI installs SuiteSparse, OpenBLAS, LAPACK and pkg-config before
collecting native identity. The cache key binds the runner image, full installed
package versions and architectures, alternatives selections, compiler and
pkg-config versions, and the fingerprint/workflow implementation. Missing or
failed evidence stops before cache lookup. Every fallback prefix retains this
native identity; Rust toolchain, Cargo configuration, lockfiles and build
variable prefixes remain part of the action's environment identity.

Only dependency compilation and Cargo source caches are reused. Workspace crate
outputs, installed tool binaries and failed builds are excluded. Format, Clippy
and all existing Rust tests run on both a cache hit and a miss. Native fingerprint
fixtures run before the cache and as part of local `make qualification-test`;
the existing scope-closure qualification suite remains required.

For changes to this cache, record comparable cold and warm manual runs at the
same source and native key, including restore/save overhead and cache size.
Separate compilation from test execution: the original run 34760671018 spent
113 seconds compiling for Clippy and 155 seconds compiling the test profile;
its 229-second Test step is not solely test-body execution. This is a baseline,
not evidence of the new cache's speedup.

## Python dependency smoke

The focused Python 3.12 Linux job installs `tools/bw25-validator`, checks installed dependency consistency, and runs its secretless synthetic Brightway/HDF5/CLI suite. See [dependency maintenance](dependency-maintenance.md) for exact commands, path selection and platform/qualification limits. This does not replace native Rust CI or frozen real-data parity proof.

## Manual LCIA validation destination proof

`validate_lcia_targets.sh` requires `--base-url` or `LCIA_VALIDATION_BASE_URL`;
the flag overrides the environment variable and an empty flag fails closed.
No hosted destination is inferred. Run the network-free regression with:

```bash
python3 -m unittest scripts/test_validate_lcia_targets.py
bash -n scripts/validate_lcia_targets.sh
shellcheck scripts/validate_lcia_targets.sh
```

The regression intercepts curl and uses synthetic credentials/results. It must
prove that absent, empty or malformed destinations perform no HTTP call, that
explicit loopback/custom destinations preserve the request/result contract,
and that diagnostics do not print the key or rejected URL. `make check` includes
this suite through `qualification-test`; hosted CI also runs it before native
setup. Do not use a production API call to qualify target selection.

## Validation Matrix

| Change type | Minimum local proof | Additional proof when risk is higher | Notes |
| --- | --- | --- | --- |
| `crates/**` solver or worker code | `make check`; hard Clippy gate; hard format gate | run the narrow manual script that matches the touched area, such as snapshot build, full compute debug, or BW25 validation | Record which job family or worker path was exercised. |
| shared resource admission or object file I/O | `cargo test -p solver-worker --lib resource::tests`; `cargo test -p solver-worker --lib storage::tests`; `cargo check -p solver-worker --all-targets`; hard Clippy/format gates | exercise a local no-`Content-Length` response, cancellation during streaming, hash mismatch, preflight oversize rejection, and multipart abort behavior when the object-store test environment is available | Assert stable resource error codes, fixed buffers, and absence of destination partial files. Keep legacy byte-returning APIs compatible, but use explicit-cap file APIs for newly migrated heavy paths. |
| snapshot artifact boundaries / purpose projections | `cargo test -p solver-worker snapshot_artifacts`; `cargo test -p solver-worker --bin snapshot_builder`; `cargo test -p solver-worker snapshot_retention`; `cargo test -p solver-worker storage`; `cargo test -p solver-worker db`; `cargo check -p solver-worker --all-targets`; hard Clippy/format gates | in isolated DB/S3, build a production-equivalent full-library snapshot and record numerical HDF5, release metadata, and source closure sizes separately; prove `sparse.h5` has no `compiled_graph` or source documents, Review baseline/overlay contain only their declared projections, ordinary solve requests no business sidecar, files above 8 MiB use multipart, Calculation Bundle output is unchanged, every SHA/size/format/count mismatch fails closed, and snapshot GC removes all sibling objects plus pre-publication orphans | Keep legacy graph-bearing HDF5 numerical payloads readable even when compiler metadata has drifted; keep schema-compatible graph evidence and v1 full-evidence sidecars bundle-readable, while incompatible evidence fails with rebuild guidance. Deploy readers on all Worker nodes before enabling v2 writers, or drain/restart the fleet as one coordinated rollout; older binaries cannot consume newly written v2 artifacts without duplicating the removed data. Do not cite a synthetic size check as production-equivalent capacity proof. |
| Calculation Bundle / all-unit directional LCI | `cargo test -p solver-worker calculation_bundle`; `cargo test -p solver-worker artifacts`; `cargo test -p solver-core cache`; `cargo test -p solver-worker --bin snapshot_builder`; `cargo check -p solver-worker --all-targets`; hard Clippy and format gates | with safe DB/S3 env, rebuild one snapshot, run `solve_all_unit`, verify manifest-last upload, all compressed/uncompressed hashes, exact 256-process boundaries, query-v2 chunk ranges/hashes without `h_matrix`, reviewed method identities, recursively complete TIDAS source closure, directional LCI parity, and retry byte determinism. Prove a one-method Scope Closure request loads only that frozen method. Include active and off-axis LCIA factors: only factors intersecting the inventory-derived biosphere Flow/direction axis may enter C, source support traversal, or blockers; active Elementary support must include transitive Flow Property/Unit Group/Source/Contact documents while compiled Flow count and provider decisions remain inventory-derived, and active non-Elementary targets fail closed. Exercise multiple admitted snapshots and prove resident cache bytes never exceed capacity, LRU eviction is deterministic, invalidation releases bytes, oversized workloads reject before factorization, and actual UMFPACK peak/retained estimates are reported. | Current snapshots must provide exact source datasets through the integrity-bound v2 release-metadata → v1 source-closure chain; legacy v1 full-evidence sidecars and embedded `compiled_graph.release_evidence.source_datasets` remain readable. Snapshots without an exact evidence form, or with the legacy exchange-only source-closure policy, must fail closed and be rebuilt. Never infer exchange IDs, versions, units, directions, provider output IDs, or source documents from matrix indices or mutable solve-time database state. Sparse factorization fill-in is workload-dependent; tune admission from observed workloads and do not claim an input-independent constant bound. |
| Portal LCIA projection / package build V3 | `cargo test -p solver-worker --lib worker_jobs::tests`; `cargo test -p solver-worker --bin solver-worker`; `cargo test -p solver-worker --lib portal_lcia_projection`; `cargo test -p solver-worker --lib portal_package_ready`; `cargo test -p solver-worker --lib calculation_bundle`; `cargo test -p solver-worker --lib queue`; `cargo check -p solver-worker --all-targets --all-features`; hard Clippy/format gates; validate all three JSON Schemas | against an isolated matching Database migration, execute authoritative V3 input → begin → batch → status → seal → V3 package ready; verify the fixed UTF-8/null framing vector, exact Worker/Database record/relation/content hashes, 500-record and 1-MiB boundaries, response-loss replay, lease loss, package `portalProjectionId`/`portalProjectionContentHash`, and zero visible partial projection. Inject slow authoritative readback/snapshot/calculation/upload/staging/ready steps and prove repeated lease renewal without overwriting precise progress metadata; inject renewal non-ok, transport error, and stall and require the unfinished V3 future to be dropped before another stage. Prove exact 1/2/3-second period and pre-expiry timeout margins, a one-parallelism host still builds a two-thread production runtime, renewal remains live during a CPU-heavy poll, completed work waits for an already-started renewal failure/timeout, clean completion joins the task, and the queue wraps the lazy V3 future only after its existing initial heartbeat. Inject first-fetch response loss and require one exact reused package-ready receipt; prove two fetch failures stop after the retry and a Database non-ok result is not retried. After commit, simulate process death plus a newly claimed job lease and require pre-build readback to return the same receipt without calculation, upload, staging, seal, or mutation. Then run Release package-publish/finalize/readback and anonymous public readback without any artifact locator | V1/V2 payloads must reject projection markers, bypass the periodic renewal wrapper, and retain byte-compatible calculation/package behavior. Unit/mock proof is not the cross-repository E2E gate. Keep `docs/agents/contracts/portal-lcia-projection-contract.md`, Database RPC tests, and Release receipts aligned. |
| solver `worker_jobs` queue backend | `cargo test -p solver-worker worker_jobs`; `cargo test -p solver-worker --lib queue::tests::`; `cargo check -p solver-worker`; hard Clippy gate; hard format gate | when DB/S3 env is available, enqueue one safe `worker_queue=solver` job and run `solver-worker --queue-backend worker-jobs --mode worker` to verify claim/heartbeat/result projection; run against a schema where retired `public.lca_jobs` is absent; verify explicit `pgmq` selection and missing snapshot artifacts fail closed | Prove immutable solve/snapshot blockers are non-retryable, recognized transport/process transients are retryable, and ambiguous protocol/projection/capacity failures remain unclassified. Keep `docs/lca-api-contract.md` and `docs/edge-function-integration.md` aligned with job kind, payload schema, Worker result projection, and retired lifecycle behavior. |
| certificate-grade scope closure / package binding | `cargo test -p solver-worker scope_closure`; `cargo test -p solver-worker snapshot_builder_protocol`; `cargo test -p solver-worker maps_scope_closure_payload_from_database_envelope`; `cargo test -p solver-worker package_v2_requires_complete_closure_binding_and_preserves_check_id`; `cargo check -p solver-worker --all-targets`; hard Clippy and format gates | Run the release qualification harness against the external open-data package twice and require byte-identical non-summary artifacts, manifest, ordering, and logical hashes. Exercise successful discovery with at least 5,000 process-axis entries and require the terminal to remain below its capture ceiling while the verified temporary JSON preserves the complete axis and compact readiness fields; inject missing, truncated, malformed, size-mismatched, and SHA-256-mismatched result files and require protocol failure plus cleanup. Native TIDAS must complete within 60 seconds and 512 MiB peak RSS; the production-shaped complete closure must finish within 10 minutes and 4 GiB process-tree peak RSS. Run the same production issue/root distribution at 1×, 2×, 5×, and 10×, recording wall time, process-tree RSS, TIDAS RSS, Linux cgroup anon/file/current/peak when available, temporary bytes, partition/artifact bytes and counts, descriptor count, maximum object bytes, and cache reclaim. Prove the unified TIDAS/graph/frozen-source/provider/matrix/factorization/LCIA-readiness issue set, blocker/verdict/certificate inputs, exact counts, root membership, and on-demand witnesses are semantically equivalent while `expandedAffectedRootRecordCount=0`. Reproduce an old-layout logical bundle above the storage object limit with deterministic generated/replayed evidence, then prove the v4 binding manifest stays small, ordinary administrative evidence partitions close at 25,000 records or 32 MiB uncompressed, and every physical object is at most 256 MiB. Exercise logical-record sizes at 32 MiB−1, exactly 32 MiB, 32 MiB+1, 36,105,476 bytes, 64 MiB, and above 256 MiB with generated high-entropy and Unicode/newline payloads. Require the oversized-record index and fixed chunks to preserve canonical record-plus-newline relation hashes across two runs, and inject missing, duplicate, reordered, and corrupted chunks. Exercise cancellation or crash/retry at coalesce, administrative/issue partition write, pre-write-set object admission, bounded batch registration, atomic seal, upload, and finalize, with no visible partial write set, orphan, or local temporary leak. Run the exact Database #316 fixture/digest/ordinal contract against matching canonical migrations in isolated local DB/storage. | Keep the package and generated output outside git. Use local fixtures and isolated non-production DB/storage only; never deploy, restart a server, enqueue production work, mutate production state, or update the root pointer for validation. A mock-only traversal is insufficient. Keep `docs/agents/contracts/scope-closure-memory-and-result-contract.md`, `docs/scope-closure-contract.md`, `docs/lca-api-contract.md`, and `docs/tidas-package-contract.md` aligned with Database #316 and the public TIDAS protocol. |
| versioned public-plus-owner-draft snapshot / LCIA evidence | `cargo test -p solver-worker calculation_evidence`; `cargo test -p solver-worker static_lcia_cache`; `cargo test -p solver-worker maps_exact_public_owner_draft_build_v2`; `cargo test -p solver-worker rejects_summary_only_lcia_manifest_before_build_execution`; `cargo test -p solver-worker --bin snapshot_builder`; `cargo check -p solver-worker --all-targets`; baseline hard gates | run ignored `verifies_reviewed_release_bundle_bytes` with `LCIA_STATIC_CACHE_RELEASE_DIR=<next-public-root>` whenever the reviewed static bundle changes; in a non-production environment with DB/S3 available, enqueue one v2 build and verify public `100`, actor-owned `0` with null and non-null team/review metadata, foreign/nonzero rejection, legacy v1 guarded-scope readability, snapshot-index source/identity hashes, per-method JSONL gap count, worker-only build result projection, and solve binding drift rejection | Never use a production data mutation as validation. Keep the complete reviewed manifest plus Edge/Next/Worker source, scope, matrix, and release hashes byte-for-byte aligned; reject summary-only manifests during queue payload validation, preserve old manifest semantics by hash, and reject v1 source/evidence/solve downgrade. |
| snapshot-builder signed-flow linking or routing | `cargo test -p solver-worker --lib signed_flow`; `cargo test -p solver-worker --lib tidas_process_semantics`; `cargo test -p solver-worker --bin snapshot_builder`; `cargo check -p solver-worker --all-targets`; hard Clippy/format gates; `./scripts/build_snapshot_from_ilcd.sh` when safe | exercise Product and Waste reference Input/Output with positive/negative amounts, opposite/same-sign candidates, multi-reference rejection, same-Process opposite-sign candidate inclusion, retained `A[i,i]` below/at/above the diagnostic cutoff, request-root flow-space closure, multi-candidate weights, opt-in explicit `defaultProvider` deterministic binding and fail-closed rejection (with default mode unchanged), multi-output co-product 100% conservation checks, and closed/open/cutoff evidence. For Flow identity changes, include one UUID with two referenced exact revisions plus one unreferenced historical revision; prove exact provider isolation, two compact flow-axis rows, omitted-version freezing, and pruning of the unreferenced revision | Keep `docs/provider-linking.md`, `docs/rfc-explicit-provider-and-multi-output.md`, and both implicit regional supply mix docs aligned. Assert non-negative activity requirements and signed closure, not direction/type-based provider roles. Explicit Flow versions must never be silently replaced by the latest revision. |
| matrix-readiness / signed-balance closure gate | `cargo test -p solver-worker readiness`; `cargo check -p solver-worker --bin matrix_readiness`; hard Clippy gate for the touched binary/module | run `snapshot_builder` or `matrix_readiness --input <fixture> --out <report>` against the closest available target artifact; verify `balance_evidence`, `unresolved_balances`, and explicit boundary-policy behavior | Keep `docs/matrix-readiness-report-contract.md` aligned with schema, blocker/finding code, policy, and next_action changes. Use `PKG_CONFIG_PATH=/opt/homebrew/lib/pkgconfig` on Homebrew setups. |
| frozen provider impact | `cargo test -p solver-worker --bin snapshot_builder provider_impact` and `cargo test -p solver-worker --test provider_impact_cli` | Compare disconnected and transitive consumers, alternative versions, missing dependencies and unchanged overlays. | Inspect the two matrix assemblies, zero unit solves and zero factorization counts in the local report. |
| Review Admin quality diagnostic / pending-review matrix | `cargo test -p solver-worker worker_jobs`; `cargo test -p solver-worker review_quality_diagnostic_runner`; `cargo check -p solver-worker --bin review_quality_diagnostic_runner`; `cargo test -p solver-worker snapshot_builder_protocol`; hard Clippy/format gates | in isolated non-production DB/S3, enqueue one safe `review.quality_diagnostic` job with multiple pending Process targets and prove they enter one request-root snapshot. Exercise complete, source-incomplete, factorization-failed, no-pending-Process, timeout, signal, terminal-protocol and lease-loss cases. | Require `completed + clear/findings/not_evaluable` for every data-quality conclusion, empty `blocker_codes`, null `resolution_scope`, `workflowBlocking=false`, and unchanged Review states. Launch/timeout/signal/protocol faults use `failed`. Never use production enqueue/write for validation. Keep `docs/review-quality-diagnostic-contract.md` aligned. |
| generic AI worker or handler | `cargo test -p solver-worker ai::`; `cargo check -p solver-worker --bin ai_worker`; `cargo clippy -p solver-worker --bin ai_worker --tests -- -D warnings`; hard format gate; run both strict-authoring `tidas ruleset` commands against the governed binary | with an isolated non-production DB and mock/provider test endpoint, enqueue one Process and one Flow `ai.tidas_suggestion.request.v1`; prove claim/heartbeat/result, bounded concurrency, complete/partial/failed outcomes, original-data preservation on all-path failure, unknown schema rejection, provider timeout/429/5xx mapping, and no domain-row mutation | Keep `docs/ai-worker-contract.md`, `docs/lca-api-contract.md`, `.env.example`, ruleset/catalog binding, and model config version aligned. Never put provider keys, raw error bodies, or dataset content in validation logs. |
| maintenance worker_jobs / GC orchestration | `cargo check -p solver-worker --bin maintenance_worker`; `cargo check -p solver-worker --bin maintenance_enqueue`; run touched binaries such as `cargo check -p solver-worker --bin snapshot_gc --bin result_gc --bin artifact_gc --bin package_gc --bin process_flow_graph_cache_builder`; `cargo test -p solver-worker --bin maintenance_worker`; `cargo test -p solver-worker --bin maintenance_enqueue`; run the touched GC/filter/cache tests such as `cargo test -p solver-worker artifact_gc`, `cargo test -p solver-worker snapshot_gc`, `cargo test -p solver-worker result_gc`, `cargo test -p solver-worker --bin package_gc`, or `cargo test -p solver-worker --bin process_flow_graph_cache_builder`; hard Clippy gate for all targets | run a safe dry-run `lca.snapshot_gc`, `lca.result_gc`, `worker.artifact_gc`, `tidas.package_artifact_gc`, or `national_carbon.process_flow_graph_cache_build` worker job in dev when DB and storage env are available; package GC must prove one fixed `as_of`, candidate recheck, object-first marking, bounded cache/export-detail cleanup, same-day terminal maintenance reuse, and zero canonical job deletion; generic artifact GC must prove object-delete-before-complete, missing-object idempotency, bucket/path rejection, bounded claim batches, and retry without tombstoning | Keep `docs/agents/repo-architecture.md`, `README.md`, deployment units, and the package/LCA retention docs aligned with job kind, payload, summary, destructive-execute safety semantics, and fixed stdout/stderr capture limits. |
| package worker import or export flows | baseline gates; real release-binary handshake against the active governed `0.3.4` default; active-source audit proving no Python validator or validator-command fallback remains | validate the largest available package locally with the release `tidas` binary before any server execution; verify `tidas.operation-report.v1`, exact version, `asset_fingerprint`, issue-spool SHA-256/bytes/event count, bounded memory/queue settings, and stable Worker error codes; run the closest safe package-flow helper when isolated DB/S3 is available | The large package fixture remains outside git. Package-job semantics are runtime-sensitive and may depend on storage or DB state; never make a production mutation for validation. Product export additionally applies `product-export-excludes-published-result-120:v1` to `processes` only; support tables, import conflict rules and `state_code` semantics are unchanged, and the marker is traceability evidence, not a cache-invalidation mechanism. |
| package `worker_jobs` queue backend | `cargo test -p solver-worker --bin package_worker`; `cargo test -p solver-worker package_worker`; `cargo check -p solver-worker --bin package_worker`; hard Clippy gate; hard format gate | when DB/S3 env is available, enqueue one safe `worker_queue=package` job and run `package_worker --package-queue-backend worker-jobs` to verify claim/heartbeat/result projection; verify explicit `pgmq` selection fails closed before consumption | Keep `docs/tidas-package-contract.md` aligned with job kind, payload schema, continuation behavior, artifact projection, Worker result projection, and retired lifecycle behavior. |
| runtime SQL expectation docs or local migration helpers | baseline gates plus `./scripts/validate_additive_migration.sh` when the task touches migration expectations | record separately when durable schema proof is required in `database-engine` | Local migration files here are not the workspace-wide source of truth. |
| manual debug, parity, or target-validation scripts | run the touched script with safe args or `--help` when available, plus baseline gates if code changed nearby | `./scripts/run_full_compute_debug.sh`, `./scripts/run_bw25_validation.sh`, or `./scripts/validate_lcia_targets.sh` as applicable | `bw25-validator` is manual-only and out-of-band. |
| repo docs, `.env.example`, or docpact config only | `scripts/docpact validate-config --root . --strict`; `scripts/docpact lint --root . --worktree --mode enforce` | perform route checks for affected intent surfaces such as `solver-runtime`, `package-worker`, or `runtime-sql-boundary` | Refresh review metadata even when prose-only docs change. Keep `.env.example` secret-free. |

Certificate-grade Scope Closure validation must additionally prove that the frozen boundary is exactly `cutoff`, `closed/open` inputs fail with `scope_closure_boundary_policy_must_be_cutoff`, and unresolved provider balances remain warnings with complete evidence. Generic snapshot-builder and matrix-readiness diagnostics keep their explicit three-policy compatibility tests.

Verify administrative and numerical scope independently. Retain administrative documents and validation issues for missing versions. Cover predecessors, model composition, missing targets, provider descendants, reversed discovery order, exact requested roots and dual roles under both provider policies. Run `cargo test -p solver-worker --bin snapshot_builder administrative_history_outside_frozen_axis` to compare a single eligible version against a deliberately expanded historical control. Check the actual provider shares and matrix entries. Verify scanner compatibility separately from any Database selection of R6.

### Scope-closure capacity input modes

Select `real-payload` or `synthetic-cardinality` explicitly. Generated cardinality is scaling evidence only and must never be cited as real-package evidence. Real-payload qualification bounded-reads and preserves every actual package document JSON value, accounts for every package member, and fails rather than silently skipping, replacing, or truncating a document.

Run the tracked qualification layers in this order:

```bash
make qualification-test
# Then run the generated Rust boundary tests named by the root #518 plan.
TIDAS_BIN=/exact/linux/tidas \
SCOPE_CLOSURE_QUALIFICATION_COMPONENTS='<exact component SHA JSON>' \
  ./scripts/run_scope_closure_external_qualification.sh \
  --fixture /absolute/path/to/local-open-data.zip \
  --output /outside-git/external-result

QUALIFICATION_NON_PRODUCTION_CONFIRMATION=I_CONFIRM_ISOLATED_NON_PRODUCTION_TARGETS \
SCOPE_CLOSURE_QUALIFICATION_COMPONENTS='<exact component SHA JSON>' \
  ./scripts/run_scope_closure_provider_qualification.sh \
  --output /outside-git/provider-result.json
```

The external executable requires Linux cgroup v2 evidence and exact TIDAS
`0.3.4`; it emits `cold`, `warm`, `mixed`, and `stale` real-payload capacity
results plus `external-result.json`. The provider executable requires isolated
loopback Database/Supabase/S3 targets and four git-tracked owning-repository
adapters selected by `QUALIFICATION_DATABASE_HARNESS`,
`QUALIFICATION_STORAGE_HARNESS`, `QUALIFICATION_EDGE_HARNESS`, and
`QUALIFICATION_NEXT_HARNESS`. Owner checkouts use canonical sibling directories
`database`, `edge-functions`, and `platform`; the retained `next` evidence component
key does not rename the physical Platform repository. Exact component HEAD, tracked
executable and inside-owner checks remain mandatory; legacy folder aliases are not
a substitute. A missing owner adapter or non-production
credential is an external blocker, never a skipped or synthetic pass.

`make qualification-test` covers missing child fields, wrong exact SHAs, wrong
cache modes, semantic/artifact drift, production fingerprints, secret/locator
or payload leakage, unsafe archives, and cleanup residue. Harness stdout/stderr
and private temporary files are not evidence and are removed before the final
aggregate is written.

For every administrative relation, report record count and p50/p95/p99/max logical and standalone-zstd record bytes with the maximum exact identity; represent empty relations explicitly with zero count. Exercise cold, warm, mixed, and stale cache replay without changing exact event bytes. The generated non-sensitive boundary set covers 32 MiB minus/equal/plus one byte, exactly 36,105,476 bytes, 64 MiB, incompressible content, Unicode/newlines, and oversized human-report fields through the segmented-record contract.

## Isolated Review-Submit Source-Closure Benchmark

Use `scripts/run_review_submit_source_closure_benchmark.sh` for the review-submit source-reference performance gate. Commit the harness first, then pass that exact candidate ref. The runner builds exact baseline and candidate commits in detached temporary worktrees, verifies the candidate contains and self-tests the committed runner/parser/fixture, archives an exact `database-engine` schema commit without using its running project or data volume, and starts a fresh Supabase project with a unique candidate-derived project ID, distinct ports, Docker volumes, Storage S3 credentials, bucket, and object prefix. It refuses to reuse or delete any pre-existing container, volume, or network for the selected project ID.

The Worker-owned fixture uses stable synthetic identities. Before every paired cold run, the runner advances only the dependency Process `modified_at` outside the timed process, then asserts exactly one returned row, the exact Process ID, the unchanged non-empty version, and a strictly newer revision timestamp. This avoids changing fixture documents or bypassing writer triggers while making the source summary cold for both binaries. Variant-specific review checksums and object prefixes independently prevent one exact binary from reusing the other's overlay artifacts. Hot measurements require a separate explicit successful warmup for each variant followed by exact snapshot reuse. Variant order alternates to reduce order bias. Each cache mode requires at least 20 valid samples per exact binary, records the shared legacy `[build_timing_sec].total_sec` field as the primary metric, wall time as supplementary evidence, process-tree peak RSS, raw candidate closure counters, median, nearest-rank p95, population variance, standard deviation, and coefficient of variation, and exits nonzero when either candidate primary p95 regresses by more than 5%.

Never point this runner at `project_id=database-engine`, an existing Database worktree volume, shared ports, hosted Supabase, or production S3. Its JSON evidence contains only local endpoints, fixed fixture identities, exact commits, binary hashes, aggregate statistics, and raw timing/resource samples; it must not contain database passwords or Storage credentials.

## Replay A Previously Successful Calculation

Use this acceptance flow when a matrix-build or allocation-semantics change needs proof against a previously successful calculation:

1. Select a completed calculation whose resolved process closure contains at least one process with co-product allocation data affected by the change. Keep one or more unaffected processes from the same scope as controls.
2. Capture the baseline before replay: the canonical original request and its hash; worker job ID; solve job ID; snapshot ID; result ID; result artifact URL, format, byte size, and SHA-256; and the snapshot process/flow/impact counts plus A/B/C nonzero counts.
3. Replay the same business request with new build and solve job IDs, a new requested snapshot ID, a new result ID, and fresh idempotency/request keys. Do not mutate or reuse the completed task records.
4. Verify that `allocation_semantics_version`, `link_semantics_version`, `technosphere_boundary_policy`, `flow_identity_policy`, `source_closure_policy`, and `source_reference_policy` participate in snapshot and review identity/reuse decisions. Confirm that changed semantics produce a newly built snapshot rather than reusing the baseline; legacy source-reference policy artifacts remain readable but are cache misses.
5. Export and independently validate both results, keeping separate output paths:

   ```bash
   ./scripts/export_latest_matrices.sh --result-id <old-result-id> --base-name before --no-latest-pointers
   ./scripts/export_latest_matrices.sh --result-id <new-result-id> --base-name after --no-latest-pointers
   ./scripts/run_bw25_validation.sh --result-id <old-result-id>
   ./scripts/run_bw25_validation.sh --result-id <new-result-id>
   ```

6. Compare by process and flow UUID rather than matrix index. Record the old/new A and B entries for affected processes, the old/new target LCIA values with absolute and relative deltas, and tolerance results for the unaffected control processes.
7. Perform every replay write only in staging or a local environment with isolated database and object-storage state. Production reads may be used to select or copy an authorized baseline, but production mutation, enqueue, snapshot creation, cache invalidation, or active-pointer changes are prohibited as validation steps.

## Result-120 Numerical Isolation And Product Export

`scripts/run_result120_numerical_isolation.sh` selects exactly ONE scenario per invocation. It never
creates, resets, migrates, starts or stops a database, storage service or container.

```bash
RESULT120_CONFIRM_ISOLATED=I_CONFIRM_ISOLATED_TASK_DATABASE \
RESULT120_TASK_INSTANCE_ID=<task instance id> \
RESULT120_TASK_FIXTURE_FRESH=I_CONFIRM_FRESH_TASK_FIXTURE \
RESULT120_EGRESS_SINK_CONFIRMED=I_CONFIRM_TASK_EGRESS_SINK \
RESULT120_SCENARIO=<one scenario> \
RESULT120_DATABASE_URL='postgresql://postgres:<pw>@127.0.0.1:<task-port>/postgres' \
  ./scripts/run_result120_numerical_isolation.sh
```

The runner builds and pins `SNAPSHOT_BUILDER_BIN` to an absolute path for every scenario that spawns
the builder, and the Rust preflight rejects a missing, non-absolute, non-executable, or
source-stale binary, so a leftover `target/debug/snapshot_builder` from an earlier revision cannot be
accepted silently. No `TIDAS_BIN` is required: `execute_export_package` never invokes TIDAS (only the
import path does), and the product-export scenario asserts the real ZIP bytes it produced.

The task bucket is created fresh under a task-named key with **no MIME allow-list**
(`allowed_mime_types = NULL`), and the suite asserts that effective value. An enumerated list is
deliberately avoided: the Worker uploads HDF5, JSON, JSONL, gzip, the TIDAS ZIP, Parquet, XLSX parts
(`application/xml`, `...spreadsheetml.*+xml`) and vendor types such as
`application/vnd.tiangong.snapshot-source-closure+json+zstd`. A live run failed with
`415 InvalidMimeType` when the list was enumerated, so the bucket is left unrestricted rather than
tracking every type; the bucket is never an existing or shared one, because the freshness preflight
already rejected a non-empty instance. The Auth insert relies on the
Database `trg_sync_auth_users_to_private_users` mirror instead of duplicating the `private.users` row,
and verifies the mirror exists rather than updating the profile broadly.

`RESULT120_TASK_FIXTURE_FRESH` confirms the coordinator reset the instance; the suite additionally
asserts empty `public.processes`/`public.flows` before the first fixture insert. `RESULT120_EGRESS_SINK_CONFIRMED`
confirms a safe task-local webhook sink exists: `public.processes` carries
`process_extract_md_trigger_insert`, an `AFTER INSERT` trigger with no `WHEN` clause that calls
`util.project_url()`/`util.project_secret_key()` and POSTs to an Edge function. The suite probes both
helpers before any insert and fails closed, because a missing Vault secret would otherwise surface
only *after* fixture rows had already fired webhooks.

Network scenarios (`numerical-isolation`, `owner-scope`, `review-diagnostic`, `product-export`) also
require explicit `S3_ENDPOINT`, `S3_REGION`, `S3_BUCKET`, `S3_ACCESS_KEY_ID` and
`S3_SECRET_ACCESS_KEY`. There are no embedded defaults; the bucket name must contain
`RESULT120_TASK_INSTANCE_ID`, and both endpoints must be loopback. `--test-threads=1` serializes the
suite, the Rust guard holds a process-wide mutex, and the run refuses to start when the instance
already has queued or running worker jobs. The same guards execute inside the Rust entrypoints,
because `cargo test -- --ignored` bypasses the shell runner.

`database-only` needs no object storage and is explicitly PARTIAL proof: it covers the Database
eligibility predicates and the export fence predicate only. It never substitutes for the scenarios
that build a snapshot, run provider matching, solve, and inspect the Calculation Bundle.

Fixture lifecycle is coordinator-owned. Identity is allocated before the first write and the
scenario guard is created first, so a failure during seeding still leaves a manifest naming every row
that may exist. The pre-publication baseline inserts only consumer `C` and Unit `U(P)`; the Result row
is inserted by an explicit `WithResult` step at its published state, never created at `100` and then
transitioned. Scenarios seed immutable authored rows whose states are assigned at insert time, so no
canonical trigger is disabled, no constraint is dropped, and the review-controlled-write setting is
never used. Those
rows are protected against UPDATE and DELETE for every role, so the suite does not delete them and
does not claim ownership as a deletion right. Each scenario therefore runs only against a fresh
dedicated task database plus a unique task bucket, and the coordinator resets that instance between
scenarios. A fixture manifest is written on success and on failure. Its inventory is exactly the
resources the suite itself creates, recorded before each insert: the three named fixture Processes
(`consumer`, `unit`, `result`), the five fixture Flows, the Flow Property, Unit Group and LCIA Method,
plus the worker job ids, resolved snapshot ids, package artifact ids, draft Process ids and export
probe Process ids that the scenario created. It is **not** an exhaustive record of every row the run
touches: rows written by Database-side control facts (for example the release control fixture and
`private.reviews` entries) are created by the scenario but are not enumerated in the manifest, and
the manifest does not list bucket objects. The exclusive boundary is that the coordinator assigns one
dedicated task instance and one unique task bucket per scenario and resets that instance between
scenarios; that boundary, not the manifest, is what keeps retained rows from affecting another run.

All five scenarios were executed against an isolated task instance (Supabase `worker-289-result120`,
database `127.0.0.1:62322`, storage `127.0.0.1:62321`) and passed, each after a full task-instance
reset plus Vault provisioning. Verified live behavior:

- `numerical-isolation`: both builds and both `solve_all_unit` jobs completed; the solved axis was
  exactly `[C, U(P)]` before and after the Result Process existed, with identical per-process LCIA
  values (consumer `4.8`, Unit `0.6`) and the published Result absent from the axis; an explicit
  request root naming the Result was refused with
  `request_root_not_numerically_eligible: published_result_process_is_not_a_numerical_input`.
- `product-export`: the packaged Process set was exactly the two public state-100 Units plus the
  `NULL`/`0`/`20`/`200` probe rows, with state `120` absent; `selected_roots` naming the Result
  failed closed with `some selected datasets were not found or are not exportable` rather than
  emitting a package that silently omitted it.
- `owner-scope`, `review-diagnostic` and `database-only` also passed; the dedicated diagnostic kept
  its in-review `20` root while excluding the Result.

Fixture lessons now encoded in the suite: canonical documents must publish
`administrativeInformation.publicationAndOwnership.common:dataSetVersion`, because the Database
`<table>_sync_jsonb_version` triggers derive the `version` column from it and the Portal catalog
projections reject an empty derived version; the candidate scope validates `lciaMethods` against the
reviewed catalog on every call, so assertions must pass a reviewed method axis; the task bucket is
created without a MIME allow-list, because the Worker uploads vendor zstd, Parquet and XLSX part
types that an enumerated list would have to track.

Honest limits: the in-tree tests that run without a database prove fixture *structure* (allocation,
baseline row set, manifest emission on both outcomes, binary-path validation, bucket choice). Runtime
validity is established only by the task-instance runs above, which are not part of the default
`make check` gate.

Cross-repository boundary: the numerical-policy marker producer contract (`numerical_policy_version`
in the server-authored READY `process_filter`) is Worker-owned and tested here. The Edge consumer
validation, the Database Result publication lifecycle, and any end-to-end publication flow are owned
by their own tasks and are not proven by this suite.

## Result retention qualification

Run `cargo test -p solver-worker --bin result_gc` for the regular checks. For changes to candidate selection or deletion order, also use an isolated disposable PostgreSQL 17 instance with an empty `worker_result_gc_test` database. Give the local test role `postgres` permission to create databases in that instance. Point `WORKER_RESULT_GC_TEST_SOCKET` at its absolute Unix socket directory for port 5432.

```bash
cargo test --locked -p solver-worker --bin result_gc database_tests -- --ignored --test-threads=1
```

Each test creates a uniquely named synthetic database and a mock deletion callback. Cases cover reference changes after preview, shared objects, locks, deferred foreign keys, storage failure and retry. Use the workspace resource lifecycle to release the disposable instance and its test databases. No live storage credentials are needed.

## Package retention summary SQL qualification

For changes to `fetch_package_retention_summary`, run the exact source SQL against a
new synthetic database inside an explicitly task-owned `disposable-test` PostgreSQL 17
Docker container. The qualifier verifies ownership labels and refuses remote URLs or
an existing database. Create the container and release it with the workspace development
resource runbook; retain its cleanup receipt.

```bash
python3 scripts/qualify_package_retention_summary.py --container <owned-container> --task <owner> --database worker_retention_<unique_suffix> --output <new-absolute-evidence-directory> --baseline <full-exact-base-sha> --scale 822057 --timeout-ms 10000
```

The independently authored boundary cases check precedence, canonical and legacy
parent protection, active/recent cache protection on either artifact locator, live
artifact protection on either parent identity, absent parents, null identities,
malformed legacy payloads, exact cutoff inclusion, canonical timestamp fallback,
and complete counts/bytes/hits/actions. The fixture uses the deployed query-relevant
partial/covering index shapes and deliberately has no generic `worker_jobs(status)`
index. Set `--worker-rows`, `--artifact-rows`, `--cache-rows` and
`--active-worker-modulo` from bounded aggregate evidence; `0` models no active parents.
Pass `--settings-json <read-only-pg_settings-evidence>` to reproduce only the allowed
planner/executor settings in local fixture sessions. Plans record temporary blocks
and total estimated cost as well as execution time. At each chosen scale, compare
the complete candidate result against the exact baseline when it fits the timeout.
A small scale that fits the baseline timeout
also verifies identical full summaries. Large synthetic scale records bounded local
`EXPLAIN ANALYZE` plans and reports baseline timeout honestly; it is not a remote
execution or a claim that the exact historical timed-out statement is known.
The summary remains exact across all rows; cleanup batch limits do not cap it.

## Minimum PR Note Quality

For object-download transport changes, run `cargo test -p solver-worker --lib storage::tests`
with loopback fixtures. Prove one signed first request for the configured endpoint path/bucket,
presigned/public reads without local S3 credentials, no credential fallback after external denial,
no signed redirect following, and single-attempt 403/404/5xx failures. Retain the byte-cap,
hash-mismatch, cancellation and partial-file cleanup assertions. These fixtures prove transport
behavior; they do not establish which production binary generated a historical request.

A good PR note for this repo should say:

1. which baseline gates ran
2. which job family, script, or manual parity helper was exercised
3. whether any required database-engine or edge-functions proof lives elsewhere

## Docpact Governance Notes

The repo's machine-readable governance source is `.docpact/config.yaml`.

That means:

- governed-doc rules, routing intents, ownership boundaries, and freshness live in `.docpact/config.yaml`
- `.github/workflows/ai-doc-lint.yml` is manual-dispatch fallback and should delegate to the same local docpact gate
- retained explanatory docs stay in `AGENTS.md`, this file, `repo-architecture.md`, `README.md`, and the narrow runtime-facing contract docs under `docs/*.md`

Do not recreate deleted `ai/*` files under a new name. Keep deterministic facts in config and explanatory material in retained source docs.

## Local Docpact Push Gate

Install the versioned local hook once per checkout:

```bash
./scripts/install-git-hooks.sh
```

The `pre-push` hook runs `scripts/docpact-gate.sh`, which delegates CLI lookup to `scripts/docpact` and performs strict config validation plus enforced lint before the push leaves the machine. It then runs `make check` as the local test gate. The wrapper checks `DOCPACT_BIN`, Cargo install locations, Homebrew install locations, and then `PATH`, so local agent shells should not fail only because bare `docpact` is unavailable. The default comparison base is `origin/main`. Override it for unusual stacks with `DOCPACT_BASE_REF=<ref>` or `scripts/docpact-gate.sh --base <ref>`. The gate writes its detailed report to a temporary file so normal pushes do not create `.docpact/runs/` artifacts.

Partial package import additionally runs the package_execution unit tests, full Clippy, real TIDAS 0.3.4 parity fixtures and PostgreSQL group/lease/recovery qualification. Mock or graph tests do not prove real-validator parity. See `docs/tidas-package-contract.md` for v2 policy and capacity boundaries.

For Worker #295 whole-package refinement, prove exact result-path filtering (including parent required issues), untouched raw inputs, valid orphan/rootless/all-existing success, invalid-record root fallback, complete skip/ignored evidence and paired Database #654 rollback/replay/lease tests. Toolkit #205 metadata tests must run with its governed Rust toolchain; a version or asset mismatch remains a deployment blocker.

Heartbeat cancellation fixtures must first observe the real child PID before starting the deliberately failing heartbeat. This establishes the running-child precondition without relaxing heartbeat failure or process-reaping assertions, changing production timers, or excluding tests from the full gate.

## Platform allocation materialization parity

`crates/solver-worker/tests/fixtures/platform_allocation/materialized.json` is the
canonical JSON emitted by Platform's `Worker allocation materialization contract`
regression in `tests/unit/services/lifeCycleModels/util_calculate.test.ts`. It covers
primary and coproduct outputs for exchange-specific and legacy output-share allocation.
Regenerate it in the paired Platform checkout with
`ALLOCATION_PARITY_OUTPUT=/tmp/platform-worker-allocation-fixture.json pnpm jest tests/unit/services/lifeCycleModels/util_calculate.test.ts --runInBand`,
then run Worker with
`WORKER_PLATFORM_ALLOCATION_FIXTURE=/tmp/platform-worker-allocation-fixture.json cargo test -p solver-worker --bin snapshot_builder platform_materialized_allocations_preserve_signed_balances`.
The checked fixture keeps the same assertion available in the ordinary offline gate.
Assertions compare signed per-reference inventory, unique references, cleared allocations
and unit allocation on readback. This proves serialized Process parity; it does not
qualify a production database, published certificate, or deployed cross-service rollout.

Allocation v5 rollout requires the paired Edge request admission and Database
normalizer changes. Recompute affected snapshots and certificates under v5; never
relabel immutable v3/v4 evidence or re-admit Result Process state 120 to numerical input.

Worker #313 qualifies the actual public Toolkit `0.3.4` release from source
`0f14b48c70a56ecf6a6c036930585a18a2e8728f`, with validation asset fingerprint
`64f744ae98aa2bd84555c0946fe5a9a42e5a3cb255ff250c1f9141f321d61b43`.
[The formal release receipt](https://github.com/tiangong-lca/tidas-toolkit/pull/243#issuecomment-6039882114)
binds four published archives and twelve crates. Ignored public-native probes
cover package v1/v2 and materialized groups, Product/Waste Input/Output targets,
64-record windows with a cache-hit Flow, missing/wrong-version context, known-invalid
schema, absent/scalar-empty declarations, bounded legacy compatibility, closed-vector
SparseZero and malformed allocation arrays. Coverage checks are applicability-based;
no fixed seven-check requirement is imposed. Legacy percent suffix compatibility is
semantic evidence; the structural Perc schema still rejects that shape. The isolated
DB/Storage harness additionally proves normal and Review-overlay certificate, cache,
snapshot and BuildV2 numerical behavior with an explicit full residual allocation.
These synthetic qualification receipts do not imply a hosted deployment or an
original business Closure/calculation submission.

The local DownloadServer test fixture ignores only a connection that closes or reaches its unchanged read timeout before any request byte. A partial header timeout/EOF, invalid UTF-8 or actual response write failure remains an error. Regression coverage keeps an idle connection ahead of a real HTTP request and verifies synchronized partial-header timeouts and EOF retain the observed byte count; production transfer deadlines and network behavior are unchanged.

## Scope Closure byte-admitted validation windows

Worker #316 retains the 64 MiB and one-sixteenth memory limit, splitting aggregate windows deterministically while keeping selected document order, exact supplemental Flow identities (including cache hits), native coverage and cache ownership. The offline `validation_batches` regressions cover 64 MiB minus/equal/plus one byte, the observed 146,049,335-byte aggregate, configured-budget rejection, overflow, shared Flow context after splitting and an unsplittable Process-plus-Flow context.

With the published Toolkit 0.3.4 binary, run `TIDAS_BIN=/exact/tidas cargo test -p solver-worker --lib release_validation_batches_complete_production_sized_method_context -- --ignored --nocapture`. This generated synthetic payload totals exactly 146,049,335 bytes, requires complete native document counts and compares every issue event against independent singleton native validation. Record time/peak memory; this is actual-validator synthetic capacity evidence, not a real production package or hosted replay. Existing native Process/context probes and full baseline gates remain required.

## Independent calculation export qualification

Worker #320 phase one requires bundle/export regressions (no eager downloads, default Parquet, CSV actual escaped byte and row boundaries, hashes/counts, cancellation, audit byte reuse), typed upload 413 classification, full `make check`, paired Database/Edge/Platform tests, and original 17,524-process / 25-method non-production qualification. Prove export failure leaves calculated query values readable and repeated reads create no successor jobs. Preserve the independent 438,100-value baseline; never upload private fixtures to GitHub.

Phase-one original full-library execution receipts are retained in [`../validation/2026-10-16-calculation-exports-phase1.json`](../validation/2026-10-16-calculation-exports-phase1.json): each exported member has size/hash/count proof; the independent Parquet-to-CSV row comparison, 413/no-successor/readiness checks, explicit recovery and live authorization/audit reuse retain their bounded outputs. They describe isolated execution, not production acceptance. LCIA CSV/XLSX and Parquet conversion must observe cancellation during record traversal, after work has started.

### Study explicit compiler

Run `cargo test -p solver-worker --lib study -- --nocapture`, followed by the hard fmt/clippy gates. `study_compile --source <absoluteSourceInput> --static-cache <trusted public asset root> --output <privatePreparedArtifact> --result <privateResult>` performs actual TIDAS source parsing, verified static/default factor selection and native solve. The static root contains `lciamethods/cache_manifest.json`. Source JSON and raw acquisition packets may contain private source/owner data; keep them task-owned outside Git. Derived artifacts omit actor/owner IDs and raw source documents.

The [Study compiler contract](contracts/study-compiler-contract.md) defines bounds and exact proof limits. Record source/artifact byte hashes, compiler/calculation identity, toolchain/native setup, elapsed/resource measurements and findings. The task-authored one-node cement model is not proof of a hosted LifecycleModel exporter or source acquisition. W06 must independently validate the actual issuer/job/artifact chain and prove subprocess cancellation, lease loss and late-result fencing.

Study numerical/resource regression checks include the smallest f64 subnormal with allocation before normalization, opposite-sign sub-epsilon connections, explicit final underflow/overflow rejection, and repeated same-source allocation metadata expansion rejected by preflight before instance cloning.

### Study analysis

Run `cargo test -p solver-worker --lib study::analysis` and
`cargo test -p solver-worker --lib analysis_dispatch_uses_exact_declared_seams`,
then the normal full gate. The shared config/fact codec vectors under
`tests/fixtures/study-analysis` must agree with the producer and pinned Node
schema converter; syntax acceptance is not numerical truth or issuance.
`service-seams.json` is an exact schema example, not an observed SQL/ACL receipt.

To qualify the actual native component on its own supported host, build the
selected binary and run the opt-in test with task-owned paths:

```bash
cargo build -p solver-worker --bin study_native
STUDY_NATIVE_BINARY="$PWD/target/debug/study_native" \
STUDY_ANALYSIS_QUALIFICATION_RECEIPT=/absolute/owned/component-receipt.json \
cargo test -p solver-worker --lib analysis_native_component_and_running_cancellation -- --ignored --nocapture
```

That test uses two actual compiled/executed synthetic 64-instance/128-view
inputs, actual native analysis bytes and a private FIFO to hold an analysis
child during cancellation. It checks kill/reap and unchanged prior output;
it creates no database, queue or storage resource. Record binary/source hashes,
artifact size, elapsed time and **sampled** RSS; do not generalize one host or
sample into production capacity/hard containment. On the task Apple Silicon
debug run, two Runs produced520 facts /324748 bytes in157ms with18972672-byte
sampled RSS; running cancellation reaped in1116ms. These are component-only
measurements; the retained receipt binds the executed binary and exact scope.

`STUDY_ANALYSIS_FIXTURE_DIR=/absolute/owned/fixture` with the focused
`native_file_adapter_emits_no_private_locators_and_checks_integrity` test emits
source prepared/result bytes, private service examples and a native request for
consumer tests. The synthetic versions are assigned before prepare/execute;
emitted artifacts/hashes are never repaired to fit a consumer. Do not commit
absolute native paths, claim database issuance from these fixtures, or expose
private service wrappers as report facts. Another binary run must verify the
actual emitted facts against their typed reference.

Real W08 qualification additionally requires exact Database/Edge source,
current actor/source rights, `study.analysis` queue admission, both service
function signatures/ACLs, actual stored immutable facts, cancellation/lease
fences and post-I/O withdrawal. Coordinate a stable owned database generation
with its owner first; no shared or hosted environment is an implicit target.

### Study owned runtime

Run focused `cargo test -p solver-worker --lib study -- --nocapture`, fmt and hard Clippy. Build `solver-worker`, `study_native`, `study_runtime_preflight`, and `study_artifact_reconcile`. Component proof uses `study_runtime_preflight --native-bin <absolute> --directory <private existing directory> --receipt <absolute receipt>`; this tests actual linked arithmetic and resource/cancellation reaping, not source authorization.

Real integration requires the Database/Edge owned Study runtime migrations and actor endpoints. Start the existing daemon with `--mode worker --queue-backend worker-jobs --worker-jobs-claim-limit 1`; use task-owned explicit DB/S3 settings, `STUDY_RUNTIME_ENABLED=true`, absolute native/temp/journal paths and a verified base cache. Never inherit a hosted environment for a local proof. Record exact actor/source/scope/export, compiler input/model/result bytes, task recovery, cancellation and callback evidence. [The runtime contract](contracts/study-runtime-contract.md) distinguishes these from component fixtures and describes unknown-outcome/cleanup handling.

The Linux `ci` native qualification step explicitly runs
`cargo test --locked -p solver-worker --lib linux_exit_rss_race_reconciles_actual_child -- --ignored --nocapture`.
This starts only owned test children, each with at most 20,000 untouched private page
mappings (at most 80MiB virtual; host page size recorded), for at most 24 attempts within one five-second budget. It must observe
an actual missing `VmRSS` row while `try_wait` returns no status, then verify the
bounded reconciliation, successful exit, retained sampled peak and reaping. Its
safe receipt records platform/source, attempts, samples and reconciliation time.
The separately ignored `linux_exit_rss_probe_child` is its subprocess fixture,
not an independent qualification command. Ordinary `runtime_process::tests` use
FIFO-controlled children for successful/nonzero delayed exit, a still-live probe
failure, cancellation/deadline during reconciliation, immediate other-error
failure and reaping. Missing-row parsing is Linux-only; deterministic supervision
cases also run on macOS without altering its production probe behavior. These
prove the supported race and repair, not the cause of the historical hosted
failure whose inner probe error was discarded. Existing advanced component
thresholds and assertions remain required; per-case start diagnostics identify
future failures without including private source/input bytes. Explicit component
failure output includes the closed code, probe kind, PID, sampled peak and
reaped flag even when the test has no tracing subscriber.

### Study W14 independent advanced profiles

Run `cargo test -p solver-worker --lib study::analysis_advanced` and the full
serialized test gate. Published NIST HMAC_DRBG and independent Python profile
vectors, analytic signed/zero/cyclic/allocation/partial controls, uniform-moment
and whole-row dependence controls, type-7 small-N statistics, invalid-sample and
identity/boundary negatives are required. Existing W08 and P1 suites stay intact.

`STUDY_ADVANCED_FIXTURE_DIR=/absolute/task-owned/fixture` with
`actual_native_input_fixture_export_is_opt_in_and_integrity_checked` exports
synthetic exact source/prepared/result/private input/facts for consumer schema
verification. Private source and service wrappers must never become report
content or be claimed as DB-issued evidence.

After building `study_native`, run
`STUDY_NATIVE_BINARY=/absolute/study_native STUDY_ADVANCED_QUALIFICATION_RECEIPT=/absolute/task-owned/receipt.json cargo test -p solver-worker --lib advanced_native_capacity_and_running_cancellation -- --ignored --nocapture`.
The receipt measures actual compile+solve+serialization, artifact bytes and
sampled RSS for linear, signed, cyclic, allocated and 128-view/64-instance
near-limit models, and actual private-input-phase cancellation/reaping. It is a
single-host synthetic component measurement; it does not enable a hosted profile
or establish a service ceiling. Retain exact source/binary hashes and platform.
Native batch deadline and parent whole-attempt/lease/cancel/unknown-outcome tests
remain separate. No Docker, database, Storage or production resources are used.


The native capacity suite additionally builds a synthetic cyclic/allocation
model at the 4096-exchange cap: 64 instances, 128 activity views, 61 elementary
inventory axes and 25 distinct signed-scaled methods. It verifies complete
coverage, the independently derived baseline `2440/19`, and a per-method
scalar relation for every baseline and evaluation, while preserving the original prepared/result bytes. Eight-parameter
OAT and sixteen-sample uncertainty each perform seventeen evaluations including
the baseline. This is an exchange-limit/multi-method fixture, not proof that all
possible dense-cell/metadata envelopes fit the deadline.

The `ci` Linux x64 job builds the actual native executable and runs this explicit
component suite with one BLAS/OpenMP thread. The receipt records platform, binary
hash, shapes, artifact sizes, wall time and sampled RSS; its logged output is
retained by the job. It also exercises cancellation/reaping. A passing component
run does not activate an API or qualify actor/queue/Storage/report behavior,
Windows service execution or byte-identical cross-platform numerical output.

## Independent local Model proof

Require shared Study regressions plus `study::tests::local_tests`: editable input, configurable budgets, no fabricated Study identity, background replacement/scaling, exact source-reference Flow/version/direction agreement before replacement, ambiguous/missing reference IDs, ordinary proxy/conversion ratios and additional direct burdens, signed supply/treatment/negative-quantity pairs for raw and aggregate backgrounds, same-sign diagnostics and unchanged inputs, complete empty versus incomplete inventory, unit conflicts, missing explicit connections and normal sparse method applicability. An actual local binary run must use the configured static cache and preserve input/result files. Real online background acquisition and network-disabled local execution are separate evidence; synthetic foregrounds must be disclosed; normal absent method factors do not constitute incomplete scores. Source validation does not qualify an installed multi-platform engine or hosted API.

### Local Model runtime packaging

`scripts/package_model_runtime.py` produces the same local package format on
macOS ARM64, Linux glibc x64/ARM64 and Windows x64. Use Python 3.10 or later and
build `model_calculate` on the target host. Cross-compilation is not execution
qualification. macOS Intel, Linux musl and Windows ARM64 are not supported.

- macOS: use Xcode tools and SuiteSparse. The producer follows each Mach-O image's
  declared runpaths/ancestor chain, relocates dependencies, removes developer
  rpaths and ad-hoc signs the modified binaries.
- Linux: install SuiteSparse, BLAS/LAPACK, a C toolchain, CMake, `pkg-config`,
  `binutils` and `patchelf`. Build with `cargo build --locked --bin model_calculate`.
  The producer copies the transitive non-glibc library closure into `bin/lib`,
  replaces absolute dependency names and sets `$ORIGIN` runpaths on every image.
  The operating system supplies glibc and its loader. Build on the oldest intended
  glibc baseline and test on it; a newer build does not promise older glibc support.
- Windows: use x64 Developer PowerShell (MSVC, `cl`, `dumpbin`), CMake and Rust's
  `x86_64-pc-windows-msvc` toolchain. Install the dynamic
  `suitesparse-umfpack:x64-windows` port; the qualification workflow uses reviewed
  vcpkg 2026.10.16 / UMFPACK 6.3.8. Set `SUITESPARSE_LIB_DIR` to its `lib` directory
  before `cargo build --locked --bin model_calculate`. Supply the corresponding
  `bin` directory and x64 MSVC redistributable CRT directory via repeated
  `--library-dir` arguments. The producer recursively copies imported DLLs beside
  `bin/model_calculate.exe`. It never scans PATH or copies arbitrary System32
  files; missing/ambiguous imports and wrong architectures fail.

```bash
python3 scripts/package_model_runtime.py --engine target/debug/model_calculate --static-cache /path/to/static-assets --output /new/model-package
PYTHONPATH=scripts python3 -m unittest scripts/test_package_model_runtime.py
```

On Windows, use `python`, the `.exe` engine name and the explicit DLL directories.
`--notices <reviewed-directory>` includes third-party notices; automatically
collected macOS notices are retained. Public redistribution still requires the
complete native library license/source review and release provenance.
The [public release runbook](model-runtime-release.md) defines the native matrix,
corresponding-source collection, pre-publication verification and public install proof.

`manifest.json` and `runtime.tar.gz` contain a bounded regular-file inventory;
CLI verifies its bytes internally. Readiness executes the packaged engine with
only OS paths and without developer loader variables or business credentials.
The output directory is claimed exclusively, its manifest is published last, and
failure removes only owned staging/output directories. No existing output is
replaced. The producer never uploads, installs dependencies or publishes a release.

For executable numerical qualification, extract the producer's own archive into a
new directory and run:

```bash
python3 scripts/qualify_model_runtime.py --engine /relocated/bin/model_calculate --static-cache /relocated/cache --output /new/qualification
```

The oracle uses two synthetic explicitly connected processes and the real fossil
CO2 climate factor; independent expected inventory/impact amounts are 21 and 42
for functional amounts 3 and 6. The receipt is evidence for that exact host only.
For installation proof, install the package through CLI in empty state and repeat
calculation in a clean environment without development libraries or network.

Package tests run in `make qualification-test` / `make check` and the ordinary
Linux CI job. The native host case compiles a transitive library chain, relocates
it, removes the source tree and executes it. Other OS-specific cases are skipped,
not represented as successful native qualification. Portable cases cover host
admission, missing/ambiguous imports, exact inventories, symlinks, publication
collisions and cleanup. `.github/workflows/model-runtime.yml` is a manually
triggered four-host native build/package/numerical qualification workflow; it
retains evidence and does not publish runtime releases. Its explicit public cache
source is checked by the existing Worker cache contract. A workflow definition or
successful compilation does not substitute for a completed native run.

For frozen provider-impact transport, the CLI test compares the full lineage and both native phases across v1 and v2. It also checks repeatability, changed digests, section counts, truncation, trailing data and exclusive publication. Run `cargo test -p solver-worker --test provider_impact_cli -- --include-ignored` to include eleven earlier revisions with more than 64 MiB of synthetic source data. Verify all revisions remain in the membership and an unframed input of the same size fails. For scale testing, record the number of effective Processes, exchanges and overlays separately from input and report sizes, peak memory and time. Replay the same input against the same executable and compare the complete report bytes. Keep synthetic results separate from deployed runtime and live census qualification.

The elementary-only CLI case keeps one normalized reference Process and an elementary exchange. Both phases must retain the reported zero percentage and the no-input warning, with unchanged offline scope. The readiness unit check rejects using this exception with missing or inconsistent graph evidence. Unmatched positive-denominator cases must continue to fail under the closed policy.

The public provider-impact command regression supplies invalid online parser values and a one-byte online source-closure budget while requiring successful byte-identical offline reports. A separate online invocation must still reject an invalid environment-backed setting. These subprocess checks preserve the online configuration contract and catch environment-sensitive frozen execution.

## Historical producer qualification

Run `cargo test -p solver-worker --lib historical_correction`, ordinary bundle regression tests, the canonical baseline, all-target/all-feature Clippy and formatting. Qualify the actual CLI with a private admitted single/all-unit pair and source/path/identity substitutions. Use `--offline-verification` for local engineering proof and retain its explicit production-ineligible fingerprint. A Linux x86_64 release binary, corresponding source and actual target runtime require separate qualification under the [historical contract](contracts/historical-result-production-contract.md). Do not repeat unchanged full numerical investigations.
