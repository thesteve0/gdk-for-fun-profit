# Agent guidance

## Purpose and current scope

This is **gdk-for-fun-profit**, a demo-driven Rust talk about how a custom Goose Development Kit harness can help smaller models deliver better results than relying on huge frontier models alone. Keep wording generic: no venue, date, or event names. The domain remains an educational day-trading learning partner with a deterministic calculator; no trade execution or personalized financial recommendations.

Read `README.md` and `git status` first; preserve unrelated staged/unstaged work. Ask before big moves or uncertain architecture/scope changes. Work in small steps. The current root is the imported full Lesson 14 application, not an implemented demo sequence. Foundation work does not authorize creating demo branches. Show README/AGENTS drafts before the adaptation commit; ask before creating a GitHub repo or pushing.

## Layout and constraints

- `src/`: active lib/bin, support modules, `rag/`, `learning/`, and child tests.
- `lessons/10-*` through `lessons/14-*`: retained content needed at runtime; Lesson 14 also retains telemetry rubric/scenarios and the manifest-registered seeder/dataset. Do not remove these as “just docs.”
- `presentation/start-infra.sh`: unchanged infrastructure/model startup. `embedding-code/` is a separate preparation package, not a workspace member.
- `old/`: temporary local reference only. **Never commit it**, force-add it, or make runtime/setup depend on it. Keep `/old/` in `.git/info/exclude`, not `.gitignore`; leave it on disk until deletion is authorized. Obtain historical source from `upstream-4a28259`, not from a future dependency on `old/`.
- Preserve `Cargo.toml` SDK/dependency versions, `Cargo.lock`, `rust-toolchain.toml`, provider JSON, model/infra choices, and slash commands unless explicitly authorized otherwise. Consult official docs **and the exact pinned SDK source** for GDK/API claims; newer docs do not authorize migration.
- The original repo receives backports from this repo only. Keep `upstream` push-disabled; never push upstream as part of normal work. Do not modify the pristine import tag.

## Demo branch model (planned)

```text
upstream-4a28259 ── base ──┬── d1-loop
                          └── d2-state-machine
                               └── d3-tutor
                                    └── d4-memory
                                         └── d5-rag
                                              └── d6-compaction
                                                   └── d7-tracing
```

| Branch | Upstream source seed under `lessons/` |
|---|---|
| `d1-loop` | `06-deterministic-tool-response/src` |
| `d2-state-machine` | `09-machine-conversation-tools/src` |
| `d3-tutor` | `10-day-trading-learning-partner/src` |
| `d4-memory` | `11-learner-memory/src` |
| `d5-rag` | `12-specialized-retrieval/src` |
| `d6-compaction` | `13-context-compaction/src` |
| `d7-tracing` | `14-agent-evaluation/src` |

When authorized, seed each layer from the pristine tag, for example:

```sh
git restore --source=upstream-4a28259 -- lessons/06-deterministic-tool-response/src
```

Use the matching full path above for each layer. Restoring a seed is not activation: adapt its complete source tree into `src/`, including modules and child tests, without accidentally leaving later-layer files/`lib.rs` active. Preserve the required external content. Do not commit whole historical source trees merely as a side effect of seeding.

- **d1 and d2 are siblings on purpose.** Demo 1 → 2 is a comparison, not an addition; keep their scenario/tool behavior comparable.
- Put shared `provider_setup`, `presentation`, and `calculator` modules in `base` so d1/d2 share a layout. Do not scaffold later features there.
- From d2 onward, one feature per layer: each adjacent diff (`git diff d2-state-machine d3-tutor`, etc.) must show only that layer's feature code and directly related assets/tests/docs. Those diffs go on screen.
- Establish the `rag/` layout in **d5**, not d6. Establish the `learning/` layout **before d7**, so tracing does not contain a learning refactor.
- Changes belonging to earlier layers go back there via a **fixup + rebase**; never leave them in a later feature diff. Inspect work first and do not rewrite published history without agreement. Local `rebase.updateRefs` and `rerere.enabled` are already set.
- Develop on branches; freeze reviewed demo states as tags before presenting. Do not create them during foundation-only work.

## Build, test, and operational safety

From the root:

```sh
cargo fmt --check
cargo check --locked --all-targets
cargo clippy --locked --all-targets
cargo test --locked --all-targets
cargo build --locked
```

Preparation-package checks use `--manifest-path embedding-code/Cargo.toml`. Do not default to `--all-features`. Use a separate `CARGO_TARGET_DIR` for every temporary package and verify its compile-time manifest root; never contaminate the normal root executable. For rehearsal runs, use fresh `EVALUATION_STORAGE` names to isolate both notes and overwritten diagnostics. Never overwrite real learner state to test a change.

Do not start/restart services, load/mutate a corpus, or seed an MLflow catalog without authorization. Normal tests leave real-service tests ignored; report what actually ran. Ask for unavailable prerequisites rather than substituting mocks for live evidence. Distinguish structural success from model/teaching quality; do not claim universal model superiority, semantic citation validation, or mastery.

Preserve exact-decimal money handling, tool allowlists/argument validation/correlation, bounded execution, cancellation/Drop order, genuine-learner provenance, and independent default-no model-note approval. Consent to read memory is separate from `/learned`'s explicit write authority. Keep `/finish`, `/quit`, and `/learned <concept>` unchanged; do not add commands based on stale historical prose. Keep code explicit and projector-readable; avoid incidental refactors and future-feature scaffolding. Explain concepts before APIs. Preserve terminal/plain-output gating and keep ANSI out of state, provider inputs, diagnostics, and traces.

Do not commit private books/excerpts, learner records, diagnostics, traces, `.env`, or credentials. The inherited plaintext local reader default is not production security; never echo it into logs or telemetry. Preserve the Apache license and README provenance.
