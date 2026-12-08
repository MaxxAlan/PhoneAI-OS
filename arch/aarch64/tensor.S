/* SPDX-License-Identifier: CC0-1.0 */
.arch armv8-a+simd
.section .text.tensor, "ax"
.balign 16
.global phoneai_dot_i8x32_neon
.type phoneai_dot_i8x32_neon, %function
/* x0 and x1 each point to 32 readable signed bytes. Return exact i32 in w0.
 * Base Advanced SIMD only; no optional DOTPROD instructions. */
phoneai_dot_i8x32_neon:
    ldp q0, q1, [x0]
    ldp q2, q3, [x1]
    smull v4.8h, v0.8b, v2.8b
    smull2 v5.8h, v0.16b, v2.16b
    smull v6.8h, v1.8b, v3.8b
    smull2 v7.8h, v1.16b, v3.16b
    saddlp v4.4s, v4.8h
    saddlp v5.4s, v5.8h
    saddlp v6.4s, v6.8h
    saddlp v7.4s, v7.8h
    add v4.4s, v4.4s, v5.4s
    add v6.4s, v6.4s, v7.4s
    add v4.4s, v4.4s, v6.4s
    addv s4, v4.4s
    fmov w0, s4
    ret
.size phoneai_dot_i8x32_neon, . - phoneai_dot_i8x32_neon
