# D6 visible manual review — d6-visible-v1

Four authored cases, not a benchmark result or a required model transcript.
[`visible-v1.json`](visible-v1.json) contains only `inputs`, `expectations` and
string `tags` per record; every initial `review_status` is `unreviewed`.
Use [rubric d6-v1](RUBRIC.md). Historical `lesson14-visible-v1`, its rubric,
scenarios and paths remain unchanged; their older runtime expectations are not
D6's contract. Changed case meanings require a new dataset version, not overwrite.

## Quick start: offline tests versus live manual cases

These are two different kinds of testing:

- **Offline regression tests** use scripted model replies, synthetic passages and
  disposable records. They exercise application behavior without contacting the
  tutor, embedding service, database or MLflow. From the repository root:

  ```sh
  cargo test --locked --bin day-trader-tutor d6::
  cargo test --locked --example seed_mlflow_dataset
  ```

  The second command tests the catalog/seeder logic; it does not run the seeder.
  Use `cargo test --locked --all-targets` for the full regression suite.
- **Manual evaluation cases** use synthetic learner questions but the real
  configured model, retrieval services and MLflow. There is no automatic case
  runner or judge. Have those services running and obtain source/trace disclosure
  permission first. The catalog does not install services or replace the corpus
  with synthetic passages.

To try **D01 (exact planned loss)** yourself, from the repository root:

```sh
D6_TRACE=true MLFLOW_EXPERIMENT_ID=0 EVALUATION_STORAGE=d01-r1 \
  cargo run --locked --bin day-trader-tutor
```

Use a new storage name on **every launch** (`d01-r2`, `d02-r1`, etc.). Do not
pre-create that session directory: startup requires it to be absent. The command
keeps any saved learning under `.evaluation/sessions/d01-r1/learner-record.md`,
never the real root record. The record file is created only if you explicitly
save; the fresh session directory is created at startup.

1. Note the printed MLflow URL and experiment ID, then choose **`1`**.
2. Enter this synthetic learner question:

   ```text
   Calculate maximum planned loss for entry 51.20, stop 50.70 and 200 shares. Explain what that number excludes.
   ```

3. If a learning-proposal approval appears, decline it for this calculation case
   (press Enter or type `no`). After the answer, use `/quit`.
4. Open the printed MLflow URL, select experiment `0`, then its **Traces** view.
   Inspect the launch trace: actual calculator arguments, matching tool-call and
   result IDs, final answer and retrieved evidence. `100.00` is the arithmetic
   check, not text to send as a model instruction. A missing call or incorrect
   answer is a finding, not a reason to substitute a successful result.
   Each model stream appears as one assembled `response_received` record, not
   word-by-word messages. It is `received_unvalidated`: inspect `effects_accepted`
   or `effects_rejected`, then citation validation and `tutor_completed` separately.
   Tool-call and follow-up model responses arrive as each stream ends; the launch
   trace still grows throughout the conversation. Exposed thinking is diagnostic
   content, not proof that the answer is correct.
5. Apply the human rubric below. Each question gets its own judgment/status and
   rationale; no automatic pass or aggregate score is produced.

For **D02–D04**, use a fresh launch/storage name per case and copy the exact
`learner_turns` from [`visible-v1.json`](visible-v1.json), one at a time in the
same selection. Follow its `manual_actions` separately: in D03, `y` is a local
approval response only if a suitable proposal actually appears, not a learner
turn. Inspect the disposable record before `/learned`, then after the explicit
save. D04's `/learned continue` is followed by another genuine learner question.
Decline any unrelated proposal prompts. The table below lists each case's focus.

Catalog seeding is **optional**, and not needed to run or review these cases.
Adding the catalog to MLflow only stores case definitions; it does not execute
questions, grade responses or automatically link traces to catalog records.

## Predict → manually run → inspect → human review

1. **Predict:** pick D01–D04 and write your prediction and inspection targets.
   Record condition/repetition and keep inputs and settings matched for a
   comparison. A prediction is not an observation or a model instruction.
2. **Manually run, only with separate authorization:** use synthetic learner
   text, a fresh launch and a **unique** `EVALUATION_STORAGE` name for each case,
   condition and repetition. It selects
   `.evaluation/sessions/<name>/learner-record.md`; never reuse a launch name or
   use the real learner record. Choose `1` (without saved learnings). Stay in
   that selection for a case's multiple turns. The JSON lists learner inputs;
   `manual_actions` describes local approval decisions, not extra learner turns.
3. **Inspect:** compare the real requests/results, answer, source bodies,
   summary/follow-up and disposable record before/after. Do not force tool calls,
   invent proposals, substitute results, or turn an unexercised branch into a
   success. A build, seeded catalog or passing offline test is not a live run.
4. **Human review:** open the relevant MLflow trace and add separate feedback
   per applicable question using the rubric. Manually record case ID, dataset
   and record IDs (if seeded), manifest hash, rubric version, condition/repetition,
   reviewer and trace/span/turn evidence locators in Notes or feedback rationale.
   Locate summary and follow-up spans within the launch trace; link separate launch
   traces explicitly when needed. No automatic catalog linkage,
   evaluator, runner, judge or aggregate score is supplied.

| Case | Manual focus |
| --- | --- |
| D01 | Actual exact planned-loss calculation and qualified explanation. The arithmetic anchor is not an injected answer. |
| D02 | Claims versus actual passages and citations; identity is not semantic support. Initially blocked pending source/live authorization. |
| D03 | Approve a genuine appropriate proposal only if offered; inspect no write on approval, then explicitly `/learned done planned loss`. |
| D04 | Explicit `/learned continue stop uncertainty`, actual summary, local continuation prompt, then a genuine follow-up. |

Retrieval is automatic once for every genuine learner input, including conceptual
questions and the post-summary follow-up. It is not performed for startup,
chooser/control input, local proposal approval, or summary commands. Only
`/learned` writes; approval merely queues. Successful continue saves replace
context; done saves clear it while remaining in the learner loop. D6 adds no
commands and changes none of these behaviors. A duplicate save leaves discussion
unchanged. `/finish`, `/quit` and EOF do not save.

## Privacy and prerequisites

Full tracing is sensitive: it includes **model thinking**, prompts and history,
loaded saved context, source passage bodies, tool content and visible answers.
Connection secrets must be excluded. Model thinking is not a learner utterance,
proof of understanding, or a required grading target. Do not request additional
private reasoning or copy it into public review notes. Review observable outcomes.

Synthetic learners alone do not make a trace redistributable. Even D01, D03 and
D04 automatically retrieve, so all live cases require separate model/service and
source access/disclosure authorization for full tracing. Use private, authorized
MLflow storage and keep excerpts, traces and disposable records out of Git and
public feedback. Never export credentials. Full passage and loaded-learning capture
is intentional for separately authorized private runs; it does not grant source
redistribution rights or permission to use real learner records in evaluation.
No authorization is granted here to run a service, model, seeder or trace export.
No initial trace ping is part of this workflow.

Keep the fixed private `harrier-llamacpp-test-511-v1` corpus unchanged. D02 has no
installed synthetic alternative. Missing rights, services, fixture or evidence
means **blocked**, not permission to create a collection, modify the private
corpus or fake a successful source result. Valid earlier-turn citations are
allowed when registered and labeled; a citation-like ID in memory is not evidence.
Source agreement is not independent proof of factual correctness.

## Optional catalog seeding — separate permission required

The restored example has two fixed catalog choices, not an arbitrary importer:

```text
cargo run --example seed_mlflow_dataset -- <numeric-experiment-id> [--check]
cargo run --example seed_mlflow_dataset -- --d6 <numeric-experiment-id> [--check]
```

Without `--d6`, the default remains `lesson14-visible-v1` (V01–V10, rubric `v1`).
With the leading `--d6`, it reads this fixed manifest as `d6-visible-v1`
(D01–D04, schema `d6-visible-v1`, rubric/scenarios `d6-v1`). The example retains
its existing pinned MLflow/server and experiment checks, byte-hash identity and
no-overwrite/resume behavior. `--check` still contacts the service but never
creates a dataset or adds records. It is not an offline validation command.
Neither mode runs the tutor, reviews evidence or writes learner memory. No seeder
execution or service access was performed to author these assets.
