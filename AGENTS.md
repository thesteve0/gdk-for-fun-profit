# Agent guidance

## Purpose and current state

**gdk-for-fun-profit** is a demo-driven Rust talk about purpose-built harnesses helping smaller models, not a claim of universal model superiority. The SDK is **oi-kit (formerly GDK)**; this is not a repository rename. Keep wording generic: no venue, date, or event names. The domain is an educational day-trading learning partner with a deterministic calculator, never trade execution or personalized financial recommendations.

Read `README.md` and `git status` first. Preserve unrelated staged and unstaged work. Inspect the actual checkout rather than treating past permissions or historical documentation as current authorization.

`base` remains the shared foundation. `d2-state-machine` branches directly from updated `base` at `fa5e5c2`, not from D1. The completed D1 comparison is on `d1-loop` at `deb7f69`. An earlier D1 attempt was rejected as a whole and removed in `9f58794`; neither that rejected attempt nor historical Lesson 09 is an architecture to restore.

**D4 is complete on `d4-memory`, as confirmed by the user**, including learner memory, discussion compaction, and the purple approximate-context footer. It builds directly on completed D3 `88f1603` on `d3-tutor`, directly parented by reviewed D2 `c47d4f3`; D3 manual rehearsal was user-reported. D4 added no dependencies or pin changes. The user owns the remaining D4 commit and push; leave these documentation changes unstaged and uncommitted. D5 starts in a separate discussion with read-only design review. After explicit plan and branch-preparation approval, that discussion creates `d5-rag` directly from the verified final D4 tip, not D3 or `main`; this completion handoff does not create it. No other branches/worktrees, staging, commits, pushes, tags, history rewrites, live model calls, real learner-record access, service operations, corpus/catalog mutations, or trace exports without separate explicit authorization. D5 and D7 remain planned; the dedicated D6 compaction demo is retired. Do not recreate D1 files or `TODO.md`.

## Teaching-first implementation principle

Demo/presentation code needs to:

1. Work.
2. Be as simple and clear as possible, highlighting the concepts being taught.
3. Be as generic as possible in trapping and bubbling up errors and exceptions.
4. Safeguard only against catastrophic failures.

**Build a teaching example, not a hardened application. First-time reader comprehension is the primary acceptance criterion.** Use idiomatic Rust, but do not apply production patterns unless they are the concept being demonstrated.

- **Scope is a feature allowlist.** Implement only explicitly requested behavior and the plumbing necessary to demonstrate it correctly. “Good engineering” and “minimum safeguards” are not permission to add application features.
- Before adding supporting code, ask: **“Is this required for the concept being demonstrated, or am I adding another application feature?”** Omit the latter unless requested.
- Put the normal flow first. Prefer named values, ordinary loops, and straightforward `Result` propagation. Explain concepts before APIs; keep comments concise and projector-readable.
- Simplification can mean **removing behavior**, not just shortening it or moving it into helpers. Do not hide unwanted machinery behind a thin entrypoint.
- Do not independently add application-level timeouts, custom Ctrl-C handling, elaborate exit-status handling, recovery policies, telemetry, runner/event/report frameworks, exhaustive outcome taxonomies, or partial-run accounting.
- Small idiomatic types and helpers are welcome when they clarify the demonstrated concept. Neither banning enums nor minimizing line counts is the objective.
- Preserve necessary SDK/message correctness, tool-call/result correlation, and the validated calculator. Simplicity is not permission to fake a successful run.
- **Resolve conflicting requirements before implementation.** Identify the specific conflict and ask; do not silently retain old machinery or discard a current explicit requirement. Earlier authorization does not make a feature permanently exempt from simplification.

## Completed D4 behavior to preserve

D4 owns learner memory and discussion compaction under `src/d4/{command,memory,proposal,compaction}.rs`. Retain the visible tutor flow and chooser under `src/d3/`, and SDK composition/effects/batch validation under `src/d2/`. Main keeps the existing runtime/provider loader and ordinary `Result`. The D2/D3 sections below are historical checkpoints; D4 overrides only the chooser, memory, proposal, and compaction behavior required here, not inherited correctness boundaries.

- Offer two conversation choices: without saved learnings, or with saved learnings. Choice `2` is explicit read consent once per selection. Missing/empty records give a short notice and start fresh. Both choices have empty history and a display-only welcome. Load D3 behavioral instructions once per selection; never turn the welcome into model context. No model request before genuine nonblank learner input; an explicit `/learned` may request a summary only after discussion. Keep the approved chooser help, without adding commands.
- `/finish` clears selection context and returns to the chooser without saving; `/quit` and EOF exit without saving. Only exact trimmed controls and documented `/learned` arguments are commands. Read controls between turns, not during inference.
- **Only `/learned` writes.** `/learned [concept]` defaults to `/learned continue [concept]`. Generate and append a summary, then replace current history and saved context with that summary, retaining behavioral instructions. The exact local continuation prompt is “How should we explore this topic further?” This continuation is allowed even after choice `1`; never reload the saved record after appending.
- `/learned done [concept]` appends, then clears history, saved context, original-learner provenance, and pending approvals. Preserve the approved literal done follow-up in `tutor.rs`. Stay in the same learner loop, not the chooser; `/finish` then choice `2` explicitly reloads saved learnings. Do not clear context before successful append; an exact duplicate entry leaves the discussion unchanged.
- The pure proposal tool uses a strict schema and an exact genuine learner quotation, including the first reply of the current selection. Show independent default-no approval after the tutor answer. Only local `y`/`yes` (case-insensitive) queues a proposal; this does not save it. No model action, tool call, approval answer, or application input gains learner provenance.
- Summaries use filtered genuine learner input and visible tutor prose, with prior context and approved notes separately labeled as data, never raw tool traffic or thinking. Use an isolated SDK run with no tools and whole-inference-batch completion validation. Validate strict summary output and exact source quotations. Original learner statements remain outside model context across continue-compaction for provenance validation, and are cleared on done/new selection. Summaries are lossy; source quotations establish provenance, not the accuracy of generated prose.
- The ignored default record is root `learner-record.md`. Read consent governs injection into model context, not local storage inspection necessary for an explicitly authorized append. Appending never reloads saved content into context. Preserve existing Markdown text and permissions; create a private new file on Unix. Detect exact-entry duplicates; reject symlinks, nonregular files, and invalid UTF-8. Propagate ordinary errors. Do not add record-size, field-length, or provenance-ledger caps, or promise finite model context.
- The approved context-display follow-up adds a purple approximate-token footer after each tutor reply, including the display-only welcome and `/learned` follow-ups. Estimate current instructions, saved context/summary, agent-visible history, and tool definitions with a simple four-characters-per-token heuristic; exclude separate provenance storage and local display text. This is not provider usage reporting, a budget, or exact tokenizer accounting. Keep styling at the display boundary with existing plain-output gating, and never inject or persist the footer.
- No retrieval, tracing, evaluation runtime, telemetry, generic frameworks, budgets, output allocations, timeouts, retries/recovery, or future-layer scaffolding. Preserve the calculator and planned-versus-realized-loss caveats. Do not add dependencies or change pins. Historical lesson sources are selective guides, not files to migrate wholesale.

## Historical D3 checkpoint scope

Keep the normal tutor flow in `src/d3/tutor.rs` and one-lesson line chooser in `src/d3/chooser.rs`, exported by a small `mod.rs`. Retain SDK composition, in-memory effects, and whole-inference-batch completion validation under `src/d2/`; only refactor the fixed-question entry into reusable learner turns. Main retains the async runtime, existing provider loader, and ordinary `Result` return.

D3 is a standalone first step from reusable chat machinery to a domain-specific tutor: persona, behavioral grounding, and capability limits. Keep the teaching guidance; educational reference knowledge belongs to the later RAG demo, not D3. Do not confuse behavioral grounding with evidence for the model's factual answers.

Offer only `1. Getting started in day trading` and `/quit`; EOF exits. Selection creates an empty in-memory conversation and displays a local welcome asking about experience/goals. The opening is solely for display: never send it to the model, serialize it as a message, or add it to conversation history. No model request occurs before genuine nonblank learner input. Read `tutor-contract.md` and `getting-started-guidance.md` directly in `src/d3/` once per selection as system context. They set tutor behavior, not a required curriculum or topic whitelist. Do not restore duplicate runtime copies under `lessons/`.

The user requested removing the D3 reference-content file (`getting-started-material.md`, described as references) while retaining guidance information. Do not load educational reference material or inject expected calculator answers or fabricated calls/results. Keep the planned-versus-realized-loss caveats in capability instructions; do not change other retained lessons.

`/finish` returns to the chooser; each new selection has no prior learner history. `/quit` and EOF exit. Only exact trimmed commands are controls; ignore blank conversation input and reprompt invalid chooser input. Use ordinary line input, not raw mode, arrow keys, aliases, or custom Ctrl-C handling. Commands are read only between turns; they cannot interrupt a hanging request. Errors propagate normally. The only executable capability remains the validated calculator, not execution or personalized recommendations. Conceptual questions need no calculation.

D3-owned completed-answer prose rendering reuses `display_control`; it is a small heading/emphasis/backtick formatter, not a streaming or general Markdown framework. Preserve arithmetic and raw history/context. Keep reasoning and usage reports out of the display. The D3 checkpoint added no dependencies, memory/files, retrieval, compaction, tracing, evaluation, other commands, budgets, output allocations, timeouts, retries/recovery, telemetry, or future-layer scaffolding; only the approved D4 additions above supersede that feature scope.

## Historical D2 checkpoint scope

The fixed-question/noninteractive behavior below describes reviewed D2 at `c47d4f3`, not a prohibition on the D3 flow or approved D4 extensions above. Its SDK correctness boundaries remain in force.

One fixed question, no stdin or interactive conversation. The application supplies the initial conversation, configured provider/model, calculator capability, and minimal in-memory session/effect integration. The SDK owns the inference/tool cycle through `StateMachine::run`; do not manually drive its steps or recreate D1's loop.

Keep composition and execution visible first in `src/d2/state_machine.rs`, exported by a small `src/d2/mod.rs` and wired into `main.rs`. Main only initializes the required async runtime, loads the configured provider/model, awaits the demo, and returns an ordinary `Result`.

Use only two ordered steps: SDK `ToolOperation`, then `InferenceRunner`. Each pass starts at the top with a newly loaded session snapshot. Apply effects to the in-memory conversation before the next pass. Use the existing calculator adapter/schema; SDK dispatch owns original-ID correlation. A fixed prompt does not make model behavior deterministic.

No application-level runaway guards, turn/call budgets, output-token allocations, receive budgets, timeouts, custom Ctrl-C/exit handling, retries/recovery, telemetry, usage reports, or partial-run accounting. Do not substitute SDK budget operations. The D2 checkpoint had no chooser, commands, tutor framework, learner memory, retrieval, compaction, tracing, evaluation, or future-demo scaffolding; the approved D3/D4 layers add only their named features.

The SDK requires a cancellation token and emitter. Create only that plumbing, with no custom cancellation or Drop instrumentation. Display accepted effects rather than provisional streamed events; the unused event receiver can be dropped. Use SDK `run` rather than taking over stepping/finalization. The session is one mutex-protected value, not a database or session manager.

**Pinned SDK correctness boundary:** alpha.15 inference can return partial messages alongside an error and does not require successful finish evidence before yielding effects. Validate the entire inference effect batch before applying any messages: reject message errors, output-limit flags, and absent/unsuccessful finish reasons. The configured backend uses OpenAI Chat Completions `stop`/`tool_calls`. This is not an output allocation or recovery policy. The SDK retains only the latest usage snapshot; absent completion evidence must fail closed. Do not print or accumulate usage counters.

Retain SDK conversation assembly, thinking/signature semantics, and distinct tool-call IDs. The SDK deduplicates repeated IDs before effects; this patch does not add raw-stream validation or ID repair. The existing provider's internal transport retries are unchanged, and no application retry is added. Without budgets/timeouts there is no guarantee of termination if the model continues requesting tools or a provider hangs.

Keep the transcript question → request with ID → result with matching ID → answer. Print no reasoning, provider configuration, schemas, repeated history previews, or usage. Entry `"51.20"`, stop `"50.70"`, and named share count `200` give calculator result `$100.00`; `100` shares give `$50.00`. Never inject those results or expected calls into the running demo. Planned loss does not guarantee realized loss: fees, slippage, gaps, and execution uncertainty matter. No trade execution or personalized recommendations.

## Reviewed foundation and dependency authority

- Package/bin: `day-trader-tutor`; library: `day_trader_tutor`; Rust **1.95.0** from `rust-toolchain.toml`.
- Shared foundation modules remain `calculator`, `provider_setup`, and `display_control`, exported by `lib.rs`, with their child tests. D2 introduced `src/d2/` and minimal async main wiring. D3 adds `src/d3/` while retaining inherited implementation paths. D4 adds `src/d4/` without relocating inherited code. Unlike base, D2 onward load a provider and can make model requests; building is not permission to run them.
- Reuse `provider_setup::default_provider_path()` and `provider_setup::load_provider(&Path)`. The loader already loads dotenv before construction and selects the first configured model. Do not assume a D1-specific loader exists or add a provider-file CLI override unasked.
- Reuse the calculator's checked exact-decimal arithmetic, decimal-string arguments, validation, allowlisted adapter, and schema. Do not rewrite these for D2.
- Reuse `display_control` for palette and independent stdout/stderr terminal/plain gating, including empty `NO_COLOR` and `TERM=dumb`. Keep ANSI at display boundaries, never in history or tool arguments/results. Tutor-specific prose rendering belongs to D3.
- Preserve the existing manifest and lockfile. The two oi-kit crates, `oi-kit-provider-types` and `oi-kit-providers`, remain exactly pinned to **`0.1.0-alpha.15`**, with providers using `rustls-tls`. Keep the existing compatible RMCP resolution and foundation dependencies (`anyhow`, `dotenvy`, `rust_decimal`, `serde`, `serde_json`); no broad refresh or pin changes.
- D2 adds exactly pinned `oi-kit-agent = "=0.1.0-alpha.15"` with `rustls-tls`, plus `async-trait`, `tokio`, and `tokio-util` for the SDK traits, async runtime, channel, and required cancellation token. Preserve existing locked versions; add only required transitive resolutions. Do not copy D1's manifest or add a direct stream utility without need.
- Consult official oi-kit documentation **and the exact pinned SDK source** for API/behavior claims. Newer docs do not authorize migration. See README's SDK references.
- `embedding-code/` stays a separate package, not a workspace member. Its manifest, lockfile, and workflow are outside this D4 patch.

## D1 comparison reference, not D2 implementation instructions

D1 demonstrates an **application-owned loop** using oi-kit provider streams, messages, and tool types, not `oi-kit-agent`. Keep this sequence visible in `src/d1/agent_loop.rs`:

1. Ask the provider with the conversation and calculator definition.
2. Fully receive and correctly assemble the response using SDK message/conversation semantics.
3. Inspect every response content block for tool requests.
4. Validate and execute requests through the existing calculator adapter.
5. Append results with the original correlation IDs and continue with complete history, or finish with the model's answer.

Tool schemas advertise capabilities; they do not execute tools. Do not flatten away message structure, hand-roll thinking/signature assembly, silently drop tool blocks, or execute requests from failed/incomplete responses. If minimal correct assembly requires supporting code, explain that need during design review rather than importing the old receiver framework.

The intended fixed educational example is entry `51.20`, stop `50.70`, and **200 shares**, yielding maximum planned loss **`100.00`**. An eventual named share-count tweak to `100` should yield `50.00`, then restore `200`. This is arithmetic, not a guarantee of realized loss; fees, slippage, gaps, and execution uncertainty still matter. A fixed prompt does not make model output deterministic: never inject expected tool requests or results to force success.

Keep the display direct: question → tool request → correlated result → answer. Do not add repeated history previews, schema/debug dumps, reasoning output, or provider-configuration output. If usage is explicitly included, use the latest completed-call snapshot rather than summing streaming snapshots; unknown counters stay unknown. These correctness notes do not authorize a reporting framework.

No chooser, slash commands, learner memory, retrieval, compaction, tracing, or evaluation belongs in D1.

## Branches, source layout, and future ownership

```text
upstream-4a28259
  └── main (adapted baseline: 84264ee)
       └── base
            ├── d1-loop
            └── d2-state-machine
                 └── d3-tutor
                      └── d4-memory
                           └── d5-rag
                                └── d7-tracing
```

This is the intended topology, not permission to create branches. D4 now owns compaction; the dedicated D6 demo is retired. Keep existing later names, including D7, until separately decided; leave historical Lesson 13 assets untouched. **D1 and D2 are siblings** comparing application-owned versus SDK state-machine loop ownership for the same scenario. Agree comparable behavior and safeguards so the comparison isolates that distinction. From D2 onward, each adjacent diff should introduce only its named layer and directly related assets/tests/docs.

- Put demo-specific implementation under `src/dN/`, where N is the **introducing demo**, with a small `mod.rs` and child tests as needed. Keep shared foundation support at the source root. Do not scaffold future directories or introduce a generic framework.
- D1's instructional entry is `src/d1/agent_loop.rs` on its own branch; do not copy it into D2.
- D2 uses `src/d2/state_machine.rs`. Both this file and README explicitly carry the teaching-first principle and introducing-demo layout. Later layers retain inherited implementation paths; do not copy D1 merely to establish numbering.
- D3 retains inherited code under `src/d2/` and adds `src/d3/tutor.rs` and `src/d3/chooser.rs`. Later features likewise retain their introducing-demo paths rather than copying or renumbering inherited code.

| Layer | Historical guide under `lessons/` at `upstream-4a28259` | Feature owner |
| --- | --- | --- |
| D1 | `06-deterministic-tool-response/src` | Application-owned loop and correlated deterministic tool results. |
| D2 | `09-machine-conversation-tools/src` | Same fixed scenario through the SDK state machine; in-memory effects and SDK ownership/cleanup boundaries, not a cancellation/Drop demonstration. |
| D3 | `10-day-trading-learning-partner/src` | Tutor, chooser, interactive conversation, `/finish`, `/quit`, EOF, and tutor prose. |
| D4 | `11-learner-memory/src`, `13-context-compaction/src` | Memory and compaction; genuine provenance, read consent versus explicit writes, independent default-no proposal approval. |
| D5 | `12-specialized-retrieval/src` | Automatic retrieval and `rag/` library ownership; privacy and citation identity, not semantic proof. |
| D7 | `14-agent-evaluation/src` | Isolated tracing/evaluation; restore the seeder's manifest registration. |

Historical code is a selective guide, **not a drop-in implementation or authorization to restore whole source trees**. Use pristine `upstream-4a28259` and adapted baseline/fixes `84264ee`; do not modify the pristine tag. Establish memory/learning in D4 and `rag/` in D5, not in tracing. Discuss earlier-layer fixes before any history rewrite; tags freeze reviewed states only when separately authorized.

Current command ownership (not D1 scaffolding):

- D3: `/finish` returns to the chooser; a new selection starts a fresh session. `/quit` and EOF exit.
- D4: `/learned [concept]` and `/learned continue [concept]` summarize, append, and replace discussion context; `/learned done [concept]` summarizes, appends, and clears discussion context while remaining in the learner loop. Only these explicit commands write; read consent and queued proposal approval are separate authorities, as specified above.
- Do not introduce `/activity`, `/help`, or other commands from stale historical prose.

## Validation and operational boundaries

For approved Rust changes, run the five root reproducibility checks and report actual results:

```sh
cargo fmt --check
cargo check --locked --all-targets
cargo clippy --locked --all-targets
cargo test --locked --all-targets
cargo build --locked
```

Do not default to `--all-features`. Tests should protect agreed behavior and necessary correctness, not force rejected policies back into the design. Passing checks and reducing line counts do not establish teaching readability.

README retains the historical foundation, D2, and D3 offline checkpoints. D3 completion/manual rehearsal is user-reported and separate from new D4 checks. The first expanded D4 patch passed all five authorized root checks on Rust 1.95.0, with 77 tests passed, zero failed or ignored, and no Clippy warnings. Scripted providers and disposable storage fixtures exercised the offline boundaries; the demo was built but not launched. No live model calls, real learner-record access, or service/corpus/catalog/trace operations occurred. The approved context-display follow-up also passed all five root checks, with 81 tests passed, zero failed or ignored, and no Clippy warnings; its four additional tests protect estimation, reset behavior, display-only isolation, and purple/plain rendering. No live calls, real records, or services were used. D4 is now user-confirmed complete; that acceptance does not establish a live D4 rehearsal or add validation results. Leave the completion documentation unstaged and uncommitted for the user's remaining D4 commit and push. D5 requires a separate read-only review and explicit plan/branch approval. Offline construction, health probes, and mocks are not live model integration or teaching-quality evidence.

No live calls or service operations are authorized by this document. Ask before any rehearsal against the configured tutor; do not start/restart infrastructure, modify the provider JSON or `presentation/start-infra.sh`, load a corpus, seed a catalog, or export traces. Compiling a seeder is not executing it.

Every temporary Cargo package needs its **own `CARGO_TARGET_DIR`** and verified compile-time manifest root; never replace the normal root executable with a temporary-package build. Any future rehearsal needs separate permission and an isolated learner-storage path, never real learner state. D4 uses root `learner-record.md`, not `EVALUATION_STORAGE`; fresh storage names for overwritten diagnostics belong to later evaluation support. Structural success is not semantic reliability or model superiority; summaries are lossy.

## Preservation and privacy

- Preserve the D3 tutor contract and teaching guidance under `src/d3/`, the retained `lessons/11-*` through `lessons/14-*` runtime content, and Lesson 14 rubric/scenarios, dataset, and seeder source. Only the seeder's manifest registration is absent from the foundation; keep it absent until D7. These assets are not disposable documentation.
- Preserve provider JSON, model/infrastructure choices, Apache license, and README provenance. Inherited full-runtime instructions are future-layer/reference material, not foundation or D1 requirements.
- `old/` is temporary local reference only. Keep `/old/` in `.git/info/exclude`, not `.gitignore`. Never commit, force-add, depend on, delete, or make another legacy copy without authorization.
- The original repository receives backports from here only. Keep `upstream` push-disabled; never push upstream during normal work.
- Do not commit private books/excerpts, corpus artifacts, learner records, diagnostics, traces, `.env`, or credentials. Verify source access/redistribution rights; ignore rules are not access controls. Never echo the inherited plaintext reader credential into logs or telemetry.
- Harrier's unchanged startup binds to `0.0.0.0`; loopback client URLs do not make it loopback-only. Do not expose it to an untrusted network.