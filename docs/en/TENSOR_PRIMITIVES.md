# Native integer tensor primitives

Status: feature branch, compiled assembly instruction-model acceptance passed; Rust integration and full QEMU execution pending.

The first building block computes a 32-element signed INT8 dot product with exact i32 accumulation. The worst positive sum is 524,288, so widening before reduction avoids overflow. ARMv8-A Advanced SIMD assembly uses Q0–Q7 only (caller-saved), SMULL/SMULL2, SAD DLP, vector ADD and ADDV. No optional DOTPROD, I8MM, SVE or SME required. Call only after EL1 FP enablement and exception-context preservation. Rust scalar is the portable reference; packed Q4 uses 16 bytes for 32 values, low nibbles first, high nibbles second, zero point 8. The Q4 wrapper unpacks to a temporary 32-byte buffer; scale metadata and scale application are external and not implemented. This is an integer primitive, not a full GGUF format or quantizer.

## Restricted-host evidence

Run `bash tools/tensor-lab.sh`. Clang assembled the actual 16-instruction NEON routine to an AArch64 ELF object. A bounded Python interpreter executes these compiled opcodes and compares with an independent integer formula: 10,037 INT8 comparisons (extreme, lane-isolation and randomized), 4,096 packed-Q4 fixture comparisons, two negative instruction mutations rejected. Object SHA-256: b8c0893914d83251d2c30040c17710a526bbe688c6a4e57a13ded13992997385.

Q4 unpacking in the local lab is a Python fixture, not execution of the Rust wrapper. The feature branch adds Rust tests and a guest acceptance hook with 2,048 scalar/NEON comparisons per RAM profile. Rust compiler and QEMU remain absent from the restricted host; those tests have not run. No throughput, energy, model accuracy or physical ARM performance claims. Automatic CI remains disabled; main unchanged until full acceptance.
