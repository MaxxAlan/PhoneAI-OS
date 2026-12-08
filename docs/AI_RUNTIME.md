# Native AI runtime — architecture and deployment contract

Status: architecture specification; implementation pending. All components and interfaces belong to the PhoneAI-OS design. No particular external model, training lab or CLI is required.

## Responsibilities

| Component | Placement | Responsibility |
|---|---|---|
| Core | Native AI subsystem | Default entry, multilingual understanding, direct answers and bounded delegation |
| Reasoning | On-demand expert | Multi-step reasoning and answer checks |
| Specialists | On-demand expert registry | Natural language, translation, vision, speech/audio, and other verified domain abilities |
| AI Runtime | Native kernel integration | Validate route and artifact compatibility, inference lifecycle; ask URM for resources |
| AI interaction service | Native service/UI | Durable tasks, tools, memory context and receipts |
| Training/export | Outside OS build | Prepare data, train, package candidate through portable release contract |
| Independent evaluation | Host-side; device preflight | Evaluate and approve release candidates, regression checks |
| URM | Kernel | Deterministic memory, compute, bandwidth, QoS, thermal and energy policy |

## Request contract (proposed, version 1)

Request: request_id, user-scoped context handles, language, objective, deadline, resource budget, allowed capability IDs. Core emits one tagged decision: answer(text), clarify(question), delegate(ordered steps). Each step: stable step ID, registered expert ID, typed objective/args, dependency output references, deadline. Validate size, schema, types, dependencies, count, recursion depth and capability scope before dispatch. No parallel calls within a request in initial implementation. Expert cannot register tools, change route permissions or take over session. On timeout, unsupported operator or missing weights return typed failure; required failure cannot be synthesized as successful completion. Separate user permission from expert authorization.

## Release format (proposed, not implemented)

Manifest: release_id, role_id, architecture revision, graph/ops version, tensor names/shapes/dtypes/offsets, tokenizer revision, context limit, exact digest and signature, memory/scratch estimate, compatible backends, evaluation artifact IDs, model license and rollback compatibility. Tensor blob is data only; no executable payload. Validate overflow, bounds, graph, signature and required operators before mapping. A filename extension is not a model format. Never rename GGUF or safetensors to claim native compatibility. A host export tool must produce verifiable equivalent tensors.

## Boot and execution

1. Boot kernel/HAL/URM and UI even without AI.
2. Validate signed Core release, reserve budget, map immutable weights; expose availability.
3. Process request; Core answers, asks, or proposes ordered expert plan.
4. Runtime validates plan, asks URM for budget and supported backend, loads only needed approved expert.
5. Run bounded cancellable inference, release scratch and idle expert pages; Core synthesizes results.
6. Interaction service sends proposed OS action through capability broker; verify actual result and persist receipt.
7. Adapt local memory only with user policy. Signed model updates use atomic staging, health check and rollback.

## Native context and resource limits

Do not conflate a large retrieval corpus with tokens processed by the model in one call. Dense KV grows with context and architecture; sparse/recurrent alternatives must be trained and tested. Report native tested tokens, effective retrieval corpus, working memory, peak physical RAM, latency and energy independently. No million-token mobile claim until end-to-end evidence.

## Acceptance

Boot fixture parity first, then approved Core parity, then one verified specialist, then multi-expert sequential dependency scenario. Validate independent Core/expert quality; distinguish deterministic adapter tests from actual neural outputs. Include malformed decision, missing fields, unavailable specialist, pressure, cancellation, thermal throttling, reboot, consent refusal, invalid signature, interrupted update and rollback. No silent substitute or cloud inference. Current gates not run.

## Model-independent development interface

Proposed versioned operations: model_probe(manifest), model_load(handle,budget), session_open(model,limits), infer_submit(session,request), infer_poll(job), infer_cancel(job), session_close(session), model_unload(handle). Every call returns a typed status, not a string pretending to succeed. A deterministic fixture backend implements the same interface and emits explicit fixture markers; no production accuracy claims may derive from it. Native CPU/GPU/NPU backends register supported operations, types, memory alignment, cancellation and synchronization constraints. A release cannot register arbitrary executable code through its manifest.

## Background sessions

Request context may originate from an authorized scheduled goal; include user scope, policy/lease version, deadline and remaining budget. Run bounded resumable chunks; release resources while paused. Do not assume the model can resume from text alone: durable task state is external to inference and mutable model state is checkpointed or recomputed as appropriate. Foreground and emergency work preempt background inference. No model output can create a capability or alter the scheduler's hardware limits.
