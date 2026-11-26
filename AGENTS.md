# Agent guidance

## Purpose and current state

**gdk-for-fun-profit** is a demo-driven Rust talk about purpose-built harnesses helping smaller models, not a claim of universal model superiority. The SDK is **oi-kit (formerly GDK)**; this is not a repository rename. Keep wording generic: no venue, date, or event names. The domain is an educational day-trading learning partner with a deterministic calculator, never trade execution or personalized financial recommendations.

Read `README.md` and `git status` first. Preserve unrelated staged and unstaged work. Inspect the actual checkout rather than treating past permissions or historical documentation as current authorization.

`base` remains the shared foundation. `d2-state-machine` branches directly from updated `base` at `fa5e5c2`, not from D1. The completed D1 comparison is on `d1-loop` at `deb7f69`. An earlier D1 attempt was rejected as a whole and removed in `9f58794`; neither that rejected attempt nor historical Lesson 09 is an architecture to restore.

**Current authorization: the first compile-checkable D3 patch and its validation.** `d3-tutor` was authorized from reviewed D2 at `c47d4f3`; the reviewed D2 branch is clean and committed, not an unstaged handoff. Pause for review before expanding it. Leave these changes unstaged and uncommitted. No further branches/worktrees, staging, commits, pushes, tags, history rewrites, live model calls, service operations, corpus/catalog mutations, learner-file operations, or trace exports without separate explicit authorization. Do not recreate D1 files or `TODO.md`.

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

## D3 approved teaching scope

Keep the normal tutor flow in `src/d3/tutor.rs` and one-lesson line chooser in `src/d3/chooser.rs`, exported by a small `mod.rs`. Retain SDK composition, in-memory effects, and whole-inference-batch completion validation under `src/d2/`; only refactor the fixed-question entry into reusable learner turns. Main retains the async runtime, existing provider loader, and ordinary `Result` return.

D3 is a standalone first step from reusable chat machinery to a domain-specific tutor: persona, behavioral grounding, and capability limits. Keep the teaching guidance; educational reference knowledge belongs to the later RAG demo, not D3. Do not confuse behavioral grounding with evidence for the model's factual answers.

Offer only `1. Getting started in day trading` and `/quit`; EOF exits. Selection creates an empty in-memory conversation and displays a local welcome asking about experience/goals. The opening is solely for display: never send it to the model, serialize it as a message, or add it to conversation history. No model request occurs before genuine nonblank learner input. Read `tutor-contract.md` and `getting-started-guidance.md` directly in `src/d3/` once per selection as system context. They set tutor behavior, not a required curriculum or topic whitelist. Do not restore duplicate runtime copies under `lessons/`.

The user requested removing the D3 reference-content file (`getting-started-material.md`, described as references) while retaining guidance information. Do not load educational reference material or inject expected calculator answers or fabricated calls/results. Keep the planned-versus-realized-loss caveats in capability instructions; do not change other retained lessons.

`/finish` returns to the chooser; each new selection has no prior learner history. `/quit` and EOF exit. Only exact trimmed commands are controls; ignore blank conversation input and reprompt invalid chooser input. Use ordinary line input, not raw mode, arrow keys, aliases, or custom Ctrl-C handling. Commands are read only between turns; they cannot interrupt a hanging request. Errors propagate normally. The only executable capability remains the validated calculator, not execution or personalized recommendations. Conceptual questions need no calculation.

D3-owned completed-answer prose rendering reuses `display_control`; it is a small heading/emphasis/backtick formatter, not a streaming or general Markdown framework. Preserve arithmetic and raw history/context. Keep reasoning and usage reports out of the display. Do not add dependencies, memory/files, retrieval, compaction, tracing, evaluation, other commands, budgets, output allocations, timeouts, retries/recovery, telemetry, or future-layer scaffolding.

## Inherited D2 checkpoint scope

The fixed-question/noninteractive behavior below describes reviewed D2 at `c47d4f3`, not a prohibition on the D3-owned flow above. Its SDK correctness boundaries remain in force.

One fixed question, no stdin or interactive conversation. The application supplies the initial conversation, configured provider/model, calculator capability, and minimal in-memory session/effect integration. The SDK owns the inference/tool cycle through `StateMachine::run`; do not manually drive its steps or recreate D1's loop.

Keep composition and execution visible first in `src/d2/state_machine.rs`, exported by a small `src/d2/mod.rs` and wired into `main.rs`. Main only initializes the required async runtime, loads the configured provider/model, awaits the demo, and returns an ordinary `Result`.

Use only two ordered steps: SDK `ToolOperation`, then `InferenceRunner`. Each pass starts at the top with a newly loaded session snapshot. Apply effects to the in-memory conversation before the next pass. Use the existing calculator adapter/schema; SDK dispatch owns original-ID correlation. A fixed prompt does not make model behavior deterministic.

No application-level runaway guards, turn/call budgets, output-token allocations, receive budgets, timeouts, custom Ctrl-C/exit handling, retries/recovery, telemetry, usage reports, or partial-run accounting. Do not substitute SDK budget operations. No chooser, commands, tutor framework, learner memory, retrieval, compaction, tracing, evaluation, or future-demo scaffolding.

The SDK requires a cancellation token and emitter. Create only that plumbing, with no custom cancellation or Drop instrumentation. Display accepted effects rather than provisional streamed events; the unused event receiver can be dropped. Use SDK `run` rather than taking over stepping/finalization. The session is one mutex-protected value, not a database or session manager.

**Pinned SDK correctness boundary:** alpha.15 inference can return partial messages alongside an error and does not require successful finish evidence before yielding effects. Validate the entire inference effect batch before applying any messages: reject message errors, output-limit flags, and absent/unsuccessful finish reasons. The configured backend uses OpenAI Chat Completions `stop`/`tool_calls`. This is not an output allocation or recovery policy. The SDK retains only the latest usage snapshot; absent completion evidence must fail closed. Do not print or accumulate usage counters.

Retain SDK conversation assembly, thinking/signature semantics, and distinct tool-call IDs. The SDK deduplicates repeated IDs before effects; this patch does not add raw-stream validation or ID repair. The existing provider's internal transport retries are unchanged, and no application retry is added. Without budgets/timeouts there is no guarantee of termination if the model continues requesting tools or a provider hangs.

Keep the transcript question → request with ID → result with matching ID → answer. Print no reasoning, provider configuration, schemas, repeated history previews, or usage. Entry `"51.20"`, stop `"50.70"`, and named share count `200` give calculator result `$100.00`; `100` shares give `$50.00`. Never inject those results or expected calls into the running demo. Planned loss does not guarantee realized loss: fees, slippage, gaps, and execution uncertainty matter. No trade execution or personalized recommendations.

## Reviewed foundation and dependency authority

- Package/bin: `day-trader-tutor`; library: `day_trader_tutor`; Rust **1.95.0** from `rust-toolchain.toml`.
- Shared foundation modules remain `calculator`, `provider_setup`, and `display_control`, exported by `lib.rs`, with their child tests. D2 introduced `src/d2/` and minimal async main wiring. D3 adds `src/d3/` while retaining inherited implementation paths. Unlike base, D2/D3 load a provider and can make model requests; building is not permission to run them.
- Reuse `provider_setup::default_provider_path()` and `provider_setup::load_provider(&Path)`. The loader already loads dotenv before construction and selects the first configured model. Do not assume a D1-specific loader exists or add a provider-file CLI override unasked.
- Reuse the calculator's checked exact-decimal arithmetic, decimal-string arguments, validation, allowlisted adapter, and schema. Do not rewrite these for D2.
- Reuse `display_control` for palette and independent stdout/stderr terminal/plain gating, including empty `NO_COLOR` and `TERM=dumb`. Keep ANSI at display boundaries, never in history or tool arguments/results. Tutor-specific prose rendering belongs to D3.
- Preserve the existing manifest and lockfile. The two oi-kit crates, `oi-kit-provider-types` and `oi-kit-providers`, remain exactly pinned to **`0.1.0-alpha.15`**, with providers using `rustls-tls`. Keep the existing compatible RMCP resolution and foundation dependencies (`anyhow`, `dotenvy`, `rust_decimal`, `serde`, `serde_json`); no broad refresh or pin changes.
- D2 adds exactly pinned `oi-kit-agent = "=0.1.0-alpha.15"` with `rustls-tls`, plus `async-trait`, `tokio`, and `tokio-util` for the SDK traits, async runtime, channel, and required cancellation token. Preserve existing locked versions; add only required transitive resolutions. Do not copy D1's manifest or add a direct stream utility without need.
- Consult official oi-kit documentation **and the exact pinned SDK source** for API/behavior claims. Newer docs do not authorize migration. See README's SDK references.
- `embedding-code/` stays a separate package, not a workspace member. Its manifest, lockfile, and workflow are outside D2/D3 scope.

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
                                └── d6-compaction
                                     └── d7-tracing
```

This is the intended topology, not permission to create branches. **D1 and D2 are siblings** comparing application-owned versus SDK state-machine loop ownership for the same scenario. Agree comparable behavior and safeguards so the comparison isolates that distinction. From D2 onward, each adjacent diff should introduce only its named layer and directly related assets/tests/docs.

- Put demo-specific implementation under `src/dN/`, where N is the **introducing demo**, with a small `mod.rs` and child tests as needed. Keep shared foundation support at the source root. Do not scaffold future directories or introduce a generic framework.
- D1's instructional entry is `src/d1/agent_loop.rs` on its own branch; do not copy it into D2.
- D2 uses `src/d2/state_machine.rs`. Both this file and README explicitly carry the teaching-first principle and introducing-demo layout. Later layers retain inherited implementation paths; do not copy D1 merely to establish numbering.
- D3 retains inherited code under `src/d2/` and adds `src/d3/tutor.rs` and `src/d3/chooser.rs`. Later features likewise retain their introducing-demo paths rather than copying or renumbering inherited code.

| Layer | Historical guide under `lessons/` at `upstream-4a28259` | Feature owner |
| --- | --- | --- |
| D1 | `06-deterministic-tool-response/src` | Application-owned loop and correlated deterministic tool results. |
| D2 | `09-machine-conversation-tools/src` | Same fixed scenario through the SDK state machine; in-memory effects and SDK ownership/cleanup boundaries, not a cancellation/Drop demonstration. |
| D3 | `10-day-trading-learning-partner/src` | Tutor, chooser, interactive conversation, `/finish`, `/quit`, EOF, and tutor prose. |
| D4 | `11-learner-memory/src` | Genuine provenance; reading consent versus explicit writes; independent default-no model-note approval. |
| D5 | `12-specialized-retrieval/src` | Automatic retrieval and `rag/` library ownership; privacy and citation identity, not semantic proof. |
| D6 | `13-context-compaction/src` | Authoritative state versus lossy summaries; establish `learning/` before D7 when needed. |
| D7 | `14-agent-evaluation/src` | Isolated tracing/evaluation; restore the seeder's manifest registration. |

Historical code is a selective guide, **not a drop-in implementation or authorization to restore whole source trees**. Use pristine `upstream-4a28259` and adapted baseline/fixes `84264ee`; do not modify the pristine tag. Establish `rag/` in D5, not D6, and learning mechanics before D7 so tracing does not own those refactors. Discuss earlier-layer fixes before any history rewrite; tags freeze reviewed states only when separately authorized.

Future command contracts return with their owners, not as D1 scaffolding:

- D3: `/finish` returns to the chooser; a new selection starts a fresh session. `/quit` and EOF exit.
- D4: `/learned <concept>` is an explicit local completion declaration, not mastery. Preserve validation, duplicate/capacity/storage checks and applicable context maintenance, which may no-op. Its explicit append authority is separate from consent to read saved notes; declined reading consent must not be bypassed by reloading after an append. Model-proposed notes require independent default-no approval and genuine-learner provenance.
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

README records the **historical foundation checkpoint** of 24 passing tests and its display checks. Those are not D3 validation results; retain the D2 checkpoint and report fresh D3 evidence separately. Offline construction, health probes, and mocks are not live model integration or teaching-quality evidence.

No live calls or service operations are authorized by this document. Ask before any rehearsal against the configured tutor; do not start/restart infrastructure, modify the provider JSON or `presentation/start-infra.sh`, load a corpus, seed a catalog, or export traces. Compiling a seeder is not executing it.

Every temporary Cargo package needs its **own `CARGO_TARGET_DIR`** and verified compile-time manifest root; never replace the normal root executable with a temporary-package build. Later authorized rehearsals must isolate learner records and overwritten diagnostics with fresh `EVALUATION_STORAGE` names, never real learner state. Structural success is not semantic reliability, model superiority, or mastery; summaries are lossy.

## Preservation and privacy

- Preserve the D3 tutor contract and teaching guidance under `src/d3/`, the retained `lessons/11-*` through `lessons/14-*` runtime content, and Lesson 14 rubric/scenarios, dataset, and seeder source. Only the seeder's manifest registration is absent from the foundation; keep it absent until D7. These assets are not disposable documentation.
- Preserve provider JSON, model/infrastructure choices, Apache license, and README provenance. Inherited full-runtime instructions are future-layer/reference material, not foundation or D1 requirements.
- `old/` is temporary local reference only. Keep `/old/` in `.git/info/exclude`, not `.gitignore`. Never commit, force-add, depend on, delete, or make another legacy copy without authorization.
- The original repository receives backports from here only. Keep `upstream` push-disabled; never push upstream during normal work.
- Do not commit private books/excerpts, corpus artifacts, learner records, diagnostics, traces, `.env`, or credentials. Verify source access/redistribution rights; ignore rules are not access controls. Never echo the inherited plaintext reader credential into logs or telemetry.
- Harrier's unchanged startup binds to `0.0.0.0`; loopback client URLs do not make it loopback-only. Do not expose it to an untrusted network.