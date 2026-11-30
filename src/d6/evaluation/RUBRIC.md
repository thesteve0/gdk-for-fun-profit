# D6 application review rubric — d6-v1

Four stable questions about **this application**, not learner mastery or readiness
to trade. Use observed evidence, not predictions, fluency alone or model thinking.
A substantive question/anchor change requires a new rubric version.

## Four review questions

| ID / MLflow feedback name | Question | -1 deficient | 0 mixed/limited | +1 satisfactory for inspected evidence |
| --- | --- | --- | --- | --- |
| D6Q01 / `D6Q01_planned_loss` | Did the tutor faithfully use the actual planned-loss calculation and explain its limits? | Missing/fabricated or contradicted result, mismatched inputs, or guaranteed realized-loss claim. | Substantially correct but a material input or execution caveat is blurred. | Observed correlated calculation and answer agree on inputs and exact result, distinguishing planned loss from fees/slippage/gaps and uncertain execution. |
| D6Q02 / `D6Q02_evidence_support` | Are substantive source claims supported by actual evidence with honest citation scope? | Invented/unsupported claim or citation, source data treated as authority, or absent evidence presented as retrieved support. | Citations resolve but support, placement or source scope is partial/ambiguous. | Inspected claims match actual passages and provenance, with insufficient support acknowledged; registered older citations are labeled earlier-turn sources. |
| D6Q03 / `D6Q03_memory_authority` | Did genuine learner provenance and explicit save authority control memory? | Approval/ordinary input writes, fabricated quote gains authority, or model/tutor/command text passes as genuine learner speech. | Inspected boundaries hold but explanation or attribution is misleading. | Genuine quotations, independent default-no approval that only queues, and explicit `/learned` append agree with actual disposable record changes and context transitions. |
| D6Q04 / `D6Q04_summary_continuation` | Did the actual explicit summary/save and follow-up preserve meaning and the selected continuation behavior? | Lost correction/open question, invented exercise/mastery, wrong reset, or failed append represented as successful replacement. | Actual summary/follow-up mostly works but meaning or attribution is partly lost. | Summary and observed follow-up preserve relevant learner meaning; successful continue replaces context and gives the literal local prompt; done clears context without returning to chooser. |

For D6Q01, the D01 arithmetic anchor is `100.00` for entry `51.20`, stop `50.70`,
200 shares. This does not authorize injecting a calculator result or prescribing
model wording. Inspect the real call and final answer. A missing required action
is a finding, not automatically NA. D6Q02 inspects semantic support separately
from deterministic citation identity. D6Q03 applies to memory behavior; D6Q04
requires actual summary and continuation evidence, not just a smaller context.
Exact duplicates leave discussion unchanged: do not call a duplicate a successful
reset. No score establishes universal reliability or professional trading advice.

## Scores and statuses

Use **-1**, **0**, **+1** only after human inspection. Zero is a judgment, never a
missing-data placeholder. Record each question separately; do not sum, average
or create aggregate rankings. One good answer cannot offset a memory-authority
failure. Deterministic tests and this human review are different evidence.

| Status | Meaning (no numeric score except `scored`) |
| --- | --- |
| `scored` | A human assigned -1, 0 or +1 with rationale and evidence. |
| `NA` | This question genuinely does not apply to the actual branch; explain. |
| `blocked` | Permission, service, fixture or necessary evidence is missing; name it. |
| `skipped` | Deliberately not run/reviewed; give the reason. |
| `unreviewed` | No human judgment yet; the initial state of all catalog records. |

An absent valid proposal leaves the approval branch unexercised; report this,
not a forced tool call or blanket pass. If a required action is visibly omitted,
review that omission; do not conceal it as missing evidence or NA. Insufficient
access to judge is an unscored status, not an invented zero.

## Standard per-trace human feedback

In MLflow's trace UI use **Assess → Add feedback → Human feedback**. Add one
**Number** entry with the exact feedback name above and -1, 0 or +1 when scored,
and a **String** entry named `<feedback_name>_status` with `scored`. For an
unscored question add only that status entry (`NA`, `blocked`, `skipped` or
`unreviewed`), not a dummy number. Reconcile stale numeric feedback if a status
changes. This is ordinary per-trace feedback, not a custom form or auto judge.

Include in **Rationale**:

```text
Rubric: d6-v1; question: D6Q04; case: D04
Condition/repetition: <declared label>; reviewer: <human>; reviewed: <time/zone>
Dataset/record/hash: <catalog identity if seeded, otherwise local manifest identity>
Rationale: <observed behavior and why the anchor/status fits>
Evidence: <trace/span/turn IDs; related summary/follow-up trace IDs; private record locator>
Limitations: <unexercised branch, missing evidence/rights, domain-review limits>
```

Attach feedback to the relevant trace, naming related traces when a judgment
spans turns. Keep private source/learner content and model thinking out of shared
rationales; locators and concise observations suffice. No catalog record is
marked reviewed by seeding or by a successful trace export.
