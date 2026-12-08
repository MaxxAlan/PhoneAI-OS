# Architecture

Bare-metal ARM64 kernel with LLM inference in EL1 worker context. No Linux/Android/Python guest. Native UI and tools can run isolated EL0 when supported. Model weights are read-only data. URM mediates all resources; HAL/BSP mediates hardware; policy broker mediates actions. UI and essential controls work without AI. Planned APIs: ai_open/submit/poll/cancel/close; task_create/step/resume; capability_invoke; surface_present. Version, bounds-check and authenticate requests. See resource and HAL specs. CLI is diagnostic, not product UI.
