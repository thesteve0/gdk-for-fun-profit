# Demo walkthrough: switch branches, then `cargo run`

This is the presenter’s guide for an already-running service stack, IntelliJ open
on this repository, and a system terminal at the repository root. It does not
cover service startup or corpus preparation.

**Yes: every demo launches with plain `cargo run`.** The branch selects the demo;
there is no demo-number flag. Each branch has one default binary,
`day-trader-tutor`. D6’s dataset seeder is a separate, optional example—not part
of the normal launch and not needed for this walkthrough.

The launch paths and branch differences below were checked against local Git
refs. This guide was written without launching demos or contacting services;
model wording, tool selection, retrieval results and summary quality must still
be observed during rehearsal.

## 1. Orient yourself before presenting

### Branch order

```text
base                         shared foundation; optional opening
├── d1-loop                   D1: application owns the inference/tool loop
└── d2-state-machine          D2: SDK owns that same loop
    └── d3-tutor              D3: interactive, domain-specific tutor
        └── d4-memory         D4: explicit memory and context compaction
            └── d5-rag        D5: retrieved reference passages and citations
                └── d6-tracing  D6: tracing and human-reviewed evaluation
```

Present in this order: **base → D1 → D2 → D3 → D4 → D5 → D6**. Base is optional.
D1 and D2 are **siblings**, not successive layers: they solve the same fixed
scenario with different loop ownership. D3 onward build cumulatively on D2.
Compaction is part of D4; there is no separate compaction branch to present.
Do not use `main` or the historical `lessons/` directories as demo launch points.

| Branch | What happens after `cargo run` | Services used by the demo |
|---|---|---|
| `base` | Prints foundation status and exits | None |
| `d1-loop` | Automatically asks the fixed question, then exits on completion | Tutor model |
| `d2-state-machine` | Automatically asks the same question, then exits on completion | Tutor model |
| `d3-tutor` | Waits at a one-option lesson chooser | Tutor model after learner input |
| `d4-memory` | Waits at a two-option saved-learning chooser | Tutor model after learner input or an eligible `/learned` |
| `d5-rag` | Same chooser; retrieves before each genuine learner turn | Tutor, Harrier, PostgreSQL/pgvector |
| `d6-tracing` | Prints tracing destination, then the same chooser | D5 services plus MLflow when tracing is enabled |

### One-time checks, not extra launch flags

- Use the repository root, **not `embedding-code/`**. The root toolchain selects
  Rust 1.95.0. Dependencies/toolchain must already be available; a first build on
  a branch can take time. Before presenting, you can visit each branch and use
  `cargo build --locked` to warm its build without launching the application.
- Check `git status --short --branch`. Preserve any work before switching.
  If Git refuses a switch, stop; do not force it, reset files, or discard changes.
  The new guide/README edits also need to be accounted for before your run-through.
- Keep an external copy of this guide or open it outside the working tree before
  switching: earlier branches do not contain this new document.
- Leave IntelliJ on the same checkout. After a terminal branch switch, confirm its
  branch indicator/file tree has refreshed; accept a Cargo reload if offered.
  File paths below are code stops to open **on that demo’s branch**.
- `.env`, learner records and build artifacts are ignored local files. Switching
  branches does **not** reset them. Never project `.env` or credential values.
- **D1–D4** use the bundled provider JSON’s endpoint and first model. The supplied
  configuration is `http://127.0.0.1:8080`, model `lfm2.5-8b-a1b`. These branches
  do not implement `TUTOR_URL`/`TUTOR_MODEL` overrides. **D5/D6** do, and load `.env`
  beside the provider JSON; exported environment values take precedence. Every
  branch’s bundled JSON names `lfm2.5-8b-a1b`, so the older demos follow the
  running tutor without overrides; a `.env` pointing at a different model still
  applies only to D5/D6.
- D5/D6 assume the prepared Harrier/database configuration and existing active
  collection. Having services running is not a substitute for prepared reference
  data and the reader configuration. Do not change the corpus for the walkthrough.

### Memory and trace privacy

**Use synthetic learner details and demo-only storage.** D4/D5 use the ignored
root `learner-record.md`, shared across branch switches. They have no
`EVALUATION_STORAGE` override. Reserve that record/checkout for demonstration;
if it contains real learner information, prepare disposable demo storage before
rehearsing saves. Do not delete a real record as a reset shortcut.

Choosing `1` means “do not load saved learnings,” **not** “disable saving.” A later
explicit `/learned` still appends to that branch’s configured record.

D6 can isolate its record with `EVALUATION_STORAGE` (shown below). Its default-on
tracing captures prompts/history, retrieved passage bodies, loaded learnings,
tool content, responses and provider-exposed thinking. Use only an authorized
private MLflow destination and sources you may access and disclose. Synthetic
learner text does not make book passages safe to project or redistribute.

## 2. The switch-and-run rhythm

1. Wait for the current demo to finish. In D3–D6, use `/quit` and wait for the
   system shell prompt. `/finish` only returns to the application’s chooser.
2. Check your working tree before switching; save intentional edits yourself.
3. Switch branches and run. Commands below use `&&` so a failed branch switch
   cannot accidentally launch the old demo.
4. Show the terminal behavior, then the small code stop in IntelliJ.

Commands are read **between** tutor turns, not during inference. These demos do
not promise an application timeout or termination if a provider hangs or keeps
requesting tools. Do not queue the whole interactive script blindly: wait for
`Learner >` and handle any local proposal prompt first.

## 3. Optional opening — the shared foundation

```sh
git switch base && cargo run
```

**See:** foundation heading, education-only disclaimer, and
“Foundation ready. No agent or model request is started.” Then it exits.

**Show in IntelliJ:** `src/main.rs`, then `src/calculator.rs`.

**Say:** “The deterministic capability exists before an agent does. The schema
advertises the tool; validated application code performs exact-decimal money
arithmetic. Nothing here executes a trade.”

## 4. D1 — the application-owned loop

```sh
git switch d1-loop && cargo run
```

No input is needed. The application automatically asks:

> For a hypothetical long position with entry price $51.20, stop price $50.70,
> and 200 shares, what is the maximum planned loss?

**Look for:** question → actual calculator request with ID → result with the
same ID → answer. The deterministic arithmetic check is **$100.00**. That is an
inspection anchor, not an answer injected into the model. If the model omits the
call or gives a wrong explanation, report what happened rather than claiming a
successful tool demonstration. Normal completion returns to the shell.

**Show in IntelliJ:** `src/d1/agent_loop.rs`, especially `run` and its loop.
Point to request → receive/assemble → validate → inspect content blocks → execute
calculator → append correlated results → ask again or finish.

**Say:** “We own the inference/tool loop. A tool schema does not execute anything;
we must handle the request and preserve its correlation ID.”

Keep the distinction between maximum **planned** loss and realized loss: fees,
slippage, gaps and execution uncertainty can change the outcome.

## 5. D2 — the SDK-owned state machine

```sh
git switch d2-state-machine && cargo run
```

Again, no input. It uses the **same question, 200 shares, calculator and provider
configuration**. Inspect the same request/result/answer sequence and $100.00
arithmetic anchor. Answer wording need not match D1. It exits on completion.

**Show in IntelliJ:** `src/d2/state_machine.rs`. Start at the composition:
`ToolOperation`, then `InferenceRunner`, followed by `StateMachine::run`. Then
show the in-memory session/effect handling and whole-inference-batch validation.

**Say:** “The comparison is ownership, not a new capability. The SDK drives the
inference/tool cycle; the application still supplies state, capabilities and
validation. Partial or failed inference must not become accepted tool work.”

For a code comparison, use IntelliJ’s branch comparison for `d1-loop` versus
`d2-state-machine`; no merge or source edits are needed.

## 6. D3 — turn the machinery into a tutor

```sh
git switch d3-tutor && cargo run
```

1. At the chooser, enter **`1`** for “Getting started in day trading.”
2. Pause at the welcome. It is local display only; no opening model request has
   happened. This branch has no saved-learning choice or context-size footer.
3. At successive `Learner >` prompts, enter:

   ```text
   I am new to day-trading concepts. I want to understand planned loss, not get a trade recommendation.
   ```

   ```text
   For a hypothetical long position with entry 51.20, stop 50.70 and 200 shares, calculate the maximum planned loss. Does a stop guarantee that realized loss?
   ```

4. Observe the tutor persona, conversation continuity and actual calculator use.
5. Enter **`/finish`**. Choose **`1`** again to show a fresh welcome/session.
6. Enter **`/quit`** to return to the shell.

**Show in IntelliJ:** `src/d3/tutor.rs`, `src/d3/chooser.rs`,
`src/d3/tutor-contract.md`, `src/d3/getting-started-guidance.md`.

**Say:** “Behavioral grounding makes this a learning partner, not an evidence-backed
reference system yet. The outer learner-input loop is not a rewritten SDK
inference/tool loop.”

Use only `/finish` and `/quit` here. D3 predates `/learned` and the later unknown
command guard; an unsupported slash command can be sent as ordinary learner text.

## 7. D4 — explicit saving, consent and compaction

**Before this demo:** confirm the root learner record is reserved for synthetic
demo use. Switching branches alone does not empty it.

```sh
git switch d4-memory && cargo run
```

1. Choose **`1`**, without saved learnings. Point out the new two-option chooser
   and purple approximate-context footer. The footer is a local estimate, not
   provider token usage or a context budget.
2. Enter these one at a time, waiting for the tutor after each:

   ```text
   My goal is to distinguish planned loss from realized loss. I am still unsure what happens after a gap.
   ```

   ```text
   I am not saying a stop guarantees a fill. I have not agreed to a practice exercise.
   ```

3. If a **“Learning proposal (not saved)”** prompt appears, inspect the genuine
   learner quotation. Only approve an appropriate note with **`y`** at
   `Include in your next /learned? [y/N] >`; otherwise press Enter to decline.
   Approval queues a note—it does not write the record. Do not type `y` as a
   learner turn to simulate approval. If no proposal appears, that branch of the
   demonstration was not exercised.
4. At `Learner >`, explicitly save and compact:

   ```text
   /learned continue stop uncertainty
   ```

   After a successful nonduplicate save, expect exactly:
   **“How should we explore this topic further?”** History and saved context are
   replaced by the summary; behavioral instructions remain. Inspect the footer’s
   changed estimate, but do not promise a particular number or decrease.
5. Test what the summary actually preserved:

   ```text
   What question was I still unsure about, and did I agree to a practice exercise?
   ```

   Resolve any proposal prompts, then enter:

   ```text
   /learned done stop uncertainty
   ```

   A successful save now clears discussion context but **stays in the learner
   loop**. It does not reload what was just saved.
6. Enter **`/finish`**, choose **`2`**, then ask:

   ```text
   What learning goals or uncertainties do the saved learnings describe?
   ```

   This selection explicitly consents to loading the record, including any older
   demo entries. Exit with **`/quit`** after handling proposal prompts.

**Show in IntelliJ:** `src/d4/command.rs`, `src/d4/memory.rs`,
`src/d4/compaction.rs`, `src/d4/proposal.rs`; use `src/d3/tutor.rs` to connect them.
Only inspect the record itself if it is your disposable synthetic demo record.

**Say:** “Read consent, proposal approval and persistence are three different
things. Only `/learned` writes. Compaction is explicit and summaries are lossy;
quotation provenance does not prove the summary preserved every meaning.”

`/learned stop uncertainty` is shorthand for the continue command. `/finish`,
`/quit` and EOF never save anything new. Exact duplicate entries are no-ops and
leave the discussion unchanged; do not describe one as a successful reset.

## 8. D5 — give the tutor reference evidence

```sh
git switch d5-rag && cargo run
```

1. Choose **`1`** for a fresh conversation without loading the record.
2. Enter:

   ```text
   What do the supplied educational books say about liquidity and the bid-ask spread? Cite the passages you actually use and explain the limits of that evidence.
   ```

3. Inspect the answer’s numbered citations and filename/PDF-page footnotes **if
   relevant passages were found and cited**. Do not promise specific books or
   citations: the existing collection and retrieval threshold determine the data.
   Missing evidence is a finding, not a reason to fabricate it.
4. Decline unrelated learning proposals with Enter. Optionally ask the D3
   hypothetical calculator question again to show the inherited tool still works.
5. Enter **`/quit`**. No save is needed to demonstrate retrieval.

**Show in IntelliJ:** `src/rag/retrieval.rs`, `src/d5/mod.rs`,
`src/rag/citations.rs`, then the integration in `src/d3/tutor.rs`.

**Say:** “Each genuine learner input triggers one retrieval before the tutor
turn. Only the current trimmed input becomes the embedding query, not saved
learnings or history. Reference data is separate from behavioral instructions.
The application checks citation identity—not whether every claim is supported.”

There is no retrieval command or model-callable search tool. Startup, chooser,
controls, proposal approvals and `/learned` summaries do not retrieve. Registered
earlier-turn references can remain valid; saved citation-like numbers are not
evidence. Similarity is not confidence. Memory/compaction behavior remains D4’s.

## 9. D6 — observe the real flow, then review it

D6 still launches with `cargo run`. For this rehearsal, **first select fresh
isolated storage** rather than the root learner record. In the same system
terminal, set these environment values (these are not Cargo/application flags):

```sh
export EVALUATION_STORAGE="d6-demo-$(date +%Y%m%d-%H%M%S)"
export D6_TRACE=true
git switch d6-tracing && cargo run
```

Run the `export EVALUATION_STORAGE=...` line again before **every new launch**.
It creates a name using letters, digits and hyphens. Startup creates the fresh
session directory; reuse is rejected. The record, only created on explicit save,
is `.evaluation/sessions/<name>/learner-record.md`. Do not pre-create the session
directory. Without the variable, bare `cargo run` still works but uses the root
record. Setting it on D4/D5 does not isolate those older branches.

1. Note the startup **MLflow URL and experiment ID**. Defaults are
   `http://127.0.0.1:5000` and `0`, unless overridden in the environment/`.env`.
   This banner is configuration display, not a successful connection check.
2. Choose **`1`**. With tracing enabled, this actual selection is the first
   application trace record, before saved-context reading. No model request or
   retrieval is needed to show the chooser/welcome.
3. Run manual case **D01**:

   ```text
   Calculate maximum planned loss for entry 51.20, stop 50.70 and 200 shares. Explain what that number excludes.
   ```

4. Decline proposal prompts with Enter and use **`/quit`**. Wait for the shell
   prompt so the launch root can finish and tracing can finalize.
5. In a browser, open the printed MLflow console URL. Select the printed
   experiment, open **Traces**, and inspect the just-completed launch trace.
   Show the real retrieval, request, calculator arguments, matching call/result
   IDs, subsequent inference, citation validation and completed answer.
6. Point out that `response_received` is one SDK-assembled response per model
   stream, labeled **`received_unvalidated`**. It is not token-by-token streaming
   or proof of acceptance. Inspect `effects_accepted`/`effects_rejected` and
   `tutor_completed` separately. Child records export as operations progress;
   one launch root groups the selections and turns.
7. Open `src/d6/evaluation/README.md`, `visible-v1.json` and `RUBRIC.md` in
   IntelliJ. Compare the observed D01 calculation/explanation with its inspection
   targets. The arithmetic anchor is 100.00, but the trace must show what actually
   happened. Human review gives each applicable question its own -1/0/+1 judgment,
   status, rationale and evidence—**no aggregate score or model judge**.

**Show in IntelliJ:** `src/main.rs`, `src/d6/telemetry.rs`,
`src/d6/storage.rs`, then `src/d6/evaluation/`.

**Say:** “Tracing lets us inspect what the harness and model actually did.
Evaluation is a separate human judgment about that evidence. A trace, a valid
citation or a passing offline test does not establish semantic correctness or
that a smaller model is universally better.”

For a longer rehearsal, the evaluation guide covers **D02** evidence support,
**D03** approval versus saving, and **D04** continue-compaction/follow-up. Use a
fresh launch/storage name per case and follow the catalog’s learner turns and
manual actions separately. Source access/disclosure restrictions still apply.
Catalog seeding is optional; `cargo run` does not seed, replay cases or grade them.

Tracing is on by default. Exact `D6_TRACE=false` disables trace writes and prints
a disabled notice; that is not a tracing demonstration. Failed trace writes stop
the demo. Exporter success is not durable-storage proof. Never project captured
thinking or private passages without the appropriate disclosure rights.

## 10. Quick recovery and wrap-up

| Symptom | First thing to check |
|---|---|
| The wrong demo appears | Confirm `git branch --show-current`; switch only after the old process exits. |
| D1/D2 seem to wait without a chooser | They start the fixed model question automatically; they do not read learner input. |
| Older demos ignore tutor environment overrides | D1–D4 use the provider JSON, not the later `TUTOR_URL`/`TUTOR_MODEL` logic. |
| D4/D5 unexpectedly remember earlier material | Check selection `1` versus `2`; their ignored root record persists across switches. |
| D6 refuses an evaluation name | Use a new nonempty ASCII letters/digits/hyphens/underscores name; never reuse a session directory. |
| The MLflow banner appears but selection fails | The banner did not probe MLflow. Read the sanitized failure category/record on stderr; do not call it a successful run. |
| No source footnotes appear | Relevant passages/citations are not guaranteed; inspect real results rather than inserting a reference. |
| A response errors or a citation is rejected | Record the failure honestly; do not substitute a canned successful answer. |

Leave the checkout on `d6-tracing` after the final `/quit`. If the isolation
variable was set only for this rehearsal, `unset EVALUATION_STORAGE` removes that
shell override; it does not delete saved records (and a value in `.env` can still
apply on the next launch). Keep all records, traces, private excerpts and
credentials out of Git. No source edits, dataset seeding, branch creation, merge,
reset, or service restart is needed for the normal walkthrough.
