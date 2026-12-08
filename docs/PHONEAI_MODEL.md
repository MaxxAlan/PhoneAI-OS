# PhoneAI model system — Grew Core-first

Decision: use the owner-selected Grew self-improvement architecture instead of designing an unrelated standalone PhoneAI chatbot. PhoneAI-specific behavior is a Grew release profile, not a separate foundation architecture. Core is the default multilingual model, capable of direct general answers, clarification and bounded delegation. Reasoning is a distinct specialist; domain experts may be LLMs, VLMs, ASR/TTS or other modality-specific networks. System modules (Forge, Challenge, Runtime) are not neural experts. Do not confuse system-level expert routing with internal neural MoE layers.

## Training and deployment split

Host lab owns training, provenance, candidate checkpoints, independent evaluation and approval. PhoneAI receives only compatible approved tensor artifacts plus graph/tokenizer/operator manifest. Follow the project's clean-foundation policy for production candidates; use existing open-weight models only as explicitly licensed comparison/bring-up fixtures, not as a replacement for Grew. No fixed parameter count or mandatory GGUF format is asserted. Benchmark model capacity and quantization on actual target RAM and operators.

Data: complete typed task trajectories, verified outcomes, VI/EN, direct answer, one/multi-expert, clarification, denial, recovery, cancellation, adversarial inputs, and native phone workflows. Separate source groups across train/dev/locked test. No personal training data by default. SFT first; outcome optimization/RLVR only with independent tested reward and baseline. Quantize after quality evaluation; re-evaluate exported artifact. Model release requires independent approval, signature, rollback, and native inference parity.

Core and relevant expert must pass independent evaluations on identical held-out cases (Core without delegation and expert alone). Integrated OS scenarios are a separate engineering gate, not a substitute for model quality. Native context, retrieval corpus and persistent memory are separate; context window is set by measured memory and tested architecture, not an aspirational number.

Current status: Grew is the target architecture. No approved PhoneAI-compatible Grew weights, native runtime or device benchmarks have been verified. See [GREW_INTEGRATION](GREW_INTEGRATION.md).
