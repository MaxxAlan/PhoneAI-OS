# Architecture-first implementation strategy

Status: design only. Use established architectural patterns to reduce rework rather than importing unrelated products. No dependency on their repositories, executables, models or training progress.

| Reusable pattern | PhoneAI implementation target | Evidence boundary |
|---|---|---|
| Core-first answer/clarify/delegate | Typed, bounded routing contract | Contract/fixture-level validation is not neural routing accuracy |
| Sequential specialist dispatch | Trusted registry and dependency-ordered executor | Deterministic adapters can validate execution; real experts require separately evaluated weights |
| Durable long-horizon tasks | Journaled state, checkpoints, receipts and restart | Test replay and duplicate side effects independently of model |
| Hierarchical memory | User-scoped working, episodic, semantic, procedural and artifact store | Retrieval and persistence tests do not prove native long context |
| Independent evaluation and promotion | Signed immutable artifacts, held-out tests and rollback | Training and checkpoint quality are separate from OS acceptance |
| Native quantized inference | Freestanding scalar/NEON kernels and backend ABI | Reference operator parity precedes actual device measurements |

## Parallel workstreams

| Workstream | First deliverable | Dependency |
|---|---|---|
| Hardware | SoC dossiers, HAL contracts, board manifests | Public documentation and recovery access |
| Kernel | Boot, exception handling, allocator, timers | Generic ARM64 virtual platform |
| Resource | Accounting, admission, QoS, reclaim, thermal mock | HAL mock and allocator contracts |
| UI | Framebuffer, input, compositor, shell | Generic display/input interfaces |
| Interaction | Typed request/decision and durable task state | Fixture model and tool adapters |
| Inference | Operator registry, tensor parser, CPU parity | Tiny deterministic tensor graph |
| Production AI | Trained, independently accepted model release | Separate training schedule; blocks only production AI gates |

Freeze versioned boundaries early; each workstream supplies unit, negative and integration tests. Stage milestones: spec freeze → generic ARM64 boot → concurrent UI/resource stress → fixture task end-to-end → real model parity when available → real board and smartphone acceptance. No claims of hardware or model support without evidence. No OS build or tests have been performed in this documentation phase.

## Product-first parallel work

Add model-independent goal/memory store, permission policy, durable background scheduler and morning results UI to the initial foundation. Build simulated clock, idle/charging/thermal inputs and deterministic task adapter; replay overnight cases and verify artifact receipts. Add learning/creative workflow contracts next. Real planning/semantic ability waits on compatible validated weights, not the OS foundation. Hardware research and URM remain foundational; autonomy is limited by actual resources and authorized tools.
