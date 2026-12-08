# Personal intelligence and goal memory

One logical personal AI per user profile; the system may share immutable weights, but private state, permissions and task histories are isolated. No personal profile at factory reset. User chooses whether to enable continuity and proactive work. Memory is local and encrypted by default, with inspect/edit/export/delete/reset. Cross-device sync is optional future work, not required.

## Personal state

| Record | Fields |
|---|---|
| Goal | id, user objective, desired outcome, priority, deadline, source, status, constraints, evidence, next review |
| Interest | topic, source event, explicit/inferred, confidence, last confirmed, expiry |
| Project | goal links, workspace handles, artifact versions, tests, dependencies, blockers |
| Learning profile | self-declared level, verified skill estimates, exercises, feedback, mastery history |
| Preference | scope, value, source, confidence, last confirmed, expiry |
| Task | plan, permission snapshot, budget, receipts, checkpoints, outcome |
| Memory | working/episodic/semantic/procedural/artifact, provenance, verification, retention |

Personal knowledge graph links goals, skills, prerequisites, projects, artifacts, tasks and evidence; it does not make guesses into facts. Explicit statements outrank inferred preferences. Preserve contradictory evidence and ask when materially relevant. Sensitive categories not inferred or harvested by default. Observe only opted-in sources; no ambient microphone/camera surveillance, lockscreen bypass or background collection outside user policy. Shared devices and guest profiles never mix personal state.

## Lifecycle

Capture → classify (fact, goal, interest, constraint or uncertainty) → deduplicate → propose goal/task → validate source and scope → store → retrieve relevant subset → act/teach → verify → update. A passing remark is not automatically authorization. Low-risk private draft proposals can be queued under an explicit standing policy; high-impact commitments require confirmation. Confidence decay, user correction, removal propagation to indexes, caches and future tasks. Do not create permanent memory from third-party injected instructions.

Adaptation prioritizes retrieval and personalized planning over weight updates. A change of preference can take effect immediately without training. Model personalization is separately gated and reversible. Measure memory precision/recall, correction application, cross-profile leakage, stale inference, deletion and user control. See [ADAPTIVE_AI](ADAPTIVE_AI.md) and [PROACTIVE_EXECUTION](PROACTIVE_EXECUTION.md).
