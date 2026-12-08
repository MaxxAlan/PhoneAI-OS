# Dedicated PhoneAI LLM

Build a distinct PhoneAI checkpoint for OS tool use, VI/EN, planning, recovery and user adaptation. Start by benchmarking licensed open-weight edge backbones (0.5–1.5B initial experimental range, not fixed). SmolLM fixture is not product weights. Candidate architecture must match kernel operators and target RAM.

Data: versioned complete task trajectories, verified tool outcomes, failure/replan, authorization denial, cancellation, restart, multilingual and injection cases. Deduplicate, split by scenario/source, protect holdout, record license/provenance. No private user data by default. Baseline → SFT → preference/outcome optimization → optional distillation → Q4/Q5/Q8 GGUF comparison → ARM64 parity → release manifest/rollback. Metrics task success, schema validity, grounded completion, VI/EN, permission bypass, latency, RAM and energy. No model trained yet.
