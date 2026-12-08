# Native AI interaction

Owner-selected NGU-cli reference (private repository; do not redistribute source or credentials). Current CLI is not PhoneAI UI. Port concepts to native typed interfaces: input adapter → intent/planner → context/memory → in-kernel Grew Core-first subsystem → capability broker → real OS service → observed-state verification → checkpoint. No desktop Python/HTTP inference server in guest.

Task record: ID, objective, constraints, scope, budget, deadline, state, tool receipts, next action. Tool request: version, typed arguments, capability token; response: status, error, observed state, artifact reference. Validate independently of model. Scoped file access, settings, diagnostics, camera/audio consent. No arbitrary shell or memory writes. Restart replay avoids duplicate side effects. Native context, retrieved corpus and task horizon reported separately.

NGU is the interaction/task layer, not the expert router or inference engine. Core owns answer/clarify/delegate, Runtime validates the registered expert plan and runs calls in dependency order. NGU supplies approved context, task state and tool receipts; final side effects always pass capability broker and observed-state verification. See [GREW_INTEGRATION](GREW_INTEGRATION.md).
