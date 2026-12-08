/* SPDX-License-Identifier: CC0-1.0 */
/* QEMU virt, single core, direct ELF only. Not a phone BSP. */
typedef unsigned long u64;
typedef unsigned int u32;
#define UART ((volatile u32 *)0x09000000UL)
#define DTB ((volatile const unsigned char *)0x40000000UL)

static void uart_putc(char c) {
    while (UART[6] & (1u << 5)) {}
    UART[0] = (u32)(unsigned char)c;
}
static void puts_serial(const char *s) {
    while (*s) {
        if (*s == '\n') uart_putc('\r');
        uart_putc(*s++);
    }
}
static void uart_init(void) {
    UART[12] = 0;
    UART[17] = 0x7ff;
    UART[9] = 13;
    UART[10] = 1;
    UART[11] = 0x70;
    UART[12] = 0x301;
}
static void exit_qemu(u64 status) {
    u64 args[2] = {0x20026UL, status};
    register u64 x0 __asm__("x0") = 0x20;
    register u64 x1 __asm__("x1") = (u64)args;
    __asm__ volatile("hlt #0xf000" : "+r"(x0) : "r"(x1) : "memory");
    for (;;) __asm__ volatile("wfe");
}
void kernel_main(void) {
    uart_init();
    u64 el;
    __asm__ volatile("mrs %0, CurrentEL" : "=r"(el));
    puts_serial("PhoneAI-OS foundation\n");
    if ((el >> 2) != 1 && (el >> 2) != 2) {
        puts_serial("BOOT_FAIL unsupported EL\n");
        exit_qemu(1);
    }
    puts_serial((el >> 2) == 1 ? "ENTRY_EL=1\n" : "ENTRY_EL=2\n");
    if (DTB[0] != 0xd0 || DTB[1] != 0x0d ||
        DTB[2] != 0xfe || DTB[3] != 0xed) {
        puts_serial("BOOT_FAIL DTB magic\n");
        exit_qemu(1);
    }
    puts_serial("DTB_MAGIC_OK\n");
    puts_serial("PHONEAI_BOOT_OK\n");
    exit_qemu(0);
}
