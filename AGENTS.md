# Agent guidance

## Purpose and approved scope

**gdk-for-fun-profit** is a demo-driven Rust talk about purpose-built harnesses helping smaller models, not a claim of universal model superiority. The SDK is oi-kit (formerly GDK); this is not a repository rename. Keep wording generic: no venue, date, or event names. The domain is an educational day-trading learning partner with a deterministic calculator, never trade execution or personalized financial recommendations.

Demo/presentation code needs to:

1. Work
2. Be as simple and clear as possible highlighting the concepts being taught
3. Be as generic as possible in trapping and bubbling up errors and exceptions.
4. Safeguard only against catastrophic failures

Presentation/demo code does not follow “best practices” for production applications unless that is the point of the talk. It should be Pythonic or idiomatic Rust for sure. But really, you keep writing code that is doing so much that it makes it hard to use for teaching

Read `README.md` and `git status` first. Preserve unrelated staged/unstaged work; ask before big moves or uncertain scope/architecture changes. Work in small, projector-readable steps. The approved pass constructs **Demo 1 on `d1-loop`**, building on `base` from adapted baseline `84264ee` on `main`, not a full application migration. Previously authorized D1 checkpoint/refactor commits, the additive shared display-control rename on `base`, and rebasing unpublished D1 commits are complete. The current approved follow-up retains the numbered `src/d1/` layout and simplifies D1 for presentation: normal flow first, concise direct display and Result-based failure, no detailed run-report/event framework, and generous consolidated budgets. Leave all follow-up changes unstaged and uncommitted for review; no new commit or rebase is authorized. No future demos, tags, pushes, additional branches, new GitHub repositories, or further legacy copies in this pass.

## Durable demo-first implementation principle

Build a teaching example, not a hardened application. First-time reader comprehension is the primary acceptance criterion.
Implement only the behaviors explicitly requested. Do not interpret “good engineering” or “minimum safeguards” as permission to add more features.
For D1, main should only initialize the async runtime, load the configured provider/model, and await the demo. Ordinary Result error propagation is sufficient.
Do not add application-level timeouts, custom Ctrl-C handling, elaborate exit-status handling, recovery policies, telemetry, or runner/event/report abstractions unless I explicitly request them. Do not move excluded machinery into helpers.
Preserve the correctness necessary to demonstrate the feature: proper SDK message assembly, tool request/result correlation, and the existing validated calculator.
Before adding supporting code, ask: “Is this required for the concept being demonstrated, or am I adding another application feature?” Omit the latter.
If earlier instructions require excluded behavior, identify that conflict before implementation rather than silently retaining it.

- **Readability and simplicity take priority over completeness.** Build the smallest honest demonstration of each concept, plus the minimum safeguards needed to run it predictably. This is a layered talk, not a production-grade application tutorial or a wholesale migration.
- Put the normal flow first and keep the feature's important decisions visible. Prefer named values, ordinary loops and straightforward Result-based failure over generic runners, event/report frameworks, exhaustive outcome taxonomies, rehearsal counters or future-proofing. Do not merely hide unnecessary machinery in helpers. Small idiomatic types are welcome when they clarify the feature; neither banning enums nor golfing line count is the goal.
- Use generous output-token, receive-size and timeout allocations as background backstops, not limits expected to interrupt ordinary demonstrations. Stop clearly on failure; comprehensive recovery and partial-run reporting are not D1 teaching objectives.
- Simplicity must preserve honest operation: SDK-correct complete-message assembly, all-block tool handling, original correlation IDs, calculator validation/allowlist, finite execution, owned-future cancellation and nonzero fatal exits. A fixed prompt does not make model output deterministic; never inject expected requests or results to force a successful demo.
- Add machinery only when a layer's teaching objective requires it. D1 and D2 must have comparable scenario/safeguards so their comparison isolates loop ownership. **D2 branches from base: explicitly carry this principle and the numbered-layout convention into D2's AGENTS.md and README when authorized.** Do not copy D1 implementation or scaffold future features to do so.

### Scope is a feature allowlist

- **First-time reader comprehension is the primary acceptance criterion.** Implement only explicitly requested behavior, plus the plumbing required to demonstrate it correctly. “Good engineering” and “minimum safeguards” are not open-ended authorization to add application features.
- Before adding supporting code, ask: **“Is this required for the concept being demonstrated, or am I adding another application feature?”** Omit the latter unless explicitly requested. Preserve necessary SDK/message/correlation correctness and the existing validated calculator.
- Simplification can mean **removing behavior**, not merely shortening its implementation. Do not retain unneeded machinery by moving it into helpers, configuration, or another module.
- Do not independently add application-level timeouts, custom Ctrl-C handling, elaborate exit-status handling, recovery policies, telemetry, or runner/event/report abstractions. Include these only when explicitly part of the agreed scope or the layer's teaching objective, not as default hardening.
- The default entrypoint should initialize the required runtime, load the configured provider/model, and invoke the demo. Ordinary `Result` error propagation is preferred over bespoke startup/outcome handling. Async runtime plumbing may be necessary; it does not justify adding cancellation or supervision features.
- **Surface conflicting requirements before implementation.** If an older instruction requires machinery that conflicts with a new simplification request, identify the specific conflict and resolve it with the user. Do not silently retain that machinery or silently discard an explicit requirement. Earlier authorization does not make a feature permanently exempt from simplification.

The D1 timeout/Ctrl-C requirements below describe the current implementation contract, not a permanent template for every demo. This guidance update alone does not remove that behavior from the source; resolve its scope explicitly before the next runtime change and update behavioral documentation together with any removal.

## D1 boundary and dependency authority

- Root package/bin: `day-trader-tutor`; library: `day_trader_tutor`; Rust **1.95.0**.
- D1 is a conventional **application-owned bounded loop** using oi-kit provider streams, messages, and tool types, not `oi-kit-agent`. D2's sibling state-machine implementation is not present.
- `src/` layout: `lib.rs`, thin `main.rs`, and `d1/mod.rs` declaring visible orchestration in `d1/agent_loop.rs`, bounded SDK `Conversation` assembly in private `d1/response_stream.rs`, and demo-specific display in `d1/demo.rs`, with child tests beside their modules. Retained shared `calculator.rs`, `provider_setup.rs`, and `display_control.rs` stay at the source root. Do not leave later-layer modules active or scaffold future features.
- Thin main calls existing provider support: load dotenv/default config, choose the first configured model, construct a provider, run D1, and handle Ctrl-C/exit status. Do not advertise a provider-file CLI override. No chooser, slash commands, learner-file access, retrieval, compaction, tracing, or evaluation.
- Historical base behavior remains a comparison, not D1 behavior: base main takes no arguments, makes no model requests, starts no agent, reads/writes no learner files, and needs no infrastructure; its callable provider support is not called by base main.
- Reuse the validated calculator's explicit checked exact-decimal rules, allowlisted adapter/schema, and argument validation. `display_control` owns palette and independent stdout/stderr terminal/plain gating; defer tutor `TerminalProse`. No ANSI in history or provider inputs.
- Keep root dependencies `anyhow`, `dotenvy`, `oi-kit-provider-types`, `oi-kit-providers` with `rustls-tls`, `rmcp` compatible with the SDK's 3.9.0 semver requirement (base validated resolution 3.11.0), `rust_decimal`, `serde`, `serde_json`. Keep the two oi-kit crates exactly pinned to `0.1.0-alpha.15`. D1 permits direct Tokio/futures and test-only `async-trait`; no direct `oi-kit-agent` until D2.
- No broad dependency refresh or pin changes in D1. The foundation refresh is historical, not authorization to repeat it. Consult official docs **and exact pinned SDK source** for API claims; newer docs do not authorize further migration. See README's focused SDK boundary/reference section.
- `embedding-code/` stays separate, not a workspace member. Its manifest, lockfile, and workflow are outside this D1 change.

## D1 scenario, stream, and execution contract

- Fixed educational scenario: `SHARE_COUNT` in `src/d1/agent_loop.rs` is `200`, entry `51.20`, stop `50.70`; the calculator yields `100.00`. Demo tweak: change shares to `100`, expect `50.00`, then restore `200`. This is arithmetic, not personalized advice or a guarantee of realized loss.
- Keep inference → fully receive/check response → inspect every content block → validate/dispatch tools → append correlated results → repeat visible in `src/d1/agent_loop.rs`. The stream helper uses SDK `Conversation` assembly, not flattened text or hand-rolled thinking/signature concatenation. Tool schemas do not execute tools.
- Generous demo limits: 4 inference calls, 8 aggregate tool requests, 10 minutes for the model/tool run, one run-wide 16 MiB serialized received SDK-data cap, and `max_tokens = 16384` per request. Separate text-byte and stream-item budgets were intentionally removed. The prompt still asks for concise prose. Output allocation must fit input plus server context; the supplied script specifies 131,072 context tokens, but running-server capacity has not been checked in this pass. Never make an extra inference call after reaching a cap; an oversized batch fails before any of it executes, without recovery or synthetic error-result bookkeeping for that batch.
- Unknown tools and invalid arguments produce correlated error results. Invalid request IDs (including empty or duplicate IDs) are fatal before any dispatch. Never execute tool calls from incomplete, failed, cancelled, or over-limit streams, even if an SDK item already contains assembled arguments.
- Main owns Ctrl-C and the overall timeout; dropping the loop drops its owned request/stream. Partial messages and usage are not retained on interruption. Do not promise that remote inference stopped. SDK internals may buffer raw bytes/arguments before application limits see them; these are not raw HTTP ingress limits.
- Display only the latest usage snapshot per completed inference call, not a sum of streaming snapshots. Unknown token counts remain unknown, not zero; do not build partial-run telemetry machinery.
- Display question → tool request ID/arguments → correlated result → answer, plus concise completed-call usage. Keep full history internally without repeated previews or schema/debug dumps. Do not claim the transcript is an HTTP request payload. No reasoning content or provider debug output. Keep simple direct display functions separate from orchestration, without an event framework, and preserve independent stdout/stderr plain/color gating.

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

### Durable source-layout convention

- Put demo-specific implementation under `src/dN/`, where N is the **introducing demo**, with child tests alongside their modules and a small `mod.rs` for declarations. Keep shared foundation support (`calculator`, `provider_setup`, `display_control`) at the source root. Do not add compatibility wrappers or a generic framework just for the move.
- D1's presentation entrypoint is `src/d1/agent_loop.rs`; its renderer remains `src/d1/demo.rs` and its internal receiver is `src/d1/response_stream.rs`.
- When D2 is authorized, use `src/d2/state_machine.rs`. **D2 branches from base and does not inherit D1's documentation: explicitly carry this convention into D2's AGENTS.md and README.** Do not copy D1 code or create a D1 dependency just to establish numbering.
- D3 inherits D2's `src/d2/` implementation unchanged in location and adds `src/d3/tutor.rs` and `src/d3/chooser.rs`. Apply the same origin-based numbering to later demos: retain inherited feature paths, rather than copying or renumbering them to the current demo. Ordinary changes needed by a new feature do not change the inherited module's origin.
- Preserve the D5 `rag/` and pre-D7 `learning/` ownership contracts below within this convention. Numbering must not postpone their introduction or make tracing own their refactors.
- Branches select demo states; later authorized tags freeze reviewed states. Neither requires source copies or renames. Future paths here are guidance only: create no future directories, placeholder modules, branches, or tags before their work is authorized.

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

### Current simplified D1 evidence

All five root checks passed on Rust 1.95.0; **78 tests passed, zero failed/ignored**, no Clippy warnings. The checks cover the retained foundation and focused D1 loop/history/correlation, complete SDK assembly/finish/usage, consolidated receive-size bound, safe display and short offline pending-setup/stream Drop tests. D1 loop/receiver/renderer total 406 lines instead of the preceding 942; readability, not line-count minimization, is the objective. No live calls or service operations were performed. Acceptance of the larger output ceiling and live run time remain unverified; the full 10-minute timeout and real SIGINT were not rehearsed for this implementation.

### Historical D1 evidence — before simplification

The original D1 and numbered-directory-only refactor each passed all five root checks with 85 tests, zero failed/ignored, and no Clippy warnings. Those results included now-removed partial-run reporting and overlapping budget tests. Pending request/stream cleanup used short offline deadlines; a full 120-second live timeout was not forced. The following live/display evidence predates both the layout-only follow-up and the approved simplification and used the old 2,048-token, 120-second, 256 KiB-data budgets; it does not validate today's larger allocations.

Configured-local-tutor rehearsals: the 200-share default and 100-share source tweak each completed with 2 inference calls, 1 correct request/result pair, and `$100.00`/`$50.00` respectively. Shares were restored to 200 and the root executable rebuilt. Both explanations included uncertainty/cost caveats; the 100-share answer added personal trading-plan/risk-tolerance wording, a quality limitation. A further 200-share terminal run produced `$100.00` but hit the 256 KiB SDK-data limit during its second response; it exited 1 without claiming completion. Real SIGINT during first inference exited 130 with no tool execution and unknown unreceived usage. No remote-termination claim is made.

Twelve offline display-helper and twelve actual-binary early-failure PTY/pipe combinations passed, covering independent stdout/stderr, ordinary color, empty `NO_COLOR` and `TERM=dumb`. Redirected live transcripts were plain; the terminal live run colored stdout while redirected stderr stayed plain. See README for outcomes and the manual procedure. Keep structural evidence separate from live/model-quality evidence; do not generalize these few rehearsals.

Preparation-package `cargo check --locked --manifest-path embedding-code/Cargo.toml --all-targets` passed under Rust 1.95.0 with no manifest/lock changes; preparation tests and corpus operations were not run. Do not default to `--all-features`. Give every temporary package a separate `CARGO_TARGET_DIR`, verify its compile-time manifest root, and never contaminate the root executable.

The current approved simplification pass requires offline checks only; do not repeat live model calls or service operations for it. Do not start/restart services, load/mutate a corpus, or seed an MLflow catalog without authorization. Base needs none of them. D1 rehearsal authority is limited to the already configured local tutor; no script/service starts or unrelated live calls are needed. The limited live D1 evidence is recorded above; health alone is not integration evidence. Leave real-service tests ignored in normal runs when present; report ignored tests and unavailable prerequisites. Do not replace missing live evidence with mocks or confuse compiling a seeder with creating a catalog.

For later-layer rehearsals, use fresh `EVALUATION_STORAGE` names to isolate notes and overwritten diagnostics. Never overwrite real learner state for tests. Keep structural success separate from model/teaching quality: no universal model-superiority, semantic-citation-validation, or mastery claims; summaries are lossy.

## Privacy and preservation

Do not commit private books/excerpts, corpus artifacts, learner records, diagnostics, traces, `.env`, or credentials. Verify corpus access/redistribution rights; ignore rules are not access controls. The inherited plaintext local reader default is not production security; never echo it into logs or telemetry. Harrier's unchanged startup binds to `0.0.0.0`, not loopback-only; do not expose it to untrusted networks. Preserve the Apache license and README provenance.

Demo/presentation code needs to:

1. Work
2. Be as simple and clear as possible highlighting the concepts being taught
3. Be as generic as possible in trapping and bubbling up errors and exceptions.
4. Safeguard only against catastrophic failures

Presentation/demo code does not follow “best practices” for production applications unless that is the point of the talk. It should be Pythonic or idiomatic Rust for sure. But really, you keep writing code that is doing so much that it makes it hard to use for teaching