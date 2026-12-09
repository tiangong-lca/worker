---
title: worker Repo Contract
docType: contract
scope: repo
status: active
authoritative: true
owner: worker
language: en
whenToUse:
  - when a task may change solver runtime behavior, worker jobs, snapshot building, package-worker flows, or calculation-side validation tooling
  - when routing work from the workspace root into tiangong-lca-worker
  - when deciding whether a change belongs here, in edge-functions, in database-engine, or in lca-workspace
whenToUpdate:
  - when runtime job families, validation gates, retained contract docs, or ownership boundaries change
  - when the runtime SQL boundary or package-worker contract changes
  - when repo-local documentation governance changes
checkPaths:
  - AGENTS.md
  - README.md
  - .env.example
  - .docpact/**/*.yaml
  - docs/agents/**
  - docs/lca-api-contract.md
  - docs/scope-closure-contract.md
  - docs/matrix-readiness-report-contract.md
  - docs/review-quality-diagnostic-contract.md
  - docs/ai-worker-contract.md
  - docs/edge-function-integration.md
  - docs/frontend-integration.md
  - docs/provider-linking.md
  - docs/provider-linking.en.md
  - docs/rfc-explicit-provider-and-multi-output.md
  - docs/implicit-regional-supply-mix-modeling.md
  - docs/implicit-regional-supply-mix-modeling.en.md
  - docs/tidas-package-contract.md
  - Cargo.toml
  - Makefile
  - crates/**
  - scripts/**
  - tools/bw25-validator/**
  - supabase/migrations/**
  - .github/workflows/**
  - .githooks/**
  - scripts/docpact
  - scripts/docpact-gate.sh
  - scripts/install-git-hooks.sh
lastReviewedAt: 2026-12-09
lastReviewedCommit: 21be7e9b7ceac99a261873f07c4fbbefc36bc2dc
lastReviewedNote: "Worker #412: implemented directional (flow_id, flow_version, exchangeDirection) biosphere B / LCIA C indexing, isolated global private.lca_active_snapshots from user/subset builds, separated fatal unsupported_direction/invalid LCIA coverage gaps from normal unmatched flows, added same-process net technosphere exchange merging and controlled avoided-burden negative exchange balancing, and bumped calculation_contract fingerprint to 86d492d6536391163c9105fb2ac9cf753f08b544f01f3ef8920b80b92c694cf5; repo ownership, branch policy, and external API boundaries remain unchanged."
related:
  - .docpact/config.yaml
  - docs/agents/repo-validation.md
  - docs/agents/repo-architecture.md
  - docs/agents/contracts/scope-closure-memory-and-result-contract.md
  - docs/agents/contracts/portal-lcia-projection-contract.md
  - docs/lca-api-contract.md
  - docs/scope-closure-contract.md
  - docs/matrix-readiness-report-contract.md
  - docs/review-quality-diagnostic-contract.md
  - docs/ai-worker-contract.md
  - docs/edge-function-integration.md
  - docs/frontend-integration.md
  - docs/tidas-package-contract.md
---

## Repo Contract

`tiangong-lca-worker` owns the TianGong LCA worker runtime: sparse-matrix build and solve logic, worker job execution, snapshot building, provider matching, package import and export worker flows, runtime SQL expectations referenced by the solver, and calculation-side diagnostics tooling.

Start here when the task may change what the compute stack does.

## Documentation Roles

| Document | Owns | Does not own |
| --- | --- | --- |
| `AGENTS.md` | repo contract, branch and delivery rules, hard boundaries, minimal execution facts | deep runtime path maps, full proof matrix, or long setup prose |
| `.docpact/config.yaml` | machine-readable repo facts, routing intents, governed-doc rules, ownership, coverage, and freshness | explanatory prose or long-form walkthroughs |
| `docs/agents/repo-validation.md` | minimum proof by change type, manual validation helpers, PR validation note shape | repo contract, branch policy truth, or long setup notes |
| `docs/agents/repo-architecture.md` | compact repo mental model, stable path map, hotspot families, and common misreads | checklist-style proof guidance or current work queue |
| `docs/agents/contracts/scope-closure-memory-and-result-contract.md` | canonical v3 issue/result, compact root-impact/witness, memory/cancellation, migration, and staged-publication invariants | general repo routing or durable database schema |
| `docs/agents/contracts/portal-lcia-projection-contract.md` | V3-only typed LCIA projection records, cross-language hashes, bounded staging, lease fencing, and package binding | public Portal reads, durable database schema, or Release approval behavior |
| `README.md` | repo landing context, operator setup, and runtime overview | machine-readable routing or lint semantics |
| `docs/lca-api-contract.md` | shared jobs/results/payload/status contract for consumers | branch policy, proof matrix, or edge/frontend implementation details |
| `docs/agents/contracts/study-runtime-contract.md` | owned Study source/preparation/Run handlers, private RPC/artifact/child protocols and qualification boundaries | actor/API permissions, automatic deployment or scientific certification |
| `docs/agents/contracts/study-method-assessment-contract.md` | independent pinned source-module assessment, bounded machine predicates, evidence/catalog and separately gated method runtime; actual hosted/consumer qualification remains separately required | actor authorization, report disclosure, conformity, scientific or business approval |
| `docs/agents/contracts/study-analysis-contract.md` | frozen-result contribution/comparison facts, config/numeric codec, bounded analysis job and evidence limits | scientific ranking, report persistence, disclosure authorization or export signing |
| `docs/agents/contracts/study-compiler-contract.md` | bounded explicit Study source compiler, frozen model/input/result formats and local native executor; hosted job/source admission remains W06 | API authorization, source-export issuer or business/scientific qualification |
| `docs/agents/contracts/study-p0-calculation-profile.md` | offline Study P0 profile, opaque numerical identity reference, common benchmark and pilot qualification boundaries | production Study compiler/API, dataset authorization or scientific certification |
| `docs/scope-closure-contract.md` | certificate-grade closure traversal, frozen-release validation, artifacts, scan reuse, and build evidence binding | durable database schema or Edge/Next presentation behavior |
| `docs/matrix-readiness-report-contract.md` | worker-owned matrix-readiness CLI and report artifact schema, blocker/finding codes, next_action semantics, and policy surface | HTTP endpoint contract or edge request/auth behavior |
| `docs/review-quality-diagnostic-contract.md` | worker-owned Review Admin manual diagnostic job, joint pending-review matrix, informational outcome/finding schema, and compatibility boundary | Edge HTTP API, persistence schema, or Next Review Admin UX |
| `docs/ai-worker-contract.md` | generic AI queue runtime, versioned handler contracts, TIDAS ruleset/model bindings, and partial-failure semantics | Edge auth/API, durable Database schema, or Next acceptance UX |
| `docs/edge-function-integration.md` | edge-facing enqueue, polling, and service-role integration contract | solver internals or frontend UX rules |
| `docs/frontend-integration.md` | frontend-facing solve/result interaction contract | edge auth implementation or solver internals |
| `docs/provider-impact-diagnostic-contract.md` | frozen candidate overlays, provider changes and matrix-only reports | online census and write authorization |
| `docs/provider-linking.md` / `docs/provider-linking.en.md` | current provider-link runtime decision order, default provider rule, candidate eligibility, and diagnostics contract | modeling rationale for regional supply mix |
| `docs/rfc-explicit-provider-and-multi-output.md` | cross-repo RFC for exchange-level explicit `defaultProvider` rollout and multi-output co-product matrix-axis vs materialization trade-offs | active default runtime contract |
| `docs/implicit-regional-supply-mix-modeling.md` / `docs/implicit-regional-supply-mix-modeling.en.md` | Chinese and English modeling basis for implicit regional supply mix, exchange-location supply-region anchors, and annual-volume provider share semantics | implementation checklist or consumer API contract |
| `docs/tidas-package-contract.md` | package-worker async import/export contract | generic solver runtime or branch policy truth |

## Load Order

Read in this order:

1. `AGENTS.md`
2. `.docpact/config.yaml`
3. `docs/agents/repo-validation.md` or `docs/agents/repo-architecture.md`
4. load only the narrow contract doc that matches the task:
   - `docs/lca-api-contract.md`
   - `docs/scope-closure-contract.md`
   - `docs/agents/contracts/scope-closure-memory-and-result-contract.md`
   - `docs/agents/contracts/portal-lcia-projection-contract.md`
   - `docs/matrix-readiness-report-contract.md`
   - `docs/review-quality-diagnostic-contract.md`
   - `docs/ai-worker-contract.md`
   - `docs/edge-function-integration.md`
   - `docs/frontend-integration.md`
   - `docs/provider-linking.md` / `docs/provider-linking.en.md`
   - `docs/implicit-regional-supply-mix-modeling.md`
   - `docs/implicit-regional-supply-mix-modeling.en.md`
   - `docs/tidas-package-contract.md`
5. `README.md` only when you need longer setup or operator-facing context

Do not start from the root workspace or the edge repo if the change is really about compute truth.

## Operational Pointers

- path-level ownership, routing intents, governed-doc inventory, and lint rules live in `.docpact/config.yaml`
- minimum proof and manual helper expectations live in `docs/agents/repo-validation.md`
- stable path groups and hotspot families live in `docs/agents/repo-architecture.md`
- runtime-facing consumer contracts and report artifact contracts live in the narrow docs under `docs/*.md`
- repo-local documentation maintenance is enforced locally by the pre-push docpact gate; `.github/workflows/ai-doc-lint.yml` is manual-dispatch fallback
- the main routing intents are `solver-runtime`, `scope-closure`, `matrix-readiness`, `snapshot-and-provider`, `review-quality-diagnostic`, `ai-worker`, `package-worker`, `runtime-sql-boundary`, `debug-and-parity`, `edge-api-boundary`, `frontend-integration`, `proof`, `repo-docs`, and `root-integration`

## Minimal Execution Facts

Keep these entry-level facts in `AGENTS.md`. Use `README.md` and `docs/agents/repo-validation.md` for the full setup and proof details.

- primary toolchain: `cargo` plus `make`
- routine branch base: `main`
- routine PR base: `main`
- canonical repo-wide check: `make check`
- dependency monitoring and scoped synthetic Python checks: `docs/agents/dependency-maintenance.md`; existing native, data, model and production qualification remains separate
- hard post-edit gates:
  - `cargo clippy -p solver-worker --all-targets --all-features -- -D warnings`
  - `cargo fmt --all -- --check`
- high-value manual helpers:
  - `./scripts/build_snapshot_from_ilcd.sh`
  - `./scripts/run_full_compute_debug.sh`
  - `./scripts/run_bw25_validation.sh`
  - `WORKER_E2E_DATABASE_ROOT=/absolute/isolated-project WORKER_E2E_ALLOW_RESET=isolated TIDAS_BIN=/absolute/tidas ./scripts/run_scope_closure_package_v2_e2e.sh` (resets only the explicitly selected non-shared local project; requires the real Rust `tidas` binary)
  - `./scripts/validate_additive_migration.sh`

## Ownership Boundaries

The authoritative path-level ownership map lives in `.docpact/config.yaml`.

At a human-readable level, this repo owns:

- `Cargo.toml`, `Makefile`, and `crates/**` for solver topology, sparse-runtime behavior, generic AI jobs, queue workers, snapshot builder flows, and package workers
- `scripts/**` and `tools/bw25-validator/**` for manual validation, parity, debug, snapshot, and diagnostics helpers
- `supabase/migrations/**` for runtime SQL expectations still referenced by the worker runtime
- `README.md`, `docs/agents/**`, `docs/lca-api-contract.md`, `docs/scope-closure-contract.md`, `docs/matrix-readiness-report-contract.md`, `docs/review-quality-diagnostic-contract.md`, `docs/ai-worker-contract.md`, `docs/edge-function-integration.md`, `docs/frontend-integration.md`, `docs/provider-linking.md`, `docs/implicit-regional-supply-mix-modeling.md`, `docs/implicit-regional-supply-mix-modeling.en.md`, `docs/tidas-package-contract.md`, and repo-local governed docs

This repo does not own:

- edge request normalization, auth, enqueue API, or polling API behavior
- durable schema governance, migrations as workspace-wide source of truth, or Supabase branch config truth
- workspace integration state after merge

Route those tasks to:

- `edge-functions` for request, response, auth, enqueue, and polling API behavior
- `database-engine` for durable schema, migration, RPC, policy, and Supabase branch-governance truth
- `lca-workspace` for root integration after merge

## Branch And Delivery Facts

- GitHub default branch: `main`
- true daily trunk: `main`
- routine branch base: `main`
- routine PR base: `main`
- branch model: `M1`

`tiangong-lca-worker` does not use a separate promote line. Normal implementation merges to `main`, and later workspace delivery still requires a root submodule bump when the updated worker runtime should ship.

## Operational Invariants

- ordinary LCIA calculation uses the versioned nonregional source-default profile described in `docs/lca-api-contract.md`; missing exchange geography and incomplete method coverage do not add calculation or publication gates

- public numerical eligibility is exactly `state_code = 100`; the reserved publication segment `100..=199` is a reserved metadata range and never a computation capability or generic display grant, so unknown or newly reserved public states fail closed. Owner draft `0` is admitted only by the versioned `public_plus_owner_draft` scope for the row's own actor, and the dedicated Review Admin diagnostic (`20` plus public `100`) is the single intentional numeric exception
- a published Result Process (`120`) is never a numerical root, provider or matrix axis, is not exposed through generic product reads, references or exports, and never leaves the platform inside a product export package; its only readback is the authorization-bound Database publication receipt. Every newly built numerical snapshot records `numerical_policy_version = public-numerical-state-100-excluding-result-120:v1` in its artifact config and in the server-authored READY `process_filter`; new compute execution and reuse require that exact marker, while historical artifacts stay byte-identical and readable
- optional Calculation Bundle exports use an independent `lca.calculation_export` job, default to Parquet, and never block calculation readiness; CSV parts are row/byte bounded and audit reuses canonical files
- `result_artifact_builder` retains legacy v1 Calculation Bundle HDF5 projections; Release owns final processed Result HDF5 v2 generation and paired ZIP orchestration through Toolkit. `result_query_service` reads both explicit formats independently with signed exact-scope requests and a bounded disposable cache. Database/Edge own publication and staging-readiness authorization. See `docs/lca-api-contract.md` section 5.4.
- solve result persistence is S3-only; `lca_results` stores artifact metadata and diagnostics, not inline payloads
- snapshots never persist fresh `CompiledGraph` IR: ordinary numerical artifacts bind separate v2 release metadata and content-addressed v1 source closure, while Review baseline/overlay persist consumer-owned projections; Calculation Bundle sidecars load only during bundle materialization, legacy numerical payloads remain readable even when their compiler metadata schema has drifted, and compatible legacy graph/v1 evidence remains read-compatible
- queue enqueue and protected writes must stay on service-side paths; do not move them to frontend clients or authenticated direct table writes
- `ai-worker` is the reusable `worker_queue=ai` runtime; capabilities enter as versioned handlers, and `ai.tidas_suggestion` must bind exact TIDAS ruleset and model configuration versions without writing Process/Flow rows
- runtime write paths assume `service_role` ownership boundaries and existing RLS restrictions on `lca_*` tables
- worker and snapshot flows expect DB connectivity plus the required S3 env set before runtime validation is meaningful
- certificate-grade closure reads only the immutable current-public-release dataset manifest, requires the frozen technosphere boundary policy to be exactly `cutoff`, fails incomplete on live/source drift, and never substitutes a live-only or different-version dataset; unresolved provider balances remain warning/evidence rather than certificate blockers
- package builds carrying closure evidence require the complete certificate/snapshot/bundle/report binding; the numerical build path consumes that binding without rerunning administrative closure
- only `lcia_result.package_build.request.v3` may carry `portalProjectionContractVersion=portal.lcia-projection.v1`; it derives typed Process/Method/value relations from frozen Calculation Bundle evidence, stages them through lease-fenced Database RPCs, verifies Database hashes/counts, and binds the exact projection ID/content hash into the private package artifact manifest before ready-marking. Its entire authoritative readback-to-ready future runs under a separate periodic lease-renewal task that preserves phase/progress/diagnostics and fails closed on renewal loss. The solver binary builds a Tokio runtime with at least two executor threads, and an active renewal must finish, fail, or reach its one-period timeout before completed work can return; V1/V2 never enter either branch
- package import and scope closure invoke only `TIDAS_BIN` (default `tidas`), require the exact `TIDAS_EXPECTED_VERSION` (active governed default `0.3.4`), verify `version` plus `validate --describe`, and accept validation evidence only from hash/count-verified file spools; scope closure hashes original issue-event NDJSON bytes before parsing and keeps document/reference evidence file-backed behind a compact graph; Python validators and command-candidate fallback are not runtime paths
- the external validator does not own Worker lifecycle: leases, heartbeat, cooperative cancellation checks, timeout/error mapping, deterministic certificate evidence, and terminal projection remain Worker responsibilities
- scope-closure report publication records the actual configured storage bucket, object path, SHA-256, byte size, content type, artifact role, and a trusted database-time seven-day expiry; the complete machine result is the deterministic bounded compressed partition set plus manifest, with ordinary records unchanged in NDJSON partitions and individually oversized administrative records represented by a bounded index plus fixed canonical-byte chunks whose streamed reconstruction preserves the original relation hash; this delivery directly downloads only XLSX and the manifest, and direct member retrieval remains a separately tracked cross-repository contract
- generic artifact GC is a lease-fenced `worker.artifact_gc` maintenance job: Database Engine #309 claims bounded rows under a shared token, `object_delete` candidates require one exact object deletion before bounded completion, and fresh-process `detail_cleanup` recovery candidates carry a new fenced token, `objectDeleteRequired=false`, and no locator; a missing object is idempotent success and object-delete failures release the claim without premature tombstoning

## Documentation Update Rules

- if a machine-readable repo fact, routing intent, or governed-doc rule changes, update `.docpact/config.yaml`
- if a human-readable repo contract, branch rule, or hard boundary changes, update `AGENTS.md`
- if proof expectations or manual validation helper guidance change, update `docs/agents/repo-validation.md`
- if repo shape, hotspot families, or path ownership explanation changes, update `docs/agents/repo-architecture.md`
- if shared jobs/results/payload/status semantics change, update `docs/lca-api-contract.md`
- if Portal LCIA projection records, hashes, staging, or package binding change, update `docs/agents/contracts/portal-lcia-projection-contract.md`
- if closure traversal, immutable release evidence, artifacts, reuse, or build-certificate binding changes, update `docs/scope-closure-contract.md`
- if matrix-readiness report schema, blocker/finding codes, policy defaults, or next_action semantics change, update `docs/matrix-readiness-report-contract.md`
- if Review Admin quality-diagnostic job, joint pending-review scope, informational outcomes/findings, or compatibility boundary changes, update `docs/review-quality-diagnostic-contract.md`
- if edge-facing enqueue, polling, or service-role integration guidance changes, update `docs/edge-function-integration.md`
- if frontend-facing solve/result interaction guidance changes, update `docs/frontend-integration.md`
- if provider-link runtime decision order, default provider rule, candidate eligibility, or provider diagnostics change, update `docs/provider-linking.md` and its English translation `docs/provider-linking.en.md`
- if implicit regional supply mix theory, exchange-location supply-region semantics, or annual-volume provider share semantics change, update both `docs/implicit-regional-supply-mix-modeling.md` and `docs/implicit-regional-supply-mix-modeling.en.md`
- if package-worker import/export contract changes, update `docs/tidas-package-contract.md`
- if landing context or operator setup changes, update `README.md`
- do not copy the same rule into multiple docs just to make it easier to find

## Hard Boundaries

- do not move solver or worker behavior into `edge-functions`
- do not treat local `supabase/migrations/**` as the workspace's durable schema governance source of truth
- do not weaken the Clippy or format gates
- do not treat a merged repo PR here as workspace-delivery complete if the root repo still needs a submodule bump

## Workspace Integration

A merged PR in `tiangong-lca-worker` is repo-complete, not delivery-complete.

If the change must ship through the workspace:

1. merge the child PR into `tiangong-lca-worker`
2. update the `lca-workspace` submodule pointer deliberately
3. complete any later workspace-level validation that depends on the updated solver snapshot

## Local Docpact Push Gate

Install the versioned local hook once per checkout:

```bash
./scripts/install-git-hooks.sh
```

The `pre-push` hook runs `scripts/docpact-gate.sh`, which delegates CLI lookup to `scripts/docpact` and performs strict config validation plus enforced lint before the push leaves the machine. It then runs `make check` as the local test gate. The wrapper checks `DOCPACT_BIN`, Cargo install locations, Homebrew install locations, and then `PATH`, so local agent shells should not fail only because bare `docpact` is unavailable. The default comparison base is `origin/main`. Override it for unusual stacks with `DOCPACT_BASE_REF=<ref>` or `scripts/docpact-gate.sh --base <ref>`. The gate writes its detailed report to a temporary file so normal pushes do not create `.docpact/runs/` artifacts. The GitHub `ci` workflow runs for pull requests targeting `main` and also supports manual dispatch; ordinary pushes without a matching PR do not trigger it.
