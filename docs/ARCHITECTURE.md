# Architecture

Bare-metal ARM64 kernel with LLM inference in EL1 worker context. No Linux/Android/Python guest. Native UI and tools can run isolated EL0 when supported. Model weights are read-only data. URM mediates all resources; HAL/BSP mediates hardware; policy broker mediates actions. UI and essential controls work without AI. Planned APIs: ai_open/submit/poll/cancel/close; task_create/step/resume; capability_invoke; surface_present. Version, bounds-check and authenticate requests. See resource and HAL specs. CLI is diagnostic, not product UI.

## Grew Core-first AI subsystem

Native UI → NGU interaction → Grew Core → validated typed decision (answer / clarify / delegate) → Grew Runtime → Reasoning or registered expert(s) sequentially → Core synthesis → capability broker / verified OS result. Runtime requests all allocation and compute from URM. Native inference kernels execute in EL1 bounded worker context; tool dispatch, personal memory and untrusted parsing should use isolated services wherever possible. No model decision grants privilege. The host Forge/Challenge produces signed, evaluated release artifacts; it is not a guest dependency. See [GREW_INTEGRATION](GREW_INTEGRATION.md).
