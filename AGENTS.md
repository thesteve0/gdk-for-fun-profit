# Agent guidance

## Purpose and approved scope

**gdk-for-fun-profit** is a demo-driven Rust talk about purpose-built harnesses helping smaller models, not a claim of universal model superiority. The SDK is oi-kit (formerly GDK); this is not a repository rename. Keep wording generic: no venue, date, or event names. The domain is an educational day-trading learning partner with a deterministic calculator, never trade execution or personalized financial recommendations.

Read `README.md` and `git status` first. Preserve unrelated staged/unstaged work; ask before big moves or uncertain scope/architecture changes. Work in small, projector-readable steps. The foundation remains **foundation only** on `base` from adapted baseline `84264ee` on `main`, not a full application migration. The current approved maintenance renames the shared display-control module and creates an additive local commit on `base`; no D1 runtime code belongs on this branch. No tags, pushes, other demo branches, new GitHub repositories, or further legacy copies in this pass.

## Foundation boundary and dependency authority

- Root package/bin: `day-trader-tutor`; library: `day_trader_tutor`; Rust **1.95.0**.
- `src/` contains `lib.rs`, thin `main.rs`, `calculator.rs`, `provider_setup.rs`, `display_control.rs`, and each module's child tests. Do not leave later-layer modules active or scaffold future features.
- Base main takes no arguments, makes no model requests, starts no agent, reads/writes no learner files, and requires no infrastructure. No chooser, slash commands, retrieval, compaction, or tracing.
- Callable provider support loads dotenv/config, chooses the first model, and constructs a provider. The binary does not call it. Do not advertise a provider-file CLI override in base.
- Reuse the current validated calculator's explicit checked exact-decimal rules, allowlisted adapter/schema, and argument validation. `display_control` owns palette and stdout/stderr terminal/plain gating; defer tutor `TerminalProse`.
- Approved root dependencies: `anyhow`, `dotenvy`, `oi-kit-provider-types`, `oi-kit-providers` with `rustls-tls`, `rmcp` compatible with the SDK's 3.9.0 semver requirement (validated resolution 3.11.0), `rust_decimal`, `serde`, `serde_json`. Pin the two oi-kit crates exactly to `0.1.0-alpha.15`. No direct `oi-kit-agent` until D2.
- Refresh other root dependency versions and `Cargo.lock` as approved; settle non-SDK exact pins only after validation/review. Old lock versions are not a preservation requirement. Consult official docs **and exact pinned SDK source** for API claims; newer docs do not authorize further migration.
- `embedding-code/` stays separate, not a workspace member. Its manifest, lockfile, and workflow are outside this foundation change.

## Retained assets and history

- Preserve `lessons/10-*` through `lessons/14-*` runtime content. Preserve Lesson 14 rubric/scenarios, dataset, and seeder source. Remove **only** the seeder's manifest registration in base; restore registration in D7. These assets are not disposable documentation.
- Keep provider JSON, model/infra choices, and `presentation/start-infra.sh` unchanged. Inherited full-runtime instructions apply only as future-layer/reference material, not base requirements or validation.
- `old/` is temporary local reference only: never commit, force-add, depend on, or delete it without authorization. Keep `/old/` in `.git/info/exclude`, not `.gitignore`. Do not create another legacy copy.
- Use `upstream-4a28259` for pristine historical source and `84264ee` for the adapted full baseline/fixes. Do not modify the pristine tag.
- The original repository receives backports from here only. Keep `upstream` push-disabled; never push upstream during normal work.

## Branch model and source guides

```text
upstream-4a28259
  └── main (adapted baseline: 84264ee)
       └── base
            ├── d1-loop
            └── d2-state-machine
                 └── d3-tutor
                      └── d4-memory
                           └── d5-rag
                                └── d6-compaction
                                     └── d7-tracing
```

D1–D7 are planned. Create future branches only when their parents are ready and the work is authorized. **D1 and D2 are siblings** with comparable scenario/tool behavior; D1 → D2 is a comparison, not an addition. From D2 onward, each adjacent diff contains only that layer's feature and directly related assets/tests/docs.

| Layer | Historical guide under `lessons/` at `upstream-4a28259` | Contract owner |
|---|---|---|
| Base | Adapted baseline `84264ee` | Exact money, calculator allowlist/schema/validation, provider support, plain terminal boundaries. |
| D1 | `06-deterministic-tool-response/src` | Explicit loop; all response blocks, request/result correlation, execution bounds. |
| D2 | `09-machine-conversation-tools/src` | Same scenario via state machine; cancellation, effects, cleanup/Drop order. |
| D3 | `10-day-trading-learning-partner/src` | Tutor, chooser, interactive conversation, `/finish`, `/quit`, tutor prose. |
| D4 | `11-learner-memory/src` | Genuine provenance; reading consent versus explicit writes; independent default-no model-note approval. |
| D5 | `12-specialized-retrieval/src` | Automatic retrieval, `rag/` library layout, privacy, citation identity—not semantic proof. |
| D6 | `13-context-compaction/src` | Compaction, authoritative versus lossy state; establish `learning/` before D7 when needed. |
| D7 | `14-agent-evaluation/src` | Tracing/evaluation isolation; restore seeder registration. |

Historical code is a guide, **not an exact copy**. D1 especially combines Lesson 06's teaching structure with validated fixes from the adapted baseline. When authorized, read/restore the matching source from the pristine tag, adapt the complete needed source tree and child tests into `src/`, and avoid leaving later-layer `lib.rs`/files active. Do not commit whole historical source trees merely as a seeding side effect.

Establish `rag/` in D5, not D6. Establish `learning/` before D7 so tracing does not contain a learning refactor. Earlier-layer fixes belong there via fixup + rebase, not in a later feature diff. Inspect work first; do not rewrite published history without agreement. Local `rebase.updateRefs` and `rerere.enabled` are already set. Freeze reviewed demo states as tags only in a later authorized phase.

## Behavior returns at its owner, not base

- Preserve exact-decimal arithmetic, allowlists/argument validation, correlation, execution bounds, cancellation, and cleanup when their layers are activated. Do not confuse a preserved future contract with a currently implemented base feature.
- D3: `/finish` returns to the chooser; a new selection starts a fresh session. `/quit` and EOF exit.
- D4: `/learned <concept>` is an explicit local completion declaration, **not mastery**. Preserve validation, duplicate/capacity/storage checks and context-maintenance behavior, which may no-op.
- Consent to read saved memory is separate from `/learned`'s explicit authority to append. Declined reading consent must not be bypassed by reloading that record into context after an append. Model-proposed notes require independent, default-no approval. Preserve genuine-learner provenance.
- Do not introduce `/activity`, `/help`, or other commands from stale historical prose. Existing commands/behavior return with their owners, not as foundation scaffolding.
- Explain concepts before APIs. Preserve independent stdout/stderr and plain-output gating; keep ANSI out of state, provider inputs, diagnostics, and traces.

## Validation and operational safety

Run all five root checks; report actual results and counts, not inherited full-application totals:

```sh
cargo fmt --check
cargo check --locked --all-targets
cargo clippy --locked --all-targets
cargo test --locked --all-targets
cargo build --locked
```

Foundation checkpoint: all five checks passed on Rust 1.95.0; 24 tests passed, zero failed/ignored, no Clippy warnings. The documented launch and 24 manual PTY/pipe cases passed, including independent stdout/stderr and empty `NO_COLOR`/`TERM=dumb`. Offline provider construction and isolated public-loader/dotenv tests are not live integration. The base has no agent, live-service tests, or seeder target. No model requests, services, corpus/catalog operations, or full-application migration were exercised. Do not present historical full-app counts as base evidence.

Preparation-package `cargo check --locked --manifest-path embedding-code/Cargo.toml --all-targets` passed under Rust 1.95.0 with no manifest/lock changes; preparation tests and corpus operations were not run. Do not default to `--all-features`. Give every temporary package a separate `CARGO_TARGET_DIR`, verify its compile-time manifest root, and never contaminate the root executable.

Do not start/restart services, load/mutate a corpus, or seed an MLflow catalog without authorization. Base needs none of them. Leave real-service tests ignored in normal runs when present; report ignored tests and unavailable prerequisites. Do not replace missing live evidence with mocks or confuse compiling a seeder with creating a catalog.

For later-layer rehearsals, use fresh `EVALUATION_STORAGE` names to isolate notes and overwritten diagnostics. Never overwrite real learner state for tests. Keep structural success separate from model/teaching quality: no universal model-superiority, semantic-citation-validation, or mastery claims; summaries are lossy.

## Privacy and preservation

Do not commit private books/excerpts, corpus artifacts, learner records, diagnostics, traces, `.env`, or credentials. Verify corpus access/redistribution rights; ignore rules are not access controls. The inherited plaintext local reader default is not production security; never echo it into logs or telemetry. Harrier's unchanged startup binds to `0.0.0.0`, not loopback-only; do not expose it to untrusted networks. Preserve the Apache license and README provenance.
