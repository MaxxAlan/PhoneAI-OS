/* SPDX-License-Identifier: CC0-1.0 */
ENTRY(_start)
PHDRS {
  text PT_LOAD FLAGS(5);
  data PT_LOAD FLAGS(6);
}
SECTIONS {
  . = 0x40200000;
  __image_start = .;
  .text : ALIGN(4096) { __text_start = .; KEEP(*(.text.boot)) KEEP(*(.text.vectors)) *(.text .text.*) . = ALIGN(4096); __text_end = .; } :text
  .rodata : ALIGN(4096) { __rodata_start = .; *(.rodata .rodata.*) . = ALIGN(4096); __rodata_end = .; } :text
  .data : ALIGN(4096) { *(.data .data.*) *(.got .got.*) } :data
  .bss (NOLOAD) : ALIGN(4096) {
    __bss_start = .;
    *(.bss .bss.*) *(COMMON)
    . = ALIGN(8);
    __bss_end = .;
  } :data
  .stack (NOLOAD) : ALIGN(4096) {
    . += 65536;
    __stack_top = .;
  } :data
  . = ALIGN(4096);
  __image_end = .;
  /DISCARD/ : { *(.comment) *(.eh_frame*) *(.note*) }
}
