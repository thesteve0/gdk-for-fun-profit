# GDK for Fun and Profit

**gdk-for-fun-profit** is a demo-driven Rust talk about purpose-built agent harnesses: deterministic tools, explicit state, useful context, and application-enforced boundaries. The question is how that support can help smaller models deliver better results—not whether any model is universally superior.

The SDK is now **Open Intelligence Kit (oi-kit), formerly the Goose Development Kit (GDK)**. The repository name remains unchanged. This application uses Rust library components directly, not the Goose CLI.

The running example will be an **educational day-trading learning partner** with a deterministic maximum-planned-loss calculator. It does not execute trades or provide personalized financial recommendations.

## Current scope: foundation only

`base` contains shared support, not a complete tutor. The adapted full application remains available at `84264ee` on `main`; pristine historical source remains at `upstream-4a28259`. This branch remains foundation-only. The user has authorized an additive shared display-control rename and local commit on `base`; D1 runtime code stays on its own branch. Tags, pushes, additional branches, and further legacy copies remain outside this maintenance pass.

The foundation consists of:

- `src/lib.rs` and a thin `src/main.rs`, with shared `calculator`, `provider_setup`, and `display_control` modules and their child tests.
- The existing validated calculator rules: explicit checked exact-decimal arithmetic, an allowlisted tool adapter, argument validation, and its schema.
- Callable provider setup that loads dotenv/configuration, chooses the first configured model, and constructs a provider. **The binary does not call it.**
- Shared `display_control` palette and independent stdout/stderr terminal/plain-output gating. Tutor-specific `TerminalProse` rendering is deferred.

**The base binary takes no arguments, makes no model requests, starts no agent, and reads or writes no learner files. It requires no running infrastructure.** It does not offer a chooser, slash commands, retrieval, compaction, tracing, or evaluation.

## Build and run base

Run from the repository root. Install Git and Rust via rustup; [rust-toolchain.toml](rust-toolchain.toml) selects **Rust 1.95.0**, rustfmt, and Clippy. Native dependencies may also require a C/C++ toolchain, CMake, and pkg-config. Initial dependency downloads need network access; running base does not need a model server.

```sh
cargo build --locked
cargo run --locked --bin day-trader-tutor
```

The package and binary are `day-trader-tutor`; the library is `day_trader_tutor`.

The root dependencies and lockfile were refreshed for this foundation, rather than retaining inherited locked versions:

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

`Cargo.lock` fixes the tested resolution. Non-SDK manifest requirements remain semver ranges until review settles their exact pins. There is no direct `oi-kit-agent` dependency until D2; async/HTTP libraries may still be transitive SDK dependencies.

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

All `d1`–`d7` branches are **planned**, not created by foundation work. Create a layer only when its parent is ready. D1 and D2 are siblings: the comparison is an explicit loop versus a state machine for the same scenario, not an incremental feature addition. From D2 onward, each adjacent diff should introduce only its named layer.

| Owner | Contract |
|---|---|
| `base` | Exact-decimal money rules, allowlisted calculator/schema, argument validation, plain/terminal output boundaries, callable provider support. |
| D1 · `d1-loop` | Explicit loop handling all response blocks, tool-call/result correlation, bounded execution. |
| D2 · `d2-state-machine` | Same scenario through the state machine; cancellation, effects, and cleanup/Drop ordering. |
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

- `src/` — foundation library/binary, the three shared modules, and child tests. No later-layer scaffolding.
- `lessons/10-*/content/` through `lessons/14-*/content/` — retained teaching content needed by future runtime layers, not disposable documentation.
- `lessons/14-agent-evaluation/` — retained rubric, scenarios, seeder source, and dataset. Foundation removes only the seeder's manifest registration; it does not delete these assets.
- `presentation/start-infra.sh` and provider JSON — retained unchanged for later layers/reference.
- `embedding-code/` — separate preparation package and corpus/retrieval documentation.

Local `old/` is temporary reference only, excluded by `/old/` in `.git/info/exclude`, not `.gitignore`. Never commit or depend on it, create another legacy copy, or delete it without authorization. Use Git history for historical source.

## Optional infrastructure: future layers/reference only

**Skip this section for base.** These are unchanged inherited operational instructions, not evidence that the foundation implements or validates the full application. Start services only when deliberately working on a layer that needs them.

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

[custom_aa_llama_qwen3_6-35b.json](custom_aa_llama_qwen3_6-35b.json) retains the local endpoint `http://127.0.0.1:8080` and model `qwen3.6-35b-a3b`, without an API key requirement. The provider-support library selects the first model; **base does not load this file or offer a positional provider override**.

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

**Foundation checkpoint:** all five checks passed on Rust 1.95.0, with **24 tests passed, zero failed, zero ignored**, and no Clippy warnings. These cover exact calculator results/rejections/overflow/schema, offline provider construction, first-model selection, the public file/dotenv loader in an isolated process, and presentation/environment gating. The base has no seeder target or live-service tests.

The documented base launch also passed. Separate PTY/pipe probes passed 24 combinations across the base binary and shared presentation helpers: independently terminal/redirected stdout and stderr, ordinary color, empty `NO_COLOR`, and `TERM=dumb`. The binary also ran outside the repository without loading configuration or requiring services. The provider default-path test confirms this checkout's compile-time manifest root.

No agent/model requests, full inherited application migration, retrieval/compaction/trace-export validation, service startup/restart, or corpus/catalog operations were performed. Historical full-application counts are not base results. Live model integration and teaching quality remain unvalidated; compiling a seeder later will not itself create a catalog.

Preparation-package checks use `--manifest-path embedding-code/Cargo.toml`; do not default to `--all-features`. Use a separate `CARGO_TARGET_DIR` for each temporary package and verify its compile-time manifest root so temporary builds cannot replace the normal root executable.

Keep structural correctness separate from teaching quality. Citation identity does not prove semantic support; summaries are lossy; neither a tutor explanation nor a learner declaration proves mastery.

## SDK references

[oi-kit overview](https://goose-docs.ai/docs/oi-kit), [providers](https://goose-docs.ai/docs/oi-kit/concepts/providers), and [crate reference](https://goose-docs.ai/docs/oi-kit/reference) describe the components. Verify API details against the exact pinned SDK source as well; current documentation does not authorize a dependency migration.

## Provenance

- **Source:** <https://github.com/thesteve0/gdk-sample-app-rust>
- **Source commit:** `4a282599efa3ad72c8b02af62c867e6d0bad13ce`
- **Upstream tree hash:** `ede32ad6acc1b4b13511aa14459ac0445b309f3e`
- **Original README:** [at the source commit](https://github.com/thesteve0/gdk-sample-app-rust/blob/4a282599efa3ad72c8b02af62c867e6d0bad13ce/README.md)
- **Pristine import:** annotated tag `upstream-4a28259`; do not modify it.

Development happens here. The original repository receives backports **from this repository** only. Keep `upstream` push-disabled; no upstream pushes during normal work.

## License

[Apache License 2.0](LICENSE).
