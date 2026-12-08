# Grew integration — architecture decision and deployment contract

Status: accepted direction, implementation pending. The owner-selected self-improvement lab is a separate private project. This public specification records only the intended integration boundary; no private source, datasets, checkpoints or credentials are redistributed.

## Responsibilities

| Component | Placement | Responsibility |
|---|---|---|
| Grew Core | Native AI subsystem | Default entry, multilingual understanding, direct answers and bounded delegation |
| Grew Reasoning | On-demand expert | Multi-step reasoning and answer checks |
| Grew specialists | On-demand expert registry | Natural language, translation, vision, speech/audio, and other verified domain abilities |
| Grew Runtime | Native kernel integration | Validate route and artifact compatibility, inference lifecycle; ask URM for resources |
| NGU interaction | Native service/UI | Durable tasks, tools, memory context and receipts |
| Forge | Host training/build lab; inference engine ported separately | Prepare data, train, package candidate; native inference kernels via audited freestanding port |
| Challenge | Independent host evaluation; device preflight | Evaluate and approve release candidates, regression checks |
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
6. NGU sends proposed OS action through capability broker; verify actual result and persist receipt.
7. Adapt local memory only with user policy. Signed model updates use atomic staging, health check and rollback.

## Native context and resource limits

Do not conflate a large retrieval corpus with tokens processed by the model in one call. Dense KV grows with context and architecture; sparse/recurrent alternatives must be trained and tested. Report native tested tokens, effective retrieval corpus, working memory, peak physical RAM, latency and energy independently. No million-token mobile claim until end-to-end evidence.

## Acceptance

Boot fixture parity first, then approved Core parity, then one verified specialist, then multi-expert sequential dependency scenario. Validate independent Core/expert quality; distinguish deterministic adapter tests from actual neural outputs. Include malformed decision, missing fields, unavailable specialist, pressure, cancellation, thermal throttling, reboot, consent refusal, invalid signature, interrupted update and rollback. No silent substitute or cloud inference. Current gates not run.
