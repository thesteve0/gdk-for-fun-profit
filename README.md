# GDK for Fun and Profit

**gdk-for-fun-profit** is a demo-driven Rust talk about purpose-built agent harnesses: deterministic tools, explicit state, useful context, and application-enforced boundaries. The question is how that support can help smaller models deliver better results—not whether any model is universally superior.

The SDK is now **Open Intelligence Kit (oi-kit), formerly the Goose Development Kit (GDK)**. The repository name remains unchanged. This application uses Rust library components directly, not the Goose CLI.

The running example will be an **educational day-trading learning partner** with a deterministic maximum-planned-loss calculator. It does not execute trades or provide personalized financial recommendations.

## Current scope: Demo 3 — domain-specific chat tutor

`d3-tutor` descends from reviewed D2 at `c47d4f3`. D2 started directly from `base` at `fa5e5c2`, not D1; the two remain sibling comparisons. The adapted full application remains available at `84264ee` on `main`; pristine historical source remains at `upstream-4a28259`.

**Build a teaching example, not a hardened application.** First-time reader comprehension is the primary acceptance criterion: work correctly, keep the normal flow clear, propagate ordinary errors, and omit unrequested behavior. Put demo-specific code under `src/dN/`, where N is the introducing demo. Later layers retain inherited code under its original introducing-demo path rather than copying or renumbering it. Shared calculator, provider setup, and display controls remain at the source root.

D3 is a standalone first step from reusable chat machinery to a domain-specific application: a day-trading tutor persona, behavioral guidance, conversation continuity, and an explicitly limited calculator capability. It establishes the baseline for later domain-specific layers. D3 supplies no educational reference material; reference knowledge will come with the later RAG demo. Behavioral instructions are not evidence that an answer is source-grounded.

### The tutor flow

Read [`src/d3/tutor.rs`](src/d3/tutor.rs) for the application flow and [`src/d3/chooser.rs`](src/d3/chooser.rs) for line input. There is one lesson: **Getting started in day trading**. Select `1`, or use `/quit` or EOF to exit. No raw-terminal or arrow-key interface is needed.

Selection creates an empty in-memory conversation and displays a local welcome asking about experience and learning goals. This prose is display-only: it is never sent to the model or stored in history. The first model request occurs only after a genuine, nonblank learner message. Blank lines and application controls do not trigger inference. The tutor follows the learner's questions rather than a required sequence or topic whitelist.

The application reads two concise Markdown files in `src/d3/` once per selection: [tutor contract](src/d3/tutor-contract.md) and [teaching guidance](src/d3/getting-started-guidance.md). They ground how the tutor behaves: scope, tone, pacing, uncertainty, and capability limits. They form system context, not learner messages, and must remain available relative to this package's manifest root. The educational reference-material file has been removed from D3; expected calculator answers and fabricated calls/results are never supplied to force success.

- `/finish` returns to the chooser. Selecting again starts a fresh conversation with no previous learner history.
- `/quit` and EOF exit from the input prompts. Blank conversation lines are ignored; invalid chooser input is reprompted.
- Only exact commands, after trimming surrounding whitespace, are controls. Other conversation text stays ordinary text.
- Commands are read between completed turns; they do not interrupt an active model request.

The only executable capability is the existing `maximum_planned_loss` calculator. Conceptual questions do not require calculation; numerical hypothetical planned-loss questions should use it, asking for missing inputs instead of inventing them. This is education, not trade execution or personalized financial advice. Planned loss does not guarantee realized loss: fees, slippage, gaps, and execution uncertainty matter. Prompt instructions guide the tutor but cannot guarantee that a model follows them.

D3 renders completed visible answers as simple prose, hiding common heading, paired asterisk-emphasis, and backtick delimiters. This is not a general Markdown/table renderer. The renderer leaves arithmetic and stored/provider text untouched and reuses `display_control` for terminal/plain styling. Accepted tool requests and results retain their matching IDs. Reasoning, configuration, schemas, repeated history previews, and usage reports are not printed.

### The inherited SDK ownership boundary

[`src/d2/state_machine.rs`](src/d2/state_machine.rs) still shows the composition first. D3 retains one mutex-protected conversation across learner turns; a new selection creates a new value, not a session manager. Each turn appends a user message and composes just two SDK steps:

1. `ToolOperation` handles pending calculator requests, preserving distinct request IDs in correlated results.
2. `InferenceRunner` receives/assembles the response and uses the updated conversation on the next inference.

`StateMachine::run` owns the entire inference/tool cycle and finalization. Effects update the conversation before the next pass reloads its snapshot. A completed assistant answer returns control to the D3 input loop. That loop accepts learner turns; it is not an application-written inference/tool loop.

**alpha.15 boundary:** inference can yield partial messages with an error and does not itself require successful finish evidence. Before applying any inference messages, the effect handler rejects errors, output-limit flags, or missing/unsuccessful completion evidence. The supplied backend uses OpenAI Chat Completions `stop`/`tool_calls`. The SDK's latest usage snapshot supplies that evidence; absent evidence is rejected, not assumed successful. This neither sets an output-token allocation nor adds recovery. The SDK owns assembly and deduplicates repeated tool-call IDs; this demo does not add a second receiver or repair malformed IDs.

The required cancellation token is not connected to custom handling. The required emitter has no event consumer: direct display uses accepted effects, not provisional stream events. Existing SDK/provider transport retries remain unchanged; the application adds none.

No application budgets, output allocations, timeouts, custom Ctrl-C/exit machinery, retries/recovery, telemetry, learner files, retrieval, compaction, tracing, evaluation, or future-demo scaffolding. There is no guaranteed termination if a provider hangs or a model keeps asking for tools. Conversation history can eventually exceed the provider's context capacity; ordinary errors propagate rather than triggering a recovery policy. Structural completion does not prove semantic correctness or model reliability.

## Build Demo 3

Run build checks from the repository root. [rust-toolchain.toml](rust-toolchain.toml) selects **Rust 1.95.0**, rustfmt, and Clippy. Native dependencies may require a C/C++ toolchain, CMake, and pkg-config. Initial dependency downloads need network access.

```sh
cargo build --locked
```

**Unlike base, the D3 binary loads the configured provider at launch and can make model requests after learner input. Selection and the display-only welcome do not request inference. Do not run it as build validation; live rehearsal and service operations require separate permission.**

The package and binary are `day-trader-tutor`; the library is `day_trader_tutor`.

The foundation established the locked versions below. D2 adds the agent crate and required trait/runtime/cancellation plumbing without refreshing existing resolutions:

| Direct dependency | Validated resolution |
|---|---|
| `oi-kit-agent` | `0.1.0-alpha.15` (exact manifest pin, `rustls-tls`) |
| `oi-kit-provider-types` | `0.1.0-alpha.15` (exact manifest pin) |
| `oi-kit-providers` | `0.1.0-alpha.15` (exact manifest pin, `rustls-tls`) |
| `rmcp` | `3.11.0`, compatible with the SDK's `3.9.0` semver requirement |
| `anyhow` | `1.0.104` |
| `async-trait` | `0.1.92` |
| `dotenvy` | `0.15.7` |
| `rust_decimal` | `1.43.0` |
| `serde` | `1.0.229` |
| `serde_json` | `1.0.154` |
| `tokio` | `1.54.1` |
| `tokio-util` | `0.7.20` |

`Cargo.lock` fixes the tested resolution. Non-SDK manifest requirements remain semver ranges until review settles their exact pins. D2 directly adds `oi-kit-agent`, `async-trait`, `tokio`, and `tokio-util`. Agent transitive dependencies do not imply that their optional application behavior is composed into this demo.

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

D1 exists on `d1-loop`; reviewed D2 is at `c47d4f3` on `d2-state-machine`. The first D3 patch on `d3-tutor` is under review; D4–D7 remain planned. Create a layer only when its parent is ready and branch creation is authorized. D1 and D2 are siblings: the comparison is an explicit loop versus a state machine for the same scenario, not an incremental feature addition. From D2 onward, each adjacent diff should introduce only its named layer.

| Owner | Contract |
|---|---|
| `base` | Exact-decimal money rules, allowlisted calculator/schema, argument validation, plain/terminal output boundaries, callable provider support. |
| D1 · `d1-loop` | Application-owned loop handling response blocks and correlated calculator results. |
| D2 · `d2-state-machine` | Same fixed scenario through SDK-owned inference/tools; in-memory effects and SDK ownership/cleanup boundaries. |
| D3 · `d3-tutor` | Tutor persona, chooser, interactive conversation, `/finish`, `/quit`, and tutor prose rendering. |
| D4 · `d4-memory` | Genuine-learner provenance, reading consent separate from explicit `/learned` writes, independent default-no approval for model-proposed notes. |
| D5 · `d5-rag` | Automatic retrieval and the `rag/` library layout; privacy and citation identity checks, not semantic proof. |
| D6 · `d6-compaction` | Context compaction, authoritative state versus lossy summaries; establish `learning/` before D7 when needed. |
| D7 · `d7-tracing` | Tracing/evaluation isolation and restoration of the dataset seeder's manifest registration. |

Historical lesson sources are guides, not drop-in implementations. In particular, D1 uses Lesson 06 as a guide while retaining validated fixes from `84264ee`. [AGENTS.md](AGENTS.md) records source paths and branch discipline.

### Commands return with their owning layers

There are **no slash commands in base**. Preserve these names and behavior when their owners are implemented:

| Owner | Command | Behavior |
|---|---|---|
| D3 | `/finish` | Return to the chooser; a new selection creates a fresh session. |
| D3 | `/quit` | Exit; EOF also exits. |
| D4 | `/learned <concept>` | Explicitly declare local completion, not mastery. Apply validation, duplicate, capacity, and storage checks before appending; request context maintenance, which may no-op. |

Consent permits saved notes to be **read into tutor context**. An explicit `/learned` declaration authorizes its own append even if reading consent was declined; it does not authorize reloading that record into context. Model-proposed notes require separate, default-no local approval. Do not add commands from stale historical prose.

## Repository layout and retained material

- `src/` — shared foundation library and child tests, inherited SDK integration under `src/d2/`, D3 tutor/chooser under `src/d3/`, and minimal async main wiring. No later-layer scaffolding.
- `src/d3/*.md` — D3 tutor contract and behavioral teaching guidance, adapted from Lesson 10; no educational reference-material file. `lessons/11-*/content/` through `lessons/14-*/content/` remain retained for future layers, not disposable documentation.
- `lessons/14-agent-evaluation/` — retained rubric, scenarios, seeder source, and dataset. Foundation removes only the seeder's manifest registration; it does not delete these assets.
- `presentation/start-infra.sh` and provider JSON — retained unchanged for later layers/reference.
- `embedding-code/` — separate preparation package and corpus/retrieval documentation.

Local `old/` is temporary reference only, excluded by `/old/` in `.git/info/exclude`, not `.gitignore`. Never commit or depend on it, create another legacy copy, or delete it without authorization. Use Git history for historical source.

## Infrastructure reference: not permission to operate services

**Skip this section for base.** D2/D3 would need only the configured tutor for a separately authorized live rehearsal. The remaining services belong to later layers/reference. These inherited operational instructions do not authorize starting, stopping, probing, or changing any service.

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

[custom_aa_llama_qwen3_6-35b.json](custom_aa_llama_qwen3_6-35b.json) retains the local endpoint `http://127.0.0.1:8080` and model `qwen3.6-35b-a3b`, without an API key requirement. The provider-support library selects the first model. D3 main retains that existing loader and default path, with no provider-path CLI option. **Base does not load this file.**

If a future caller needs environment configuration, copy [.env.example](.env.example) to `.env` without overwriting an existing file, then edit it. Never commit `.env` or credentials. Provider definitions are trusted configuration; review their endpoints before use.

Inherited retrieval settings such as `RETRIEVAL_DATABASE_URL`, `HARRIER_URL`, and `TUTOR_URL` belong to later layers/reference, not base startup. Their model, tokenizer, embedding-profile, and read-only database checks must return with retrieval. The inherited plaintext local reader default is not production credential storage; never reproduce it in logs, diagnostics, or traces.

## Corpus, learner data, and evaluation privacy

The inherited infrastructure uses a preloaded corpus; normal startup does not require ingesting private books. For authorized corpus work, see [embedding-code/README.md](embedding-code/README.md) and [embedding-code/RETRIEVAL.md](embedding-code/RETRIEVAL.md). Their historical workshop references and preparation-runtime profile are not base features or proof of later runtime compatibility.

Verify access and redistribution rights before using or sharing books, excerpts, or corpus images. Learner records, diagnostics, and traces can also contain private material. Ignore rules are not access controls. Never commit these artifacts, credentials, or `.env`.

When learner storage and evaluation return, use fresh `EVALUATION_STORAGE` names for each rehearsal: inherited storage isolates both notes and overwritten diagnostics under `.evaluation/sessions/<name>/`. Reusing a name reuses its record and replaces its diagnostics. Never test against real learner state. Later runtime layers also need their retained content available; a standalone copied binary is not necessarily a complete installation.

## Validation

Run all five checks from the root:

```sh
cargo fmt --check
cargo check --locked --all-targets
cargo clippy --locked --all-targets
cargo test --locked --all-targets
cargo build --locked
```

**D3 current checkpoint (offline):** all five root checks above passed on Rust 1.95.0, with **34 tests passed, zero failed, zero ignored**, and no Clippy warnings. These comprise 24 foundation tests, five D2 boundary tests, and five D3 input/context/prose tests. The updated request-preparer test checks that fresh history starts with the first genuine learner message. The context test compares the loaded system text with exactly the tutor contract and teaching guidance, excluding the display-only welcome, reference material, and worked calculator answers. SDK batch rejection, tool-result correlation, and history/reset tests still pass. Validation built the binary but did not launch it or perform live model calls, service operations, learner-file operations, or corpus/catalog/trace operations. The manifest and lockfile are unchanged from D2. These focused offline checks are not a complete interactive inference-cycle rehearsal, live integration evidence, or teaching-quality evidence.

**D2 first-patch checkpoint (offline):** all five checks above passed on Rust 1.95.0, with **27 tests passed, zero failed, zero ignored**, and no Clippy warnings. This includes the 24 foundation tests plus three D2 tests covering fresh session snapshots and SDK tool-result correlation for two distinct IDs, whole-batch rejection before requests become executable, and final text extraction without reasoning/prior-turn text. These are focused adapter tests, not a complete inference-cycle rehearsal or live-model evidence. The binary was built but not launched; no model calls, service operations, learner-file operations, or corpus/catalog/trace operations were performed. Existing locked package versions were preserved.

**Historical foundation checkpoint:** all five checks passed on Rust 1.95.0, with **24 tests passed, zero failed, zero ignored**, and no Clippy warnings. These cover exact calculator results/rejections/overflow/schema, offline provider construction, first-model selection, the public file/dotenv loader in an isolated process, and presentation/environment gating. The base has no seeder target or live-service tests.

The documented base launch also passed. Separate PTY/pipe probes passed 24 combinations across the base binary and shared presentation helpers: independently terminal/redirected stdout and stderr, ordinary color, empty `NO_COLOR`, and `TERM=dumb`. The binary also ran outside the repository without loading configuration or requiring services. The provider default-path test confirms this checkout's compile-time manifest root.

That foundation checkpoint included no agent/model requests, full inherited application migration, retrieval/compaction/trace-export validation, service startup/restart, or corpus/catalog operations. Historical full-application counts are not base results. Live model integration and teaching quality remain unvalidated; compiling a seeder later will not itself create a catalog.

Preparation-package checks use `--manifest-path embedding-code/Cargo.toml`; do not default to `--all-features`. Use a separate `CARGO_TARGET_DIR` for each temporary package and verify its compile-time manifest root so temporary builds cannot replace the normal root executable.

Keep structural correctness separate from teaching quality. Citation identity does not prove semantic support; summaries are lossy; neither a tutor explanation nor a learner declaration proves mastery.

## SDK references

[oi-kit overview](https://goose-docs.ai/docs/oi-kit), [providers](https://goose-docs.ai/docs/oi-kit/concepts/providers), and [crate reference](https://goose-docs.ai/docs/oi-kit/reference) describe the components. D2 composition and runtime boundaries were checked against the official [state-machine concepts](https://goose-docs.ai/docs/oi-kit/concepts/state-machine), [operations](https://goose-docs.ai/docs/oi-kit/concepts/operations), and [Hello World](https://goose-docs.ai/docs/oi-kit/hello-world), plus the exact [alpha.15 agent source](https://docs.rs/crate/oi-kit-agent/0.1.0-alpha.15/source/src/). Verify API details against the exact pinned SDK source as well; current documentation does not authorize a dependency migration.

## Provenance

- **Source:** <https://github.com/thesteve0/gdk-sample-app-rust>
- **Source commit:** `4a282599efa3ad72c8b02af62c867e6d0bad13ce`
- **Upstream tree hash:** `ede32ad6acc1b4b13511aa14459ac0445b309f3e`
- **Original README:** [at the source commit](https://github.com/thesteve0/gdk-sample-app-rust/blob/4a282599efa3ad72c8b02af62c867e6d0bad13ce/README.md)
- **Pristine import:** annotated tag `upstream-4a28259`; do not modify it.

Development happens here. The original repository receives backports **from this repository** only. Keep `upstream` push-disabled; no upstream pushes during normal work.

## License

[Apache License 2.0](LICENSE).
