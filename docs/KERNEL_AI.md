# Kernel and edge inference

Research baseline: https://github.com/dddimcha/embodiOS commit caad4c870a19d59915b452be0587c7d89a2f49d6 (Apache-2.0). Upstream reports ARM64 QEMU boot, GGUF, transformer, NEON Q4_K/Q8_0; not a PhoneAI result. Audit before importing and retain licenses/notices.

P0: freestanding AArch64 boot, serial, exceptions, MMU, allocator, timer, scheduler and embedded SmolLM fixture. P1: native GUI, read-only model mapping, SMP, cancellation and URM. P2: dedicated PhoneAI model and accelerator dispatch. CPU NEON/scalar baseline, optional DOTPROD/I8MM/SME after feature checks. Validate model offsets/shapes/hash and operators. Share immutable weights across sessions, separate KV; bounded prefill, arena reuse, no LLM in IRQ. No weights or code imported yet.
