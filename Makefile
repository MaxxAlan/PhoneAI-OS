# SPDX-License-Identifier: CC0-1.0
CLANG ?= clang
LD_LLD ?= ld.lld
QEMU ?= qemu-system-aarch64
BUILD := build
CFLAGS := --target=aarch64-none-elf -march=armv8-a -mgeneral-regs-only -ffreestanding -fno-builtin -fno-stack-protector -fno-pic -O2 -Wall -Wextra -Werror
.PHONY: all boot test clean
all: $(BUILD)/phoneai.elf
$(BUILD):
	mkdir -p $@
$(BUILD)/entry.o: arch/aarch64/entry.S | $(BUILD)
	$(CLANG) $(CFLAGS) -c $< -o $@
$(BUILD)/boot.o: kernel/boot.c | $(BUILD)
	$(CLANG) $(CFLAGS) -c $< -o $@
$(BUILD)/phoneai.elf: $(BUILD)/entry.o $(BUILD)/boot.o boards/qemu-virt/linker.ld
	$(LD_LLD) -T boards/qemu-virt/linker.ld --no-undefined -o $@ $(BUILD)/entry.o $(BUILD)/boot.o
boot: all
	$(QEMU) -machine virt,gic-version=2 -cpu cortex-a53 -m 512M -smp 1 -nographic -monitor none -semihosting-config enable=on,target=native -kernel $(BUILD)/phoneai.elf
test:
	python3 -m unittest discover -s language/tests -v
clean:
	rm -rf $(BUILD)
