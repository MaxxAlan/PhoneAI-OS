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
    b irq_spx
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

/* Frame ABI: 31 GPRs, ELR, SPSR, padding = 272 bytes. Softfloat only. */
.macro SAVE_FRAME
    sub sp, sp, #272
    stp x0, x1, [sp, #0]
    stp x2, x3, [sp, #16]
    stp x4, x5, [sp, #32]
    stp x6, x7, [sp, #48]
    stp x8, x9, [sp, #64]
    stp x10, x11, [sp, #80]
    stp x12, x13, [sp, #96]
    stp x14, x15, [sp, #112]
    stp x16, x17, [sp, #128]
    stp x18, x19, [sp, #144]
    stp x20, x21, [sp, #160]
    stp x22, x23, [sp, #176]
    stp x24, x25, [sp, #192]
    stp x26, x27, [sp, #208]
    stp x28, x29, [sp, #224]
    str x30, [sp, #240]
    mrs x9, elr_el1
    str x9, [sp, #248]
    mrs x9, spsr_el1
    str x9, [sp, #256]
.endm
sync_spx:
    SAVE_FRAME
    mov x0, sp
    mrs x1, esr_el1
    mrs x2, far_el1
    bl sync_dispatch
    b restore_frame
irq_spx:
    SAVE_FRAME
    mov x0, sp
    bl irq_dispatch
restore_frame:
    mov sp, x0
    ldr x9, [sp, #248]
    msr elr_el1, x9
    ldr x9, [sp, #256]
    msr spsr_el1, x9
    ldp x0, x1, [sp, #0]
    ldp x2, x3, [sp, #16]
    ldp x4, x5, [sp, #32]
    ldp x6, x7, [sp, #48]
    ldp x8, x9, [sp, #64]
    ldp x10, x11, [sp, #80]
    ldp x12, x13, [sp, #96]
    ldp x14, x15, [sp, #112]
    ldp x16, x17, [sp, #128]
    ldp x18, x19, [sp, #144]
    ldp x20, x21, [sp, #160]
    ldp x22, x23, [sp, #176]
    ldp x24, x25, [sp, #192]
    ldp x26, x27, [sp, #208]
    ldp x28, x29, [sp, #224]
    ldr x30, [sp, #240]
    add sp, sp, #272
    eret
unexpected:
    mrs x0, esr_el1
    mrs x1, far_el1
    mrs x2, elr_el1
    mrs x3, spsr_el1
    bl exception_fatal
4:  wfe
    b 4b

.section .text.probes, "ax"
.global probe_read
.global probe_read_fault
probe_read:
probe_read_fault:
    ldr x1, [x0]
    ret
.global probe_write
.global probe_write_fault
probe_write:
probe_write_fault:
    str x1, [x0]
    ret

/* Three tasks: sender, receiver, background. Trap is nonblocking. */
.global task_entry
task_entry:
    ldr x0, [x19]
    add x0, x0, #1
    str x0, [x19]
    cmp x23, #2
    b.eq task_entry
.global task_ipc_trap
task_ipc_trap:
    brk #0x43
    b task_entry
