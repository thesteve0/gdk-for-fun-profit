# GDK for Fun and Profit

A demo-driven talk about building custom agentic applications in Rust with the **Goose Development Kit (GDK)**. The central idea: give a smaller model a purpose-built harness—deterministic tools, explicit state, useful context, and application-enforced boundaries—instead of relying on a huge frontier model to do everything.

The running example is a **day-trading learning partner** with a maximum-planned-loss calculator, custom compaction, RAG supplementation, and tracing. It is educational software: it does not place, modify, or cancel trades.

The application uses the native Rust `goose-providers` and `goose-agent` crates directly; it is not a wrapper around the Goose CLI. 

## Provenance

- **Source:** <https://github.com/thesteve0/gdk-sample-app-rust>
- **Source commit:** `4a282599efa3ad72c8b02af62c867e6d0bad13ce`
- **Upstream tree hash:** `ede32ad6acc1b4b13511aa14459ac0445b309f3e`
- **Original README:** [read it at the source commit](https://github.com/thesteve0/gdk-sample-app-rust/blob/4a282599efa3ad72c8b02af62c867e6d0bad13ce/README.md)
- **Pristine import:** annotated tag `upstream-4a28259` preserves the imported tree before adaptation.

Development happens here. The original repository will only receive backports **from this repository**, not serve as an ongoing source of incoming changes.

## Planned demos

| Demo | Branch | Focus | Status |
|---|---|---|---|
| 1 | `d1-loop` | A minimal agentic loop with predetermined turns and a calculator tool call | Planned |
| 2 | `d2-state-machine` | The comparable interaction using the GDK state machine | Planned |
| 3 | `d3-tutor` | Tutor persona, topic chooser, and interactive conversation | Planned |
| 4 | `d4-memory` | Learner memory with explicit consent and approval boundaries | Planned |
| 5 | `d5-rag` | Specialized retrieval over educational material | Planned |
| 6 | `d6-compaction` | Context compaction in a continuing conversation | Planned |
| 7 | `d7-tracing` | Agentic tracing and evaluation: OpenTelemetry → MLflow | Planned |

**Demo 1 versus Demo 2 is the main comparison.** They are sibling branches from a shared `base`, not successive feature additions. From Demo 2 onward, each branch adds one feature to the preceding layer. The existing slash commands are preserved as their supporting features become available.

The root currently retains the imported full application from upstream Lesson 14. The `base` and demo branches have not been constructed; the demo statuses above do not describe missing features in that inherited application. Branch and seed rules are in [AGENTS.md](AGENTS.md).

## Repository layout

- `src/` — active Rust application, including the same-package `rag` and `learning` library modules and child tests.
- `lessons/10-*/content/` through `lessons/14-*/content/` — retained runtime teaching content. These are application inputs, not just archived workshop notes. They will eventually be integrated into the main code base and deleted.
- `lessons/14-agent-evaluation/` — also retains the rubric/scenarios read by telemetry and the manifest-registered dataset seeder with its JSON input. This will also eventually be integrated into the main code base and deleted.
- `presentation/start-infra.sh` — existing model, database, and MLflow startup script. It starts all the services needed throughout the demos. 
- `embedding-code/` — separate Rust package and supporting scripts for corpus preparation, embeddings, and retrieval inspection.
- `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml` — pinned build foundation.

Archived workshop material is temporarily kept in local `old/`, excluded through `.git/info/exclude`. It is not part of this repository's committed setup and may be deleted later. Historical source seeds remain available from `upstream-4a28259`.

## Setup

The infrastructure and model choices remain unchanged from the original repository. Run commands from the repository root.

### 1. Build prerequisites

Use Linux, Git, and Rust via rustup. [rust-toolchain.toml](rust-toolchain.toml) selects **Rust 1.94.1**, rustfmt, and Clippy. Native dependencies may also require a C/C++ toolchain, CMake, and pkg-config.

For the supplied infrastructure, install **Bash, curl, GNU coreutils, Podman, and the `llama` and `llama-server` commands**. The model commands use GPU offloading; sufficient compatible hardware, memory, and disk space are required. Initial model/image downloads require network access and any necessary registry access. This adaptation does not change the original model sizing or GPU flags.

```sh
cargo build --locked
```

Keep the dependency versions unchanged. In particular, `goose-agent` and `goose-providers` remain pinned to **`0.1.0-alpha.11`**; `Cargo.lock` records the dependency resolution.

### 2. Provider and environment

The bundled [custom_aa_llama_qwen3_6-35b.json](custom_aa_llama_qwen3_6-35b.json) selects the local tutor at `http://127.0.0.1:8080`, model `qwen3.6-35b-a3b`. It requires no API key. The application uses the first model declared in the selected provider JSON and accepts an optional positional provider-file override.

If environment configuration is needed, copy [.env.example](.env.example) to `.env` **without overwriting an existing file**, then edit it. The application loads `.env` using `dotenvy` before constructing the provider. Never commit API keys or `.env`.

The inherited retrieval setup supplies local defaults. `RETRIEVAL_DATABASE_URL`, `HARRIER_URL`, and `TUTOR_URL` can override them. Keep the tutor URL aligned with the selected provider; model, tokenizer, embedding-profile, and read-only database checks still apply. The supplied local reader credential is intentionally plaintext in the inherited source/binary, not secure production credential storage; do not reproduce it in logs or traces.

### 3. Start the existing infrastructure

```sh
presentation/start-infra.sh
presentation/start-infra.sh status
```

| Service | Local endpoint | Supplied configuration |
|---|---|---|
| Tutor | `http://127.0.0.1:8080` | `llama serve`, Qwen3.6-35B-A3B, `UD-Q6_K_XL` quantization |
| Embeddings | `http://127.0.0.1:9999` | `llama-server`, Harrier OSS v1 0.6B, last-token pooling |
| PostgreSQL/pgvector | `127.0.0.1:55432` | Preloaded image with 511 passages in each prepared collection |
| MLflow | `http://127.0.0.1:5000` | Digest-pinned MLflow v3.17.1 image, persistent named volume |

The script defaults to Podman; `CONTAINER_ENGINE` can select another compatible engine. It skips healthy services and leaves existing listeners untouched; a successful health probe alone does not establish model or corpus compatibility. The application performs additional checks.

**Network warning:** the unchanged Harrier startup command binds to `0.0.0.0`, even though clients use loopback. Do not treat it as loopback-only or expose it to an untrusted network.

Useful commands:

```sh
presentation/start-infra.sh logs tutor   # also: harrier, postgres, mlflow
presentation/start-infra.sh stop
```

Model logs and PID files default to `/tmp/gdk-presentation-infra/`. Stopping removes the disposable PostgreSQL container; the next start recreates its original baked-in corpus, not any changes made inside the removed container. MLflow traces persist in the `gdk-dev-mlflow` volume. `restart` is also supported, but stops services before starting them again.

### 4. Run the inherited application

Use a fresh simple storage name instead of `review-01` for each independent rehearsal:

```sh
umask 077
EVALUATION_STORAGE=review-01 cargo run --locked --bin gdk-hello
```

To supply another compatible provider configuration:

```sh
EVALUATION_STORAGE=review-02 cargo run --locked --bin gdk-hello -- path/to/provider.json
```

The chooser supports arrows/Enter, with a numbered fallback for redirected input, `NO_COLOR`, or `TERM=dumb`. Reselecting starts a fresh Session.

`EVALUATION_STORAGE` isolates both `learner-record.md` and `session-output.md` under `.evaluation/sessions/<name>/`. Diagnostics are overwritten at launch; reusing a name reuses its record and replaces its diagnostics. Without this variable, those files live at the repository root.

Tracing is enabled automatically in the current application, defaulting to `http://127.0.0.1:5000/v1/traces` and MLflow experiment `0` (Default). `MLFLOW_EXPERIMENT_ID` selects an existing numeric experiment; endpoint overrides include `MLFLOW_TRACKING_URI`. Inspect traces in the MLflow UI. Starting the tutor does not seed an evaluation catalog or establish evaluation results.

Keep the source checkout and retained content files available: runtime paths are tied to the Cargo manifest directory, and telemetry hashes local source/content files. Copying the executable alone is not a complete installation.

## Slash commands

These are the commands implemented by the inherited application; keep their names and behavior unchanged during adaptation.

| Command | Behavior |
|---|---|
| `/finish` | Return to the chooser. A new selection creates a fresh Session. |
| `/quit` | Exit the application. EOF also exits. |
| `/learned <concept>` | Make a local completion declaration—not a mastery assessment. Subject to validation, duplicate, capacity, and storage checks, append it to the learner record and request context maintenance, which may no-op. |

Consent controls whether saved notes are **read into tutor context**. An explicit `/learned` declaration authorizes its own append even when that reading consent was declined; the record is not reloaded into context in that case. Model-proposed notes still require separate, default-no local approval. Blank replies are ignored. There is no implemented `/help`, `/compact`, `/activity`, `/sources`, or `/checks` command.

## Corpus preparation and privacy

The normal demo startup uses the preloaded database image; it does not require rerunning ingestion or embedding private books. For deliberate corpus work, [embedding-code/README.md](embedding-code/README.md) documents PDF extraction/chunking, and [embedding-code/RETRIEVAL.md](embedding-code/RETRIEVAL.md) documents embedding/loading/query tools. They retain historical workshop context, and some lesson-document links now refer to archived material. Their stricter preparation-runtime profile is distinct from the tutor's current compatibility checks.

Books, generated artifacts, learner notes, diagnostics, and traces may contain private or copyrighted material. Verify access and redistribution rights before using or sharing the corpus/image. Ignore rules are not access controls. Do not commit credentials, records, excerpts, or trace data.

## Build and test

```sh
cargo fmt --check
cargo check --locked --all-targets
cargo clippy --locked --all-targets
cargo test --locked --all-targets
cargo build --locked
```

The restored foundation passes build/all-target check and **193 tests** (186 application tests and seven seeder tests); three real-service tests remain ignored in the normal run. This is not fresh live tutor, retrieval, compaction, or trace-export validation. Compiling/testing the seeder does not create a catalog.

Keep structural test results separate from teaching quality and model reliability. Citation-ID checks do not prove semantic support, summaries are lossy, and neither a tutor explanation nor a learner declaration proves understanding. The inherited prompts and evaluation materials retain known limitations; do not silently treat them as a newly validated demo baseline.

## License

[Apache License 2.0](LICENSE).