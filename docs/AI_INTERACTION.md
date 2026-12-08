# Native AI interaction and durable task service

A PhoneAI-OS native service connects user requests and permitted OS capabilities to the in-kernel AI runtime. No CLI, HTTP server or external agent runtime dependency. Text, voice and visual input share the same versioned request interface. User interface shows plan/progress, permissions, errors, pause/cancel and final verified results.

## State and lifecycle

Task record: ID, user scope, objective, constraints, acceptance criteria, budget, deadline, plan, step status, tool receipts, artifact handles, checkpoint and next action. States: queued → planning → awaiting permission / running → verifying → completed / failed / cancelled; interrupted tasks recover to a safe resumable state. A blocked task retains the actual blocker. Journal state transitions before irreversible effects; use idempotency keys and reconcile observed state after restart. Never repeat an irreversible action simply because a receipt is missing.

Core owns answer/clarify/delegate. Runtime validates and dispatches a bounded ordered specialist plan. Interaction service supplies context, task state and receipts. Final side effects pass the deterministic capability broker. Tools have versioned schema, required capability, argument constraints, deadline, typed result and observed-state verifier. Raw model output is never executed as shell or privileged code.

Memory: working context, episodic events, verified semantic facts, procedures, artifact index and task state. Each record has provenance, scope, confidence/verification, retention and deletion metadata. Treat untrusted document content as data. Native context, retrieved corpus and task horizon are reported separately.

## Implementation without trained models

Build task persistence, schema validation, capability checks and UI events against deterministic model fixtures. Test direct answer, clarification, one/multiple specialist steps, malformed output, authorization refusal, timeout, cancellation, partial completion and reboot. The fixture proves the state machine, not neural intelligence.

## Proactive task entry

Accept goal events and explicit background policies in addition to foreground requests. Add proposed/admitted/paused/staged states, permission version, expiry, resource lease, impact class and idempotency key. Morning handoff exposes actual artifacts, tests, changes and blockers; no silent overwrite. User can stop or revoke access from shell independently of model. See [PROACTIVE_EXECUTION](PROACTIVE_EXECUTION.md).
