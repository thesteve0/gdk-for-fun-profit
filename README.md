# GDK for Fun and Profit

**gdk-for-fun-profit** is a demo-driven Rust talk about purpose-built agent harnesses: deterministic tools, explicit state, useful context, and application-enforced boundaries. The question is how that support can help smaller models deliver better results—not whether any model is universally superior.

The SDK is now **Open Intelligence Kit (oi-kit), formerly the Goose Development Kit (GDK)**. The repository name remains unchanged. This application uses Rust library components directly, not the Goose CLI.

The running example will be an **educational day-trading learning partner** with a deterministic maximum-planned-loss calculator. It does not execute trades or provide personalized financial recommendations.

## Current scope: Demo 1 — the application-owned loop

`d1-loop` builds on the shared `base` foundation. D1 uses oi-kit provider streaming, messages, and tool types inside a **conventional bounded loop owned by this application**. It does not use `oi-kit-agent`. D2 is a planned sibling comparison using the SDK state machine, not an implemented feature or the next addition to D1.

The adapted full application remains available at `84264ee` on `main`; pristine historical source remains at `upstream-4a28259`. This pass is limited to D1, not a full application migration. The user has authorized local D1 checkpoint/refactor commits, an additive shared display-control rename on `base`, and rebasing unpublished D1 commits onto that updated foundation. No tags, pushes, additional branches, or further legacy copies are authorized.

D1 retains the foundation's checked exact-decimal calculator, allowlisted adapter/schema and argument validation, callable provider setup, and independent stdout/stderr terminal/plain-output gating. The thin `main` loads the existing default configuration, selects its first model, and handles Ctrl-C and process exit status; orchestration belongs in `agent_loop.rs`. There is no provider-file CLI override, chooser, interactive tutor, slash commands, learner-file access, retrieval, compaction, tracing, or evaluation. Tutor-specific `TerminalProse` remains deferred.

### Fixed educational scenario and visible boundaries

The fixed example asks for maximum planned loss on **200 shares**, entry **51.20**, stop **50.70**. The deterministic calculator yields **100.00**; this is an educational arithmetic scenario, not a trade recommendation or a guarantee of realized loss. For the source-edit demo, change `SHARE_COUNT` in `src/agent_loop.rs` from `200` to `100`: the calculator result becomes **50.00**. Restore it to `200` afterward. The model's wording is not the arithmetic authority.

The loop requests inference, fully receives and checks the response, inspects every content block, dispatches only allowlisted validated tools, appends correlated results, and repeats only while budget remains. Unknown tools and argument-validation failures get error results correlated to their request IDs. Invalid IDs (including empty or duplicate IDs) are fatal before dispatch; incomplete, failed, cancelled, or over-limit streams never execute tools. Reaching a cap does not permit an extra inference call to ask for a closing answer.

| Application boundary | D1 limit |
|---|---|
| Inference calls | 4 |
| Aggregate tool requests | 8 |
| Wall-clock duration | 120 seconds |
| Received text/thinking | 64 KiB |
| Serialized received SDK data | 256 KiB |
| Model output request setting | `max_tokens = 2048` per request |

A run-wide stream-item bound of **2048** is also enforced. Byte limits apply to data received through the SDK, **not raw HTTP ingress**: the SDK can buffer raw bytes or assemble tool arguments before the application sees an item. Ctrl-C or timeout drops the owned stream/future; this does not promise the remote server has stopped inference. Usage reporting keeps the latest usage snapshot for each call rather than summing streaming snapshots; missing token counts stay unknown, not zero.

The display previews **logical conversation history**, not an HTTP payload. It does not dump reasoning content or provider debug structures. Presentation remains separate from state and provider inputs; ANSI belongs only at the independently gated stdout/stderr display boundary.

## Build and run D1

Run from the repository root. Install Git and Rust via rustup; [rust-toolchain.toml](rust-toolchain.toml) selects **Rust 1.95.0**, rustfmt, and Clippy. Native dependencies may also require a C/C++ toolchain, CMake, and pkg-config. Initial dependency downloads need network access. Unlike the historical base binary, D1 makes model requests and needs the already configured local tutor endpoint available.

Everyday commands:

```sh
cargo run
cargo test
```

`cargo run` contacts the first model in the existing default provider configuration. Only that configured local tutor is authorized for D1 rehearsal; no infrastructure script, service startup/restart, retrieval service, corpus operation, or catalog seeding is needed. Local health is available, but is not live D1 evidence. The five locked reproducibility checks are listed under [Validation](#validation).

The package and binary are `day-trader-tutor`; the library is `day_trader_tutor`.

The following are historical foundation dependency resolutions, not a claim of D1 validation. The foundation refreshed the root dependencies and lockfile rather than retaining inherited locked versions:

| Direct dependency | Validated resolution |
|---|---|
| `oi-kit-provider-types` | `0.1.0-alpha.15` (exact manifest pin) |
| `oi-kit-providers` | `0.1.0-alpha.15` (exact manifest pin, `rustls-tls`) |
| `rmcp` | `3.11.0`, compatible with the SDK's `3.9.0` semver requirement |
| `anyhow` | `1.0.104` |
| `dotenvy` | `0.15.7` |
| `rust_decimal` | `1.43.0` |
| `serde` | `1.0.229` |
| `serde_json` | `1.0.154` |

`Cargo.lock` fixes the dependency resolution. The two oi-kit crates stay exactly pinned to `0.1.0-alpha.15`; non-SDK manifest requirements remain semver ranges until review settles their exact pins. D1 adds direct Tokio and futures support plus test-only `async-trait`; no broad dependency refresh or pin change is authorized. There is no direct `oi-kit-agent` dependency until D2.

`embedding-code/` remains a separate package, not a workspace member; its manifest, lockfile, and workflow are unchanged. Its locked all-target build check passed under the selected Rust 1.95.0 toolchain, but preparation tests and corpus operations were not run.

## Demo plan and contract ownership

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

`d1-loop` is the current authorized layer; D2–D7 remain **planned**, not implemented. Create a future layer only when its parent is ready and the work is authorized. D1 and D2 are siblings: the comparison is an explicit loop versus a state machine for the same scenario, not an incremental feature addition. From D2 onward, each adjacent diff should introduce only its named layer.

| Owner | Contract |
|---|---|
| `base` | Exact-decimal money rules, allowlisted calculator/schema, argument validation, plain/terminal output boundaries, callable provider support. |
| D1 · `d1-loop` | Application-owned provider-stream loop handling all response blocks, tool-call/result correlation, bounded execution, and owned-stream cancellation. |
| D2 · `d2-state-machine` | Same scenario through the state machine; cancellation, effects, and cleanup/Drop ordering. |
| D3 · `d3-tutor` | Tutor persona, chooser, interactive conversation, `/finish`, `/quit`, and tutor prose rendering. |
| D4 · `d4-memory` | Genuine-learner provenance, reading consent separate from explicit `/learned` writes, independent default-no approval for model-proposed notes. |
| D5 · `d5-rag` | Automatic retrieval and the `rag/` library layout; privacy and citation identity checks, not semantic proof. |
| D6 · `d6-compaction` | Context compaction, authoritative state versus lossy summaries; establish `learning/` before D7 when needed. |
| D7 · `d7-tracing` | Tracing/evaluation isolation and restoration of the dataset seeder's manifest registration. |

Historical lesson sources are guides, not drop-in implementations. In particular, D1 uses Lesson 06 as a guide while retaining validated fixes from `84264ee`. [AGENTS.md](AGENTS.md) records source paths and branch discipline.

### Commands return with their owning layers

There are **no slash commands in base or D1**. Preserve these names and behavior when their owners are implemented:

| Owner | Command | Behavior |
|---|---|---|
| D3 | `/finish` | Return to the chooser; a new selection creates a fresh session. |
| D3 | `/quit` | Exit; EOF also exits. |
| D4 | `/learned <concept>` | Explicitly declare local completion, not mastery. Apply validation, duplicate, capacity, and storage checks before appending; request context maintenance, which may no-op. |

Consent permits saved notes to be **read into tutor context**. An explicit `/learned` declaration authorizes its own append even if reading consent was declined; it does not authorize reloading that record into context. Model-proposed notes require separate, default-no local approval. Do not add commands from stale historical prose.

## Repository layout and retained material

D1's source layout keeps the loop visible and helpers narrow:

```text
src/
├── lib.rs
├── main.rs                 # thin setup, Ctrl-C, exit status
├── agent_loop.rs           # visible application-owned orchestration; SHARE_COUNT
├── agent_loop/tests.rs
├── response_stream.rs      # bounded receiving; SDK Conversation assembly
├── response_stream/tests.rs
├── calculator.rs           # retained exact-decimal rules and tool adapter
├── calculator/tests.rs
├── provider_setup.rs       # retained default config and first-model selection
├── provider_setup/tests.rs
├── display_control.rs      # shared palette and stdout/stderr gating
├── display_control/tests.rs
├── demo.rs                 # D1 display, not orchestration
└── demo/tests.rs
```

`display_control.rs` contains reusable terminal controls; `demo.rs` renders the D1 transcript using those controls. Neither owns model/tool orchestration.

No later-layer modules should be active or scaffolded.

- `lessons/10-*/content/` through `lessons/14-*/content/` — retained teaching content needed by future runtime layers, not disposable documentation.
- `lessons/14-agent-evaluation/` — retained rubric, scenarios, seeder source, and dataset. Base removed only the seeder's manifest registration; it remains absent in D1 and returns in D7. These assets are not deleted.
- `presentation/start-infra.sh` and provider JSON — retained unchanged; D1 uses the default provider JSON, while the script remains operational reference.
- `embedding-code/` — separate preparation package and corpus/retrieval documentation.

Local `old/` is temporary reference only, excluded by `/old/` in `.git/info/exclude`, not `.gitignore`. Never commit or depend on it, create another legacy copy, or delete it without authorization. Use Git history for historical source.

## Optional infrastructure: future layers/reference only

**Skip these startup commands for base and the authorized D1 rehearsal.** These are unchanged inherited operational instructions, not evidence that D1 implements or validates the full application. D1 uses the already available configured local tutor only. Starting/restarting services requires separate authorization.

The supplied setup needs Linux, Bash, curl, GNU coreutils, Podman, and the `llama` and `llama-server` commands. Model commands use GPU offloading; compatible hardware, sufficient memory/disk, network access for initial downloads, and registry access are required. Model sizing and GPU flags are unchanged.

```sh
presentation/start-infra.sh
presentation/start-infra.sh status
presentation/start-infra.sh logs tutor   # also: harrier, postgres, mlflow
presentation/start-infra.sh stop
```

| Service | Client endpoint | Supplied configuration |
|---|---|---|
| Tutor | `http://127.0.0.1:8080` | Qwen3.6-35B-A3B, `UD-Q6_K_XL` |
| Embeddings | `http://127.0.0.1:9999` | Harrier OSS v1 0.6B, last-token pooling |
| PostgreSQL/pgvector | `127.0.0.1:55432` | Preloaded image, 511 passages in each prepared collection |
| MLflow | `http://127.0.0.1:5000` | Digest-pinned v3.17.1 image, persistent named volume |

The script defaults to Podman; `CONTAINER_ENGINE` selects another compatible engine. It skips healthy services and leaves existing listeners alone. Health probes do not establish model/corpus compatibility or teaching quality. **Harrier binds to `0.0.0.0` despite loopback client URLs; do not expose it to an untrusted network.**

Logs/PID files default to `/tmp/gdk-presentation-infra/`. `stop` removes the disposable PostgreSQL container; the next start restores the baked-in corpus, not changes made inside that removed container. MLflow data persists in `gdk-dev-mlflow`. `restart` stops services before restarting them. Starting services does not seed an evaluation catalog.

### Provider and environment reference

[custom_aa_llama_qwen3_6-35b.json](custom_aa_llama_qwen3_6-35b.json) retains the local endpoint `http://127.0.0.1:8080` and model `qwen3.6-35b-a3b`, without an API key requirement. The provider-support library selects the first model. D1 loads this existing default file; it offers no positional provider override. Historically, base did not load it at all.

If environment configuration is needed, copy [.env.example](.env.example) to `.env` without overwriting an existing file, then edit it. Never commit `.env` or credentials. Provider definitions are trusted configuration; review their endpoints before use.

Inherited retrieval settings such as `RETRIEVAL_DATABASE_URL`, `HARRIER_URL`, and `TUTOR_URL` belong to later layers/reference, not base or D1 startup. Their model, tokenizer, embedding-profile, and read-only database checks must return with retrieval. The inherited plaintext local reader default is not production credential storage; never reproduce it in logs, diagnostics, or traces.

## Corpus, learner data, and evaluation privacy

The inherited infrastructure uses a preloaded corpus; normal startup does not require ingesting private books. For authorized corpus work, see [embedding-code/README.md](embedding-code/README.md) and [embedding-code/RETRIEVAL.md](embedding-code/RETRIEVAL.md). Their historical workshop references and preparation-runtime profile are not base or D1 features or proof of later runtime compatibility.

Verify access and redistribution rights before using or sharing books, excerpts, or corpus images. Learner records, diagnostics, and traces can also contain private material. Ignore rules are not access controls. Never commit these artifacts, credentials, or `.env`.

When learner storage and evaluation return, use fresh `EVALUATION_STORAGE` names for each rehearsal: inherited storage isolates both notes and overwritten diagnostics under `.evaluation/sessions/<name>/`. Reusing a name reuses its record and replaces its diagnostics. Never test against real learner state. Later runtime layers also need their retained content available; a standalone copied binary is not necessarily a complete installation.

## Validation

### D1 evidence

All five root checks below passed on **Rust 1.95.0**. The test run passed **85 tests, zero failed, zero ignored** (85 library tests; the thin binary has no unit tests), with no Clippy warnings. The retained 24 foundation tests still pass; D1 adds deterministic loop, correlation/error, history-order, assembly/signature, usage-snapshot, output-limit, cancellation/deadline/Drop, provider-override, and display tests. These fixtures are offline structural evidence, not model-quality evidence.

Only the existing configured local tutor was contacted. Its health endpoint returned HTTP 200; the actual inference outcomes were:

| Rehearsal | Observed structural outcome |
|---|---|
| Default 200 shares, redirected output | Exit 0; 2 inference calls; 1 correctly parameterized request and correlated `$100.00` result; ordinary answer. |
| Source tweak to 100 shares, redirected output | Exit 0; 2 inference calls; 1 correctly parameterized request and correlated `$50.00` result; ordinary answer. **Restored to 200 and rebuilt.** |
| Additional 200-share run with terminal stdout, redirected stderr | Exit 1; first call returned a valid request and `$100.00` result, but the second response reached the **256 KiB SDK-data limit** while producing reasoning. No final answer was claimed and no further inference occurred. This is live variability, not a successful completion. |
| Real SIGINT during the first inference | Exit 130; no tool executed; partial/unreceived usage remained unknown; the owned request/stream was dropped. Remote termination was not established. |

Both completed explanations used the calculator's result and mentioned costs/fees, slippage, gaps, and execution/realized-loss uncertainty. The 100-share answer also added a sentence about the user's personal trading plan and risk tolerance: a **wording/personalization limitation**, not a recommendation endorsed by the harness. These observations do not establish consistent teaching quality or model superiority. The terminal run shows that otherwise valid runs can exhaust the fixed budget; limits, provider JSON, model choice, and scenario were not adjusted to manufacture success.

**Display checks:** 12 offline display-helper combinations and 12 actual-binary early-argument-failure combinations passed: independently terminal/redirected stdout and stderr, ordinary color, empty `NO_COLOR`, and `TERM=dumb`. Successful redirected live runs contained no ANSI; the additional terminal run colored stdout and kept redirected stderr plain. Protocol values are escaped only for display; reasoning and provider debug data are not dumped.

**Deadline evidence:** deterministic pending-provider tests use a short deadline and verify Drop during both request setup and stream consumption, including a previously received assembled tool request that must not execute. The full 120-second deadline was **not** forced against the live model. No services were started/restarted, other providers or retrieval/evaluation services contacted, corpora/catalogs mutated, or real learner records used.

Run all five reproducibility checks from the root:

```sh
cargo fmt --check
cargo check --locked --all-targets
cargo clippy --locked --all-targets
cargo test --locked --all-targets
cargo build --locked
```

### Short manual rehearsal

1. With the configured local tutor already available, run `cargo test`, then `cargo run`. Look for the actual request ID and arguments, the matching result ID and `$100.00`, and the follow-up logical history containing the tool result. A missing tool, rejected arguments, repeated calls, or a limit exit is an outcome to record, not a reason to inject an answer.
2. Change only `SHARE_COUNT` to `100`, run again, and check for a genuine `$50.00` tool result. Restore `200`, then rebuild with `cargo build` so the executable matches the source.
3. Interrupt a run with Ctrl-C; expect exit 130 and no execution of an incomplete response. A local drop does not prove remote generation stopped.
4. Compare terminal output with `cargo run > /tmp/d1-run.txt`; also try `NO_COLOR= cargo run` and `TERM=dumb cargo run`. Check stderr separately with `cargo run 2> /tmp/d1-errors.txt`. Each command makes a new bounded local model run. Keep rehearsal captures local; do not commit them.

`--locked` in the five checks is a reproducibility guard, not a prerequisite for everyday use.

### Historical base evidence (not D1 results)

**Foundation checkpoint:** all five checks passed on Rust 1.95.0, with **24 tests passed, zero failed, zero ignored**, and no Clippy warnings. These cover exact calculator results/rejections/overflow/schema, offline provider construction, first-model selection, the public file/dotenv loader in an isolated process, and presentation/environment gating. The base has no seeder target or live-service tests.

The documented base launch also passed. Separate PTY/pipe probes passed 24 combinations across the base binary and shared presentation helpers: independently terminal/redirected stdout and stderr, ordinary color, empty `NO_COLOR`, and `TERM=dumb`. The binary also ran outside the repository without loading configuration or requiring services. The provider default-path test confirms this checkout's compile-time manifest root.

No agent/model requests, full inherited application migration, retrieval/compaction/trace-export validation, service startup/restart, or corpus/catalog operations were performed. Historical full-application counts are not base results. Live model integration and teaching quality remain unvalidated; compiling a seeder later will not itself create a catalog.

Preparation-package checks use `--manifest-path embedding-code/Cargo.toml`; do not default to `--all-features`. Use a separate `CARGO_TARGET_DIR` for each temporary package and verify its compile-time manifest root so temporary builds cannot replace the normal root executable.

Keep structural correctness separate from teaching quality. Citation identity does not prove semantic support; summaries are lossy; neither a tutor explanation nor a learner declaration proves mastery.

## SDK boundary and references

The official [oi-kit overview](https://goose-docs.ai/docs/oi-kit), [Hello World](https://goose-docs.ai/docs/oi-kit/hello-world), [providers guide](https://goose-docs.ai/docs/oi-kit/concepts/providers), and [crate reference](https://goose-docs.ai/docs/oi-kit/reference) distinguish direct provider use from the [agent state machine](https://goose-docs.ai/docs/oi-kit/concepts/state-machine). D1 uses the former; D2 will compare the latter. Supplying tool schemas lets a model request a tool; it does not execute one or enforce this application's budgets.

Check API semantics against **`oi-kit-provider-types` `0.1.0-alpha.15`**, not just newer guide examples:

- [`base.rs`](https://docs.rs/crate/oi-kit-provider-types/0.1.0-alpha.15/source/src/base.rs): `Provider::stream` yields a `MessageStream` of optional message and usage pairs or errors. Text may be partial; tool calls are emitted assembled. This is not permission to dispatch before successful stream completion.
- [`conversation.rs`](https://docs.rs/crate/oi-kit-provider-types/0.1.0-alpha.15/source/src/conversation.rs): `Conversation::push` assembles matching message IDs using SDK text/thinking block-coalescing and signature rules. `response_stream.rs` uses SDK assembly rather than flattening a response to text or processing only its first block.
- [`conversation/message.rs`](https://docs.rs/crate/oi-kit-provider-types/0.1.0-alpha.15/source/src/conversation/message.rs): typed content includes tool requests and correlated responses as well as text/thinking. Presentation must not dump these internal structures or reasoning.
- [`conversation/token_usage.rs`](https://docs.rs/crate/oi-kit-provider-types/0.1.0-alpha.15/source/src/conversation/token_usage.rs): usage fields are optional. D1 retains the latest snapshot per call, preserving unknown values; it does not add repeated streaming snapshots.

The pinned collector in `base.rs` replaces rather than sums usage snapshots. The [OpenAI decoder](https://docs.rs/crate/oi-kit-provider-types/0.1.0-alpha.15/source/src/formats/openai.rs) also matters for this local provider: EOF alone does not establish a completed turn. D1 therefore requires an explicit supported terminal finish status and rejects missing, unknown, or truncating statuses before dispatch. Some providers omit message IDs; the helper supplies one call-local fallback ID for those chunks so SDK assembly can merge them, without changing tool request IDs. It separately retains the output-limit flag from every chunk. Raw malformed-call diagnostics may contain arguments, so D1 returns a safe correlated parse-error description rather than dumping those diagnostics.

These source semantics support the helper, not an SDK-owned loop: tool validation, dispatch, correlation checks, execution bounds, cancellation ownership, and display policy remain application responsibilities. Current documentation does not authorize a dependency migration.

## Provenance

- **Source:** <https://github.com/thesteve0/gdk-sample-app-rust>
- **Source commit:** `4a282599efa3ad72c8b02af62c867e6d0bad13ce`
- **Upstream tree hash:** `ede32ad6acc1b4b13511aa14459ac0445b309f3e`
- **Original README:** [at the source commit](https://github.com/thesteve0/gdk-sample-app-rust/blob/4a282599efa3ad72c8b02af62c867e6d0bad13ce/README.md)
- **Pristine import:** annotated tag `upstream-4a28259`; do not modify it.

Development happens here. The original repository receives backports **from this repository** only. Keep `upstream` push-disabled; no upstream pushes during normal work.

## License

[Apache License 2.0](LICENSE).
