# Agent guidance

## Purpose and approved scope

**gdk-for-fun-profit** is a demo-driven Rust talk about purpose-built harnesses helping smaller models, not a claim of universal model superiority. The SDK is oi-kit (formerly GDK); this is not a repository rename. Keep wording generic: no venue, date, or event names. The domain is an educational day-trading learning partner with a deterministic calculator, never trade execution or personalized financial recommendations.

Read `README.md` and `git status` first. Preserve unrelated staged/unstaged work; ask before big moves or uncertain scope/architecture changes. Work in small, projector-readable steps. The approved pass constructs **Demo 1 on `d1-loop`**, building on `base` from adapted baseline `84264ee` on `main`, not a full application migration. The user has authorized D1 plus local checkpoint/refactor commits, an additive shared display-control rename on `base`, and rebasing unpublished D1 commits onto the updated foundation. No tags, pushes, additional branches, new GitHub repositories, or further legacy copies in this pass.

## D1 boundary and dependency authority

- Root package/bin: `day-trader-tutor`; library: `day_trader_tutor`; Rust **1.95.0**.
- D1 is a conventional **application-owned bounded loop** using oi-kit provider streams, messages, and tool types, not `oi-kit-agent`. D2's sibling state-machine implementation is not present.
- `src/` layout: `lib.rs`, thin `main.rs`, visible orchestration in `agent_loop.rs`, bounded SDK `Conversation` assembly in `response_stream.rs`, demo-specific display in `demo.rs`, and retained `calculator.rs`, `provider_setup.rs`, `display_control.rs`, with child tests. Do not leave later-layer modules active or scaffold future features.
- Thin main calls existing provider support: load dotenv/default config, choose the first configured model, construct a provider, run D1, and handle Ctrl-C/exit status. Do not advertise a provider-file CLI override. No chooser, slash commands, learner-file access, retrieval, compaction, tracing, or evaluation.
- Historical base behavior remains a comparison, not D1 behavior: base main takes no arguments, makes no model requests, starts no agent, reads/writes no learner files, and needs no infrastructure; its callable provider support is not called by base main.
- Reuse the validated calculator's explicit checked exact-decimal rules, allowlisted adapter/schema, and argument validation. `display_control` owns palette and independent stdout/stderr terminal/plain gating; defer tutor `TerminalProse`. No ANSI in history or provider inputs.
- Keep root dependencies `anyhow`, `dotenvy`, `oi-kit-provider-types`, `oi-kit-providers` with `rustls-tls`, `rmcp` compatible with the SDK's 3.9.0 semver requirement (base validated resolution 3.11.0), `rust_decimal`, `serde`, `serde_json`. Keep the two oi-kit crates exactly pinned to `0.1.0-alpha.15`. D1 permits direct Tokio/futures and test-only `async-trait`; no direct `oi-kit-agent` until D2.
- No broad dependency refresh or pin changes in D1. The foundation refresh is historical, not authorization to repeat it. Consult official docs **and exact pinned SDK source** for API claims; newer docs do not authorize further migration. See README's focused SDK boundary/reference section.
- `embedding-code/` stays separate, not a workspace member. Its manifest, lockfile, and workflow are outside this D1 change.

## D1 scenario, stream, and execution contract

- Fixed educational scenario: `SHARE_COUNT` in `src/agent_loop.rs` is `200`, entry `51.20`, stop `50.70`; the calculator yields `100.00`. Demo tweak: change shares to `100`, expect `50.00`, then restore `200`. This is arithmetic, not personalized advice or a guarantee of realized loss.
- Keep inference → fully receive/check response → inspect every content block → validate/dispatch tools → append correlated results → repeat visible in `agent_loop.rs`. The stream helper uses SDK `Conversation` assembly, not flattened text or hand-rolled thinking/signature concatenation. Tool schemas do not execute tools.
- Limits: 4 inference calls, 8 aggregate tool requests, 120 seconds, 64 KiB received text/thinking, 256 KiB serialized received SDK data, and `max_tokens = 2048` per request. A run-wide 2048-item stream bound is also enforced. Never make an extra inference call after reaching a cap.
- Unknown tools and invalid arguments produce correlated error results. Invalid request IDs (including empty or duplicate IDs) are fatal before any dispatch. Never execute tool calls from incomplete, failed, cancelled, or over-limit streams, even if an SDK item already contains assembled arguments.
- Ctrl-C/timeout drops the owned stream/future. Do not promise that remote inference stopped. SDK internals may buffer raw bytes/arguments before application limits see them; these are not raw HTTP ingress limits.
- Keep the latest usage snapshot per inference call, not a sum of streaming snapshots. Unknown token counts remain unknown, not zero.
- Display a logical history preview, not an HTTP request payload. No reasoning content or provider debug dumps. Keep presentation separate from state/orchestration, and preserve independent stdout/stderr plain/color gating.

## Retained assets and history

- Preserve `lessons/10-*` through `lessons/14-*` runtime content. Preserve Lesson 14 rubric/scenarios, dataset, and seeder source. Base removed **only** the seeder's manifest registration; keep it absent in D1 and restore registration in D7. These assets are not disposable documentation.
- Keep provider JSON, model/infra choices, and `presentation/start-infra.sh` unchanged. Inherited full-runtime instructions apply only as future-layer/reference material, not base or D1 requirements or validation; only the configured local tutor is used by D1.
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

`d1-loop` is the current authorized layer; D2–D7 are planned and not implemented. Create future branches only when their parents are ready and the work is authorized. **D1 and D2 are siblings** with comparable scenario/tool behavior; D1 → D2 is a comparison, not an addition. From D2 onward, each adjacent diff contains only that layer's feature and directly related assets/tests/docs.

| Layer | Historical guide under `lessons/` at `upstream-4a28259` | Contract owner |
|---|---|---|
| Base | Adapted baseline `84264ee` | Exact money, calculator allowlist/schema/validation, provider support, plain terminal boundaries. |
| D1 | `06-deterministic-tool-response/src` | Application-owned loop; all response blocks, request/result correlation, execution bounds, owned-stream cancellation. |
| D2 | `09-machine-conversation-tools/src` | Same scenario via state machine; cancellation, effects, cleanup/Drop order. |
| D3 | `10-day-trading-learning-partner/src` | Tutor, chooser, interactive conversation, `/finish`, `/quit`, tutor prose. |
| D4 | `11-learner-memory/src` | Genuine provenance; reading consent versus explicit writes; independent default-no model-note approval. |
| D5 | `12-specialized-retrieval/src` | Automatic retrieval, `rag/` library layout, privacy, citation identity—not semantic proof. |
| D6 | `13-context-compaction/src` | Compaction, authoritative versus lossy state; establish `learning/` before D7 when needed. |
| D7 | `14-agent-evaluation/src` | Tracing/evaluation isolation; restore seeder registration. |

Historical code is a guide, **not an exact copy**. D1 especially combines Lesson 06's teaching structure with validated fixes from the adapted baseline. When authorized, read/restore the matching source from the pristine tag, adapt the complete needed source tree and child tests into `src/`, and avoid leaving later-layer `lib.rs`/files active. Do not commit whole historical source trees merely as a seeding side effect.

Establish `rag/` in D5, not D6. Establish `learning/` before D7 so tracing does not contain a learning refactor. Earlier-layer fixes belong there via fixup + rebase, not in a later feature diff. Inspect work first; do not rewrite published history without agreement. Local `rebase.updateRefs` and `rerere.enabled` are already set. Freeze reviewed demo states as tags only in a later authorized phase.

## Future behavior returns at its owner, not base or D1

- Preserve exact-decimal arithmetic, allowlists/argument validation, correlation, execution bounds, cancellation, and cleanup when their layers are activated. Do not confuse a preserved future contract with a currently implemented base or D1 feature.
- D3: `/finish` returns to the chooser; a new selection starts a fresh session. `/quit` and EOF exit.
- D4: `/learned <concept>` is an explicit local completion declaration, **not mastery**. Preserve validation, duplicate/capacity/storage checks and context-maintenance behavior, which may no-op.
- Consent to read saved memory is separate from `/learned`'s explicit authority to append. Declined reading consent must not be bypassed by reloading that record into context after an append. Model-proposed notes require independent, default-no approval. Preserve genuine-learner provenance.
- Do not introduce `/activity`, `/help`, or other commands from stale historical prose. Existing commands/behavior return with their owners, not as base or D1 scaffolding.
- Explain concepts before APIs. Preserve independent stdout/stderr and plain-output gating; keep ANSI out of state, provider inputs, diagnostics, and traces.

## Validation and operational safety

Everyday commands are `cargo run` and `cargo test`; D1 run makes model requests to the already configured local tutor. Run all five root reproducibility checks; report actual results and counts, not inherited full-application totals:

```sh
cargo fmt --check
cargo check --locked --all-targets
cargo clippy --locked --all-targets
cargo test --locked --all-targets
cargo build --locked
```

### Historical base evidence (not D1 results)

Foundation checkpoint: all five checks passed on Rust 1.95.0; 24 tests passed, zero failed/ignored, no Clippy warnings. The documented launch and 24 manual PTY/pipe cases passed, including independent stdout/stderr and empty `NO_COLOR`/`TERM=dumb`. Offline provider construction and isolated public-loader/dotenv tests are not live integration. The base has no agent, live-service tests, or seeder target. No model requests, services, corpus/catalog operations, or full-application migration were exercised. Do not present historical full-app counts as base evidence.

### D1 evidence

All five root checks passed on Rust 1.95.0; **85 tests passed, zero failed/ignored**, no Clippy warnings. This includes the retained 24 foundation tests plus deterministic D1 loop, stream, usage, bounds, cancellation/Drop, provider-override and display tests. Pending request/stream deadline cleanup was verified with short offline deadlines; a full 120-second live timeout was not forced.

Configured-local-tutor rehearsals: the 200-share default and 100-share source tweak each completed with 2 inference calls, 1 correct request/result pair, and `$100.00`/`$50.00` respectively. Shares were restored to 200 and the root executable rebuilt. Both explanations included uncertainty/cost caveats; the 100-share answer added personal trading-plan/risk-tolerance wording, a quality limitation. A further 200-share terminal run produced `$100.00` but hit the 256 KiB SDK-data limit during its second response; it exited 1 without claiming completion. Real SIGINT during first inference exited 130 with no tool execution and unknown unreceived usage. No remote-termination claim is made.

Twelve offline display-helper and twelve actual-binary early-failure PTY/pipe combinations passed, covering independent stdout/stderr, ordinary color, empty `NO_COLOR` and `TERM=dumb`. Redirected live transcripts were plain; the terminal live run colored stdout while redirected stderr stayed plain. See README for outcomes and the manual procedure. Keep structural evidence separate from live/model-quality evidence; do not generalize these few rehearsals.

Preparation-package `cargo check --locked --manifest-path embedding-code/Cargo.toml --all-targets` passed under Rust 1.95.0 with no manifest/lock changes; preparation tests and corpus operations were not run. Do not default to `--all-features`. Give every temporary package a separate `CARGO_TARGET_DIR`, verify its compile-time manifest root, and never contaminate the root executable.

Do not start/restart services, load/mutate a corpus, or seed an MLflow catalog without authorization. Base needs none of them. D1 rehearsal authority is limited to the already configured local tutor; no script/service starts or unrelated live calls are needed. The limited live D1 evidence is recorded above; health alone is not integration evidence. Leave real-service tests ignored in normal runs when present; report ignored tests and unavailable prerequisites. Do not replace missing live evidence with mocks or confuse compiling a seeder with creating a catalog.

For later-layer rehearsals, use fresh `EVALUATION_STORAGE` names to isolate notes and overwritten diagnostics. Never overwrite real learner state for tests. Keep structural success separate from model/teaching quality: no universal model-superiority, semantic-citation-validation, or mastery claims; summaries are lossy.

## Privacy and preservation

Do not commit private books/excerpts, corpus artifacts, learner records, diagnostics, traces, `.env`, or credentials. Verify corpus access/redistribution rights; ignore rules are not access controls. The inherited plaintext local reader default is not production security; never echo it into logs or telemetry. Harrier's unchanged startup binds to `0.0.0.0`, not loopback-only; do not expose it to untrusted networks. Preserve the Apache license and README provenance.
