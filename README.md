# GDK for Fun and Profit

**gdk-for-fun-profit** is a demo-driven Rust talk about purpose-built agent harnesses: deterministic tools, explicit state, useful context, and application-enforced boundaries. The question is how that support can help smaller models deliver better results—not whether any model is universally superior.

The SDK is now **Open Intelligence Kit (oi-kit), formerly the Goose Development Kit (GDK)**. The repository name remains unchanged. This application uses Rust library components directly, not the Goose CLI.

The running example will be an **educational day-trading learning partner** with a deterministic maximum-planned-loss calculator. It does not execute trades or provide personalized financial recommendations.

## Completed Demo 5 — automatic reference retrieval

**D5 is complete at `8ad3e97` on `d5-rag`.** The user reports that everything is working correctly and has committed and pushed the branch. Local `d5-rag` and stored `origin/d5-rag` matched that commit without fetching; its parent is the completed D4 tip `4eaf052`. This is user-reported successful operation and acceptance, separate from the recorded offline checks below; no additional agent-run rehearsal or test coverage is claimed. Local `d4-memory` and stored `origin/d4-memory` matched that tip without fetching. D4 is user-confirmed complete, including memory, compaction, and the purple approximate-context footer; its final chain is `4eaf052` → `f527d8f` → completed D3 `88f1603` → reviewed D2 `c47d4f3` → `base` `fa5e5c2`. D1 and D2 remain sibling comparisons. The adapted full application remains at `84264ee` on `main`; pristine historical source remains at `upstream-4a28259`.

**Build a teaching example, not a hardened application.** First-time reader comprehension is the primary acceptance criterion: work correctly, keep the normal flow clear, propagate ordinary errors, and omit unrequested behavior. Put demo-specific code under `src/dN/`, where N is the introducing demo. Later layers retain inherited code under its original introducing-demo path rather than copying or renumbering it. Shared calculator, provider setup, and display controls remain at the source root.

D3 established the tutor persona, behavioral guidance, conversation continuity, and limited calculator capability. D4 added consent-based reading, explicit saving, genuine-learner provenance, and command-driven discussion compaction. D5 adds automatic retrieval of educational references before each genuine learner turn; behavioral instructions remain distinct from factual reference data.

The completed D5 layer contains reusable retrieval/citation code under `src/rag/`, binary orchestration under `src/d5/`, narrow integration in the inherited tutor and its contract, and root `.env` configuration support. D2/D4 production algorithms remain unchanged. **Next is D6 tracing/evaluation, planned on `d6-tracing` from the final clean D5 tip.** The standalone compaction demo was removed because D4 already owns compaction. No next-demo branch, implementation, service operation, live call, catalog mutation, or trace export is authorized by this completion update; these documentation changes remain unstaged and uncommitted.

### The tutor flow

Read [`src/d3/tutor.rs`](src/d3/tutor.rs) for the application flow and [`src/d3/chooser.rs`](src/d3/chooser.rs) for ordinary line input. The topic remains **Getting started in day trading**. The chooser offers two conversations: `1` without saved learnings, or `2` with saved learnings. Choosing `2` is explicit read consent, once per selection; a missing or empty record produces a short notice and starts fresh. Choosing `1` does not read saved learnings into context.

Both choices start with empty conversation history and a local welcome asking about experience and goals. The welcome is display-only, never a model message or history entry. No model request occurs before genuine nonblank learner input; `/learned` can request a summary only after discussion. Blank input and other controls do not request inference. The tutor follows learner questions, not a required curriculum or topic whitelist.

The application reads the [tutor contract](src/d3/tutor-contract.md) and [teaching guidance](src/d3/getting-started-guidance.md) once per selection from `src/d3/`, relative to the package's manifest root. They remain behavioral system instructions, including through compaction. D3's educational reference-material file remains removed; expected calculator answers and fabricated calls/results are never injected.

- `/finish` clears the selection's context and returns to the chooser without saving anything new.
- `/quit` and EOF exit without saving anything new. Invalid chooser input is reprompted.
- Controls are exact trimmed commands, with the documented optional arguments for `/learned`. Unrecognized input beginning with `/` or `\` after trimming is rejected locally with a warning: no model request, history/provenance entry, or save. Commands are not autocorrected; other text remains ordinary learner input.
- Commands are read between turns, not during an active model request. There is no raw-terminal, arrow-key, or custom Ctrl-C interface.

The existing `maximum_planned_loss` calculator remains the only calculation capability; the added proposal tool is pure and cannot persist data. Conceptual questions need no calculation. Hypothetical planned-loss calculations use validated inputs, asking for missing values rather than inventing them. There is no trade execution or personalized financial recommendation. Planned loss does not guarantee realized loss: fees, slippage, gaps, and execution uncertainty matter.

Completed visible answers use D3's small heading/emphasis/backtick prose formatter and `display_control`, not a general Markdown framework. Arithmetic and raw stored/provider text remain unchanged. Accepted tool requests/results retain matching IDs; reasoning, configuration, schemas, repeated history previews, and usage reports are not printed.

Each tutor reply ends with a purple `Approx. context: ~1250 tokens`-style footer, including the display-only welcome and the `/learned` follow-ups. It estimates current context after the reply: behavioral instructions, loaded learnings or the current summary, agent-visible history (including tool traffic), tool definitions, and in D5 the actual reference prompt. The simple heuristic divides the character count of a JSON representation by four, rounding up; it is not a model-specific tokenizer, exact wire accounting, or provider-reported usage. Separate learner-provenance storage, the metadata-only citation registry, and local display text (including terminal source footnotes) are excluded. The footer is never added to history, saved learnings, or model requests. It honors the existing plain-output rules for redirected output, `NO_COLOR`, and `TERM=dumb`; compaction and clearing are reflected immediately, with instructions and tools still counted.

### Saving and continuing a discussion

[`src/d4/command.rs`](src/d4/command.rs) defines `/learned [concept]`, equivalent to `/learned continue [concept]`; the concept is optional. **Only `/learned` writes new learnings.** After discussion, it requests a summary and appends a Markdown entry:

- **Continue:** after a successful append, replace current history and saved context with the new summary while retaining behavioral instructions. The local prompt is exactly “How should we explore this topic further?” This works even after choice `1`; it does not reload saved records.
- **Done:** `/learned done [concept]` appends, then clears discussion history, saved context, original-learner provenance, and pending approvals. It displays the approved local follow-up and stays in the same learner loop, not the chooser. To reload saved learnings, use `/finish` and choose `2`.

A duplicate entry leaves the discussion unchanged. No context is cleared before saving succeeds. Neither `/finish` nor exit implicitly saves.

[`src/d4/proposal.rs`](src/d4/proposal.rs) defines a pure, strict-schema proposal with category, note, and an exact quotation from genuine learner input, including the first reply in the current selection. After the tutor answer, each proposal receives independent default-no local approval: only `y` or `yes` (case-insensitive) queues it for a later `/learned`. Approval itself never saves. Original learner statements remain outside model context across continue-compaction to validate provenance; done or a new selection clears them.

[`src/d4/compaction.rs`](src/d4/compaction.rs) filters summary input to genuine learner messages and visible tutor prose, with prior context and approved notes labeled separately as data. Raw tool traffic, thinking, and application-generated input are not learner testimony. Summary generation uses an isolated SDK run with no tools and the same whole-batch completion validation. Its strict result requires summary text and exact source quotations validated against original learner statements. Summaries are lossy; quotation matching establishes provenance, not the accuracy of generated prose.

[`src/d4/memory.rs`](src/d4/memory.rs) appends to the ignored root `learner-record.md`. Reading saved learnings into model context requires choice `2`; local storage inspection for validation and duplicate detection during an explicit append is separate and never reloads that record into context. Appends preserve existing text and permissions, create a private new file on Unix, and reject symlinks, nonregular files, and invalid UTF-8. Small Markdown comment markers delimit complete entries for exact duplicate detection, not concept-name matching. Removing an entry's markers by hand removes its duplicate identity. Ordinary errors propagate. There are no record-size, field-length, or provenance-ledger caps, and no promise that model context remains finite.

### Automatic references

The normal flow is **learner input → retrieve references → SDK tutor turn → validate numbered citations → display answer and source footnotes**. Reusable search and citation identity belong in `src/rag/{mod,retrieval,citations}.rs` with child tests; `src/d5/mod.rs` and child tests own binary orchestration. Small integration in `src/d3/tutor.rs` and a narrow tutor-contract edit retain the two-option chooser, empty initial history, display-only welcome, calculator, and D4 saving behavior. Retrieval is not a model-callable tool or a new command.

- Search once per genuine, nonblank, noncommand learner input. The embedding query is exactly the trimmed current input plus Harrier's fixed query instruction. Never send conversation history, saved learnings, original-learner provenance, or approved notes to the embedding service. Initialize clients/configuration lazily per search, not at startup, on controls, or for `/learned` summary requests.
- Keep PostgreSQL/pgvector and the existing active collection `harrier-llamacpp-test-511-v1`, with its matching 1024-dimensional embedding profile. Harrier defaults to local port `9999`; database address/name/role defaults match the startup container, with authentication supplied by the ignored root `.env`. Parameterized SQL orders by cosine distance using `<=>` and `text::halfvec(1024)`, takes the nearest three, then selects up to three with similarity at least `0.55`. Similarity is a selection heuristic, not confidence in an answer.
- Check basic metadata, tokenizer/profile compatibility, preflight, and returned vectors at search time. Do not require build equality, launch a hash process, or add provenance/privilege audits. Direct HTTP uses no proxies, redirects, or retries; failures propagate as ordinary errors. No new guards, caps, timeouts, budgets, or recovery framework.
- Supply reference passages as separately labeled JSON data, distinct from saved context and learner speech. Replace this reference prompt each turn; never put it into raw conversation history, summary input, learner provenance, or persistence. Visible tutor prose may quote or use source knowledge and can be summarized by an explicit `/learned`: this is not a promise that derived source knowledge never reaches memory.
- Display citations as `[1]`, `[2]`, … with filename/PDF-page footnotes. The same internal chunk ID retains its number within a selection. Keep the metadata-only prior citation map through continue-compaction and label older references as earlier-turn sources. Clear active evidence only after a successful continue save; done or a new selection resets numbering and the map. A duplicate save leaves state unchanged. Citation-like numbers loaded from saved memory do not register sources.
- Reject unknown or malformed numbered citations with an ordinary error **before displaying the final answer**, without retry. Identity checks do not prove semantic support; there is no `source:none` convention, every-passage citation enforcement, or semantic-evaluation framework. The existing purple/plain footer counts the actual reference prompt, not the metadata registry or rendered footnotes.

### The inherited SDK ownership boundary

[`src/d2/state_machine.rs`](src/d2/state_machine.rs) still shows the composition first. D4 retains one mutex-protected conversation across learner turns, with original learner statements tracked separately for provenance; a new selection creates a new value, not a session manager. Each turn appends a user message and composes just two SDK steps:

1. `ToolOperation` handles pending calculator and pure proposal requests, preserving distinct request IDs in correlated results.
2. `InferenceRunner` receives/assembles the response and uses the updated conversation on the next inference.

`StateMachine::run` owns the entire inference/tool cycle and finalization. Effects update the conversation before the next pass reloads its snapshot. A completed assistant answer returns control to the D3 input loop. That loop accepts learner turns; it is not an application-written inference/tool loop.

**alpha.15 boundary:** inference can yield partial messages with an error and does not itself require successful finish evidence. Before applying any inference messages, the effect handler rejects errors, output-limit flags, or missing/unsuccessful completion evidence. The supplied backend uses OpenAI Chat Completions `stop`/`tool_calls`. The SDK's latest usage snapshot supplies that evidence; absent evidence is rejected, not assumed successful. This neither sets an output-token allocation nor adds recovery. The SDK owns assembly and deduplicates repeated tool-call IDs; this demo does not add a second receiver or repair malformed IDs.

The required cancellation token is not connected to custom handling. The required emitter has no event consumer: direct display uses accepted effects, not provisional stream events. Existing SDK/provider transport retries remain unchanged; the application adds none.

Beyond the approved D5 retrieval layer, there are no application budgets, output allocations, timeouts, custom Ctrl-C/exit machinery, retries/recovery, telemetry, tracing, evaluation runtime, or future-demo frameworks. There is no guaranteed termination if a provider hangs or a model keeps asking for tools. Conversation history can eventually exceed the provider's context capacity; ordinary errors propagate rather than triggering a recovery policy. Structural completion does not prove semantic correctness or model reliability.

## Build Demo 5

Run build checks from the repository root. [rust-toolchain.toml](rust-toolchain.toml) selects **Rust 1.95.0**, rustfmt, and Clippy. Native dependencies may require a C/C++ toolchain, CMake, and pkg-config. Initial dependency downloads need network access.

```sh
cargo build --locked
```

**Unlike base, the tutor binary loads the configured provider at launch and can make model requests after learner input. D5 also retrieves references on genuine learner turns; selection and the display-only welcome initiate neither retrieval nor inference. Do not run it as build validation; live rehearsal and service operations require separate permission.**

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

`Cargo.lock` fixes the tested resolution. Non-SDK manifest requirements remain semver ranges until review settles their exact pins. D2 directly added `oi-kit-agent`, `async-trait`, `tokio`, and `tokio-util`; D4 changed neither dependencies nor pins. Agent transitive dependencies do not imply that their optional application behavior is composed into this demo.

D5 adds: direct `reqwest` at the existing locked `0.13.5` resolution with `json` and default features disabled, plus direct `tokio-postgres` `0.7.18` with `with-serde_json-1`. The Rust driver choice does not change the PostgreSQL/pgvector server. Preserve SDK pins and unrelated locked resolutions; add only required transitive dependencies.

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
                                └── d6-tracing (planned)
```

D1 exists on `d1-loop`; reviewed D2 is at `c47d4f3` on `d2-state-machine`. **D3 is complete** at `88f1603` on `d3-tutor`, including a user-reported manual rehearsal. **D4 is complete at `4eaf052` on `d4-memory`, as confirmed by the user**. **D5 is complete at `8ad3e97` on `d5-rag`, with user-reported successful operation and a committed/pushed branch**, directly from that verified D4 tip. **D6 is the planned tracing/evaluation layer (`d6-tracing`).** Removing the standalone compaction demo renumbers the former D7 to D6; compaction remains in D4. Historical lesson directory numbers do not change. Create a layer only when its parent is ready and branch creation is authorized. D1 and D2 are siblings: the comparison is an explicit loop versus a state machine for the same scenario, not an incremental feature addition. From D2 onward, each adjacent diff should introduce only its named layer.

| Owner | Contract |
|---|---|
| `base` | Exact-decimal money rules, allowlisted calculator/schema, argument validation, plain/terminal output boundaries, callable provider support. |
| D1 · `d1-loop` | Application-owned loop handling response blocks and correlated calculator results. |
| D2 · `d2-state-machine` | Same fixed scenario through SDK-owned inference/tools; in-memory effects and SDK ownership/cleanup boundaries. |
| D3 · `d3-tutor` | Tutor persona, chooser, interactive conversation, `/finish`, `/quit`, and tutor prose rendering. |
| D4 · `d4-memory` | Learner memory and discussion compaction; consent-based reading, explicit `/learned` saving, provenance, independent default-no proposal approval. |
| D5 · `d5-rag` | Automatic retrieval and the `rag/` library layout; privacy and citation identity checks, not semantic proof. |
| D6 · `d6-tracing` (planned) | Tracing/evaluation isolation and restoration of the dataset seeder's manifest registration. |

Historical lesson sources are guides, not drop-in implementations. In particular, D1 uses Lesson 06 as a guide while retaining validated fixes from `84264ee`. [AGENTS.md](AGENTS.md) records source paths and branch discipline.

### Next: Demo 6 — tracing/evaluation (planning only)

Plan `d6-tracing` directly from the **then-current clean completed `d5-rag` tip**; `8ad3e97` is the verified implementation checkpoint, not permission to discard later documentation commits. Read the checkout and obtain plan/branch approval before implementation. New demo-specific code belongs under `src/d6/`, with only necessary integration in inherited modules; do not relocate or recreate the tutor, memory, compaction, or retrieval layers.

Use retained `lessons/14-agent-evaluation/{RUBRIC.md,SCENARIOS.md,datasets/visible-v1.json,seed_dataset.rs}` and selective historical Lesson 14/`84264ee` telemetry sources as guides. Plan the smallest useful MLflow tracing, isolated synthetic evaluation storage, human review, and restoration of the seeder's manifest registration. Current `.env` MLflow entries are not yet consumed. Decide trace content, export activation, experiment selection, and necessary dependencies before coding. Compiling the seeder is not permission to run it or create a catalog.

Reconcile historical evaluation assumptions before reuse: D5 retrieves every genuine learner turn; proposal approval only queues a note until explicit `/learned`; compaction is command-driven in D4; registered earlier-turn citations are allowed and labeled. Some retained scenarios/rubric text assumes different behavior. Do not alter accepted runtime contracts to satisfy those assumptions or silently overwrite a versioned dataset. Keep historical Lesson 13/14 paths and assets intact. Evaluation evidence must remain separate from semantic reliability or model-superiority claims.

### Command ownership

There are **no slash commands in base**. D3 and D4 own the current commands:

| Owner | Command | Behavior |
|---|---|---|
| D3 | `/finish` | Return to the chooser; a new selection creates a fresh session. |
| D3 | `/quit` | Exit; EOF also exits. |
| D4 | `/learned [concept]` / `/learned continue [concept]` | Summarize, append, and replace discussion context with the summary. |
| D4 | `/learned done [concept]` | Summarize, append, and clear discussion context while staying in the learner loop. |

Consent permits saved notes to be **read into tutor context**. An explicit `/learned` declaration authorizes its own append even if reading consent was declined; it does not authorize reloading that record into context. Model-proposed notes require separate, default-no local approval, which only queues them until `/learned`. Do not add commands from stale historical prose.

## Repository layout and retained material

- `src/` — shared foundation library and child tests, inherited SDK integration under `src/d2/`, tutor/chooser under `src/d3/`, memory/compaction under `src/d4/`, and minimal async main wiring. Completed D5 adds reusable retrieval/citations under `src/rag/` and binary orchestration under `src/d5/`, not future-layer scaffolding.
- `src/d3/*.md` — D3 tutor contract and behavioral teaching guidance, adapted from Lesson 10; no educational reference-material file. `lessons/11-*/content/` through `lessons/14-*/content/` remain historical guides, not disposable documentation or files to migrate wholesale. Lesson 13 assets remain untouched despite removal of the standalone compaction demo.
- `lessons/14-agent-evaluation/` — retained rubric, scenarios, seeder source, and dataset. Foundation removes only the seeder's manifest registration; it does not delete these assets.
- `presentation/start-infra.sh` and provider JSON — retained unchanged for later layers/reference.
- `embedding-code/` — separate preparation package and corpus/retrieval documentation.

Local `old/` is temporary reference only, excluded by `/old/` in `.git/info/exclude`, not `.gitignore`. Never commit or depend on it, create another legacy copy, or delete it without authorization. Use Git history for historical source.

## Infrastructure reference: not permission to operate services

**Skip this section for base.** D2–D4 need only the configured tutor for a separately authorized live rehearsal; D5 also uses Harrier and PostgreSQL/pgvector. MLflow remains later-layer reference material. These inherited operational instructions do not authorize starting, stopping, probing, or changing any service.

The supplied setup needs Linux, Bash, curl, GNU coreutils, Podman, and the `llama` and `llama-server` commands. Model commands use GPU offloading; compatible hardware, sufficient memory/disk, network access for initial downloads, and registry access are required. Model sizing and GPU flags are unchanged.

```sh
presentation/start-infra.sh
presentation/start-infra.sh status
presentation/start-infra.sh logs tutor   # also: harrier, postgres, mlflow
presentation/start-infra.sh stop
```

| Service | Client endpoint | Supplied configuration |
|---|---|---|
| Tutor | `http://127.0.0.1:8080` | LFM2.5-8B-A1B, `MXFP4_MOE` |
| Embeddings | `http://127.0.0.1:9999` | Harrier OSS v1 0.6B, last-token pooling |
| PostgreSQL/pgvector | `127.0.0.1:55432` | Preloaded image, 511 passages in each prepared collection |
| MLflow | `http://127.0.0.1:5000` | Digest-pinned v3.17.1 image, persistent named volume |

The script defaults to Podman; `CONTAINER_ENGINE` selects another compatible engine. It skips healthy services and leaves existing listeners alone. Health probes do not establish model/corpus compatibility or teaching quality. **Harrier binds to `0.0.0.0` despite loopback client URLs; do not expose it to an untrusted network.**

Logs/PID files default to `/tmp/gdk-presentation-infra/`. `stop` removes the disposable PostgreSQL container; the next start restores the baked-in corpus, not changes made inside that removed container. MLflow data persists in `gdk-dev-mlflow`. `restart` stops services before restarting them. Starting services does not seed an evaluation catalog.

### Provider and environment reference

The application loads the root `.env` **before constructing the provider**, regardless of its working directory. Exported environment variables take precedence over `.env`; absent settings use the defaults below. A missing `.env` is allowed; malformed or unreadable files produce an ordinary configuration error. The loader looks beside the provider JSON; the default provider path is anchored to this package's manifest root, not the current directory. There is no provider-path CLI option.

| Variable | Default / use |
|---|---|
| `TUTOR_URL` | Provider JSON endpoint: `http://127.0.0.1:8080` |
| `TUTOR_MODEL` | First model in provider JSON: `lfm2.5-8b-a1b` |
| `HARRIER_URL` | `http://127.0.0.1:9999` |
| `RETRIEVAL_DATABASE_URL` | `host=127.0.0.1 port=55432 dbname=harrier user=retrieval_reader` |
| `MLFLOW_TRACKING_URI` | Listed as `http://127.0.0.1:5000` in `.env.example`; **not consumed by D5** |
| `MLFLOW_EXPERIMENT_ID` | Optional later-layer setting; **not consumed by D5** |

The ignored local `.env` contains the supplied demo reader connection, including its existing password. The code defaults specify PostgreSQL's address, database, and reader role only—not a password. On another checkout, copy [.env.example](.env.example) to `.env` without overwriting existing settings, then add the existing container's reader credential. Do not use an administrator connection. Never commit `.env` or credentials. No container, role, schema, or corpus changes are needed for this configuration fix.

[custom_aa_llama_qwen3_6-35b.json](custom_aa_llama_qwen3_6-35b.json) keeps its filename, carries the `lfm2.5-8b-a1b` model, and requires no API key. `TUTOR_URL` / `TUTOR_MODEL` are application overrides applied in memory before SDK construction; other provider settings are retained. Harrier's model and embedding profile remain fixed to the prepared collection rather than being an arbitrary model choice. MLflow is configuration for a later layer only: D5 adds no tracing, exporter, or MLflow requests.

Configured endpoints and provider definitions are trusted operator settings; the retrieval client does not rewrite host configuration. Loading `.env` makes no service requests. Retrieval clients and compatibility checks remain lazy, only when searching—not during startup, chooser display, or summary requests. Never reproduce credentials in logs, diagnostics, or traces. **Historical base does not load the provider JSON.**

## Corpus, learner data, and evaluation privacy

The inherited infrastructure uses a preloaded corpus; normal startup does not require ingesting private books. For authorized corpus work, see [embedding-code/README.md](embedding-code/README.md) and [embedding-code/RETRIEVAL.md](embedding-code/RETRIEVAL.md). Their historical workshop references and preparation-runtime profile are not base features or proof of later runtime compatibility.

Verify access and redistribution rights before using or sharing books, excerpts, or corpus images. Learner records, diagnostics, and traces can also contain private material. Ignore rules are not access controls. Never commit these artifacts, credentials, or `.env`.

Agent-side validation did not read or write real learner records. Any future rehearsal needs separate permission and an explicitly isolated storage path. D4 defaults to root `learner-record.md`; it does not implement `EVALUATION_STORAGE`. Fresh `EVALUATION_STORAGE` names belong to later evaluation work when supported, not this runtime. Never rehearse against real learner state. Later runtime layers also need their retained content available; a standalone copied binary is not necessarily a complete installation.

## Validation

Run all five checks from the root:

```sh
cargo fmt --check
cargo check --locked --all-targets
cargo clippy --locked --all-targets
cargo test --locked --all-targets
cargo build --locked
```

**D5 completion:** the user reports that everything is working correctly and confirms D5 complete. Implementation commit `8ad3e97` (`Demo 5 is complete`) and stored `origin/d5-rag` matched locally without fetching. No Rust checks or agent-side live runs were performed for this documentation-only completion update. The following offline results remain historical evidence, not a universal reliability claim.

**D5 configuration follow-up (offline):** all five root checks passed on Rust 1.95.0, with **111 tests passed, zero failed or ignored** (41 library and 70 binary), and no Clippy warnings. Synthetic child-process fixtures verify `.env` lookup beside the supplied provider JSON from an unrelated working directory, environment precedence, missing/malformed/unreadable dotenv handling, tutor overrides, and PostgreSQL defaults/overrides without connections. The ignored root `.env` was created with the existing local demo settings; credentials remain out of tracked files. No dependencies, locked versions, SDK pins, provider JSON, infrastructure scripts, D2/D4 production code, or corpus/later-layer assets changed in this follow-up. The binary was built, not launched; no service requests or real learner-record access occurred. This checkpoint was offline; subsequent user-confirmed completion is recorded above.

**D5 initial offline checkpoint (before the configuration follow-up):** all five root checks above passed on Rust 1.95.0, with **109 tests passed, zero failed or ignored**, and no Clippy warnings (39 library tests and 70 binary tests). All inherited tests remain; new synthetic tests cover exact current-question retrieval, controls/approvals/summary exclusion, SDK tool-cycle reuse, reference-data assembly, numbered citation checks and earlier-turn labels, empty results and ordinary failures, compaction/reset/duplicate behavior, footer accounting, and D4 provenance/write authority. Storage fixtures are disposable; no real learner records were read or written.

At that initial checkpoint, D2/D4 production source, the chooser/help, calculator, provider setup/JSON, toolchain/SDK pins, preparation package, infrastructure, and later lesson assets were unchanged. All pre-existing locked package versions were preserved. The binary was built, not launched. No live model, embedding, database, health, or other runtime service requests occurred; no container, schema, role, index, corpus, catalog, or trace operations occurred. That offline checkpoint did not establish service compatibility, live integration, semantic reliability, or teaching quality. Number membership cannot distinguish a copied saved marker from a coincidentally reused current number; it is not a claim-support check. The implementation was subsequently committed and pushed by the user at `8ad3e97`.

**D4 completion:** the user has confirmed D4 complete. This acceptance is separate from the recorded offline checks below; no additional live/manual D4 rehearsal or new validation run is claimed by this completion update.

**Historical D4 context-display follow-up (offline):** all five root checks above passed on Rust 1.95.0, with **81 tests passed, zero failed or ignored**, and no Clippy warnings. Four additional focused tests cover the character-based estimate, inclusion/exclusion of context components, compaction/reset behavior, purple/plain rendering, and keeping local replies/footers out of history and provenance. The existing continue/save test also checks that the footer never enters model requests or saved learnings. No dependencies or pins changed. The demo was built but not launched; no live model calls, real learner-record access, or service operations occurred.

**Historical D4 first expanded patch (offline):** all five root checks above passed on Rust 1.95.0: formatting, locked all-target check, locked all-target Clippy with no warnings, locked all-target tests, and locked build. **77 tests passed, zero failed, zero ignored:** 24 foundation, nine D2 integration/boundary, 13 D3 input/context/flow, and 31 D4 command/storage/proposal/compaction tests. Scripted in-process providers exercise the SDK tool cycle and isolated summary completion without network calls. Coverage includes first-reply provenance, declined-read/explicit-write separation, independent default-no proposal approval, continue/done context boundaries, fresh selections, exact-entry duplicates, filtered visible prose, and failed/incomplete responses. Storage tests use disposable fixtures only. The manifest, lockfile, and pins remain unchanged. The demo binary was built but not launched; no live model calls, real learner-record access, service operations, or corpus/catalog/trace operations occurred. These are offline structural checks, not a live D4 rehearsal or teaching-quality evidence. D3 completion and its user-reported manual rehearsal remain separate historical evidence.

**Historical D3 checkpoint (offline):** all five root checks above passed on Rust 1.95.0, with **34 tests passed, zero failed, zero ignored**, and no Clippy warnings. These comprise 24 foundation tests, five D2 boundary tests, and five D3 input/context/prose tests. The updated request-preparer test checks that fresh history starts with the first genuine learner message. The context test compares the loaded system text with exactly the tutor contract and teaching guidance, excluding the display-only welcome, reference material, and worked calculator answers. SDK batch rejection, tool-result correlation, and history/reset tests still pass. Validation built the binary but did not launch it or perform live model calls, service operations, learner-file operations, or corpus/catalog/trace operations. The manifest and lockfile are unchanged from D2. These focused offline checks are not a complete interactive inference-cycle rehearsal, live integration evidence, or teaching-quality evidence.

**D2 first-patch checkpoint (offline):** all five checks above passed on Rust 1.95.0, with **27 tests passed, zero failed, zero ignored**, and no Clippy warnings. This includes the 24 foundation tests plus three D2 tests covering fresh session snapshots and SDK tool-result correlation for two distinct IDs, whole-batch rejection before requests become executable, and final text extraction without reasoning/prior-turn text. These are focused adapter tests, not a complete inference-cycle rehearsal or live-model evidence. The binary was built but not launched; no model calls, service operations, learner-file operations, or corpus/catalog/trace operations were performed. Existing locked package versions were preserved.

**Historical foundation checkpoint:** all five checks passed on Rust 1.95.0, with **24 tests passed, zero failed, zero ignored**, and no Clippy warnings. These cover exact calculator results/rejections/overflow/schema, offline provider construction, first-model selection, the public file/dotenv loader in an isolated process, and presentation/environment gating. The base has no seeder target or live-service tests.

The documented base launch also passed. Separate PTY/pipe probes passed 24 combinations across the base binary and shared presentation helpers: independently terminal/redirected stdout and stderr, ordinary color, empty `NO_COLOR`, and `TERM=dumb`. The binary also ran outside the repository without loading configuration or requiring services. The provider default-path test confirms this checkout's compile-time manifest root.

That foundation checkpoint included no agent/model requests, full inherited application migration, retrieval/compaction/trace-export validation, service startup/restart, or corpus/catalog operations. Historical full-application counts are not base results. That foundation checkpoint did not validate live model integration or teaching quality; compiling a seeder later will not itself create a catalog.

Preparation-package checks use `--manifest-path embedding-code/Cargo.toml`; do not default to `--all-features`. Use a separate `CARGO_TARGET_DIR` for each temporary package and verify its compile-time manifest root so temporary builds cannot replace the normal root executable.

Keep structural correctness separate from teaching quality. Citation identity does not prove semantic support; summaries are lossy.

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
