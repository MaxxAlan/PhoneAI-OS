# Offline validation evidence

Baseline: acd6bb8d4cca647a3785a915bcbda07f835caa29. Previous Actions run 47995673813 completed successfully (read-only status check; no new CI run requested).

Independent cloud host: Linux x86_64, Clang 17.0.0, Python 3, GNU readelf. GitHub DNS resolution failed; no Rust compiler, Cargo, Rust target libraries or QEMU ARM64 found. Source files reconstructed from repository contents and matched against Git blob IDs: arch/aarch64/entry.S (0ac1b52ac329df1bcf4ff24048ff5e3a2599a564), language/tools/locale_policy.py (ccf2ab8f797afe879588e5290e02e83c742d5aec), language/tests/test_locale.py (e712975fcaf7e575ec1d321724885a8a579079b3), all 22 language pack JSON files.

Observed local results:
- AArch64 assembly compile: PASS, ELF machine AArch64, vector section alignment 2048 bytes.
- Python language tests: 7/7 PASS.
- Offline runner shell syntax and host-only execution: PASS.
- Full runner: exit 2 (BLOCKED missing pinned Rust toolchain/target; guest not run).
- Rust host tests, full kernel ELF linking and QEMU boot: NOT RUN locally.

The assembly object is not a complete kernel. No simulated Rust or guest results are substituted for native compilation or emulation. To unblock, provide an execution host with the pinned toolchain and QEMU already installed or a trusted offline installation bundle. CI remains available as a manual fallback when quota returns.
