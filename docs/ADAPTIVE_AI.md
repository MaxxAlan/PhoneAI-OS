# Adaptive AI

Factory state: approved immutable Core and optional expert releases, empty personal memory, minimal permissions. Optional onboarding preferences. Adaptation layers: session context; explicit corrections/preferences; consented local retrieval with provenance/expiry; bounded routing/resource tuning; optional personalized adapters only after validation. No silent collection or training on private inputs. User can inspect/edit/delete/reset memory. Candidate adapter requires held-out personal/general evaluation, safety/resource non-regression, approval and rollback. Do not change hardware limits or permissions via learning. On-device training not implemented; first release uses memory-based adaptation.

## Controlled model improvement boundary

Runtime adaptation is local memory and validated preferences, not uncontrolled weight mutation. Optional opt-in feedback is separately staged with provenance. An external training environment may train isolated candidates from approved data; an independent evaluator checks held-out quality, per-domain regression, security, RAM/energy and reload. The installed release remains immutable until an approved signed update passes device preflight. No model may rewrite its own evaluator, permissions, kernel or active weights. On-device training remains an optional future experiment with thermal, battery, storage, consent and rollback gates; not required for first release.

## Goal-driven continuity

Opted-in goals, interests, unfinished projects and learning history form a scoped personal knowledge graph. Inferred intent is provisional, not permission. Personal AI proposes useful next steps and may execute authorized work during idle windows. Corrections update plans immediately; deletion invalidates related retrieval and pending work. Optimize for user-defined outcomes and independent capability, not attachment to the AI. See [PERSONAL_INTELLIGENCE](PERSONAL_INTELLIGENCE.md).
