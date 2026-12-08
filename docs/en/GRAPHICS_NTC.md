# Neural Texture Compression

Use NVIDIA RTXNTC as preferred research and host asset tooling for correlated material textures, not mandatory mobile runtime. Offline encode latents/decoder weights → hashed manifest → native texture cache → capability-based decoder. NTC on-sample requires compatible shaders; on-load BCn only on compatible GPU. ASTC/ETC2 transcode requires separate implementation; pre-encoded mobile fallback or lossless/raw framebuffer. No bare-metal NTC decoder implemented. Use vector/lossless glyphs for UI text. URM accounts latent, decoded cache, surfaces and staging without double-counting unified RAM. Benchmark NTC against ASTC/ETC2 and raw: image quality, frame time, memory, power and thermal with concurrent LLM. Do not promise desktop VRAM savings on mobile.

https://github.com/NVIDIA-RTX/RTXNTC
https://research.nvidia.com/labs/rtr/neural_texture_compression/
