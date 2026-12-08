# Architecture

Bare-metal ARM64 kernel with LLM inference in EL1 worker context. No Linux/Android/Python guest. Native UI and tools can run isolated EL0 when supported. Model weights are read-only data. URM mediates all resources; HAL/BSP mediates hardware; policy broker mediates actions. UI and essential controls work without AI. Planned APIs: ai_open/submit/poll/cancel/close; task_create/step/resume; capability_invoke; surface_present. Version, bounds-check and authenticate requests. See resource and HAL specs. CLI is diagnostic, not product UI.

## Core-first AI subsystem

Native UI → AI interaction service → Core → validated typed decision (answer / clarify / delegate) → native AI runtime → Reasoning or registered specialists sequentially → Core synthesis → capability broker / verified OS result. Runtime requests all allocation and compute from URM. Native inference kernels execute in EL1 bounded worker context; tool dispatch, personal memory and untrusted parsing should use isolated services wherever possible. No model decision grants privilege. Training and independent evaluation take place outside the OS build and supply approved signed artifacts through a versioned interface. See [AI_RUNTIME](AI_RUNTIME.md).

The kernel, hardware support, graphics, resource control and interaction state machine must be testable using deterministic fixtures without a trained model. The AI runtime is model-format agnostic at the API boundary; only registered, supported operator sets can execute. This permits parallel development without creating a dependency on an external agent or training repository.

## Continuous personal intelligence

Personal intelligence service owns per-user goal graph, memory and preference lifecycle. Proactive scheduler consumes authorized goal events and durable task records; requests URM admission for background jobs and invokes AI only as needed. Tool capabilities remain independently enforced. Learning and creative workflows are built on the same task API, with domain-specific verification. Native UI presents morning handoff and permits pause, revoke, review and rollback. Services should be isolated from kernel privilege even though inference primitives run in kernel workers. See [PERSONAL_INTELLIGENCE](PERSONAL_INTELLIGENCE.md), [PROACTIVE_EXECUTION](PROACTIVE_EXECUTION.md).
