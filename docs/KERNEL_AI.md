# Kernel and edge inference

Research baseline: https://github.com/dddimcha/embodiOS commit caad4c870a19d59915b452be0587c7d89a2f49d6 (Apache-2.0). Upstream reports ARM64 QEMU boot, GGUF, transformer, NEON Q4_K/Q8_0; not a PhoneAI result. Audit before importing and retain licenses/notices.

P0: freestanding AArch64 boot, serial, exceptions, MMU, allocator, timer, scheduler and embedded SmolLM fixture. P1: native GUI, read-only model mapping, SMP, cancellation and URM. P2: versioned native loader/operator ABI, Core-first execution and accelerator dispatch. CPU NEON/scalar baseline, optional DOTPROD/I8MM/SME after feature checks. Validate model offsets/shapes/hash and operators. Share immutable weights across sessions, separate KV; bounded prefill, arena reuse, no LLM in IRQ. No weights or code imported yet.

GGUF/SmolLM is a boot/inference fixture only. PhoneAI model graphs and tensor layouts are independently versioned; the native loader must not assume .weights is GGUF or infer graph/tokenizer from file names. Implement Rust freestanding/no_std port or audited C ABI bridge; existing host executables/Python do not run inside the kernel. Probe operator compatibility, scalar parity, then NEON and device-specific backends. Separate read-only model pages from bounded mutable per-session state; experts are optional, never silently substituted.

The kernel must boot and expose health/diagnostics with zero model files. Compile a tiny deterministic tensor graph and a synthetic model adapter as fixtures; run scalar/NEON parity and malformed-input tests without trained weights. An optional licensed GGUF model is an inference smoke fixture, never the production model by implication. Native inference availability and product-model readiness are distinct gates.
