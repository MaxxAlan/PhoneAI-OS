/* SPDX-License-Identifier: CC0-1.0 */
.section .text.boot, "ax"
.global _start
.type _start, %function
_start:
    msr daifset, #15
    msr spsel, #1
    ldr x0, =__stack_top
    mov sp, x0
    ldr x0, =__bss_start
    ldr x1, =__bss_end
1:  cmp x0, x1
    b.hs 2f
    str xzr, [x0], #8
    b 1b
2:  bl kernel_main
3:  wfe
    b 3b
.size _start, . - _start

.section .text.vectors, "ax"
.balign 2048
.global vectors
vectors:
    b unexpected
    .balign 128
    b unexpected
    .balign 128
    b unexpected
    .balign 128
    b unexpected
    .balign 128
    b sync_spx
    .balign 128
    b unexpected
    .balign 128
    b unexpected
    .balign 128
    b unexpected
    .balign 128
    b unexpected
    .balign 128
    b unexpected
    .balign 128
    b unexpected
    .balign 128
    b unexpected
    .balign 128
    b unexpected
    .balign 128
    b unexpected
    .balign 128
    b unexpected
    .balign 128
    b unexpected
    .balign 128
sync_spx:
    stp x9, x10, [sp, #-16]!
    mrs x9, esr_el1
    lsr x10, x9, #26
    cmp x10, #0x3c
    b.ne unexpected
    and x10, x9, #0xffff
    cmp x10, #0x42
    b.ne unexpected
    adrp x9, exception_count
    add x9, x9, :lo12:exception_count
    ldr x10, [x9]
    add x10, x10, #1
    str x10, [x9]
    mrs x9, elr_el1
    add x9, x9, #4
    msr elr_el1, x9
    ldp x9, x10, [sp], #16
    eret
unexpected:
    mrs x0, esr_el1
    mrs x1, far_el1
    mrs x2, elr_el1
    mrs x3, spsr_el1
    bl exception_fatal
4:  wfe
    b 4b
