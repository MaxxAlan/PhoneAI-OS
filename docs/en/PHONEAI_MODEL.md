# PhoneAI model architecture — Core-first

PhoneAI uses a modular, Core-first intelligence architecture. The production model family will be designed and trained separately from OS development; no external model project is a required dependency. Core is the default multilingual model, capable of direct general answers, clarification and bounded delegation. Reasoning is a distinct specialist; domain experts may be LLMs, VLMs, ASR/TTS or other modality-specific networks. System modules (training, independent evaluation, runtime) are not neural experts. Do not confuse system-level expert routing with internal neural MoE layers.

## Training and deployment split

Host lab owns training, provenance, candidate checkpoints, independent evaluation and approval. PhoneAI receives only compatible approved tensor artifacts plus graph/tokenizer/operator manifest. Production initialization and training policy will be decided separately; use existing open-weight models as explicitly licensed comparison/bring-up fixtures, not as proof of production readiness. No fixed parameter count or mandatory GGUF format is asserted. Benchmark model capacity and quantization on actual target RAM and operators.

Data: complete typed task trajectories, verified outcomes, VI/EN, direct answer, one/multi-expert, clarification, denial, recovery, cancellation, adversarial inputs, and native phone workflows. Separate source groups across train/dev/locked test. No personal training data by default. SFT first; outcome optimization/RLVR only with independent tested reward and baseline. Quantize after quality evaluation; re-evaluate exported artifact. Model release requires independent approval, signature, rollback, and native inference parity.

Core and relevant expert must pass independent evaluations on identical held-out cases (Core without delegation and expert alone). Integrated OS scenarios are a separate engineering gate, not a substitute for model quality. Native context, retrieval corpus and persistent memory are separate; context window is set by measured memory and tested architecture, not an aspirational number.

Current status: architecture only. No approved production weights, native runtime or device benchmarks have been verified. OS development proceeds with fixtures. See [AI_RUNTIME](AI_RUNTIME.md).

## Personal intelligence capabilities

Training/evaluation targets include understanding explicit vs inferred intent, extracting goal/prerequisite graphs, long-horizon planning and recovery, asking only necessary questions, educational scaffolding, creative iteration, honest reporting of blocked or partial work and personalized context use. Do not train on private user history by default. Evaluate actual task outcomes, transfer and grounded self-correction, not claims of AGI or a model's self-reported confidence.
