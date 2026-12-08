# SPDX-License-Identifier: CC0-1.0
CARGO ?= cargo
QEMU ?= qemu-system-aarch64
RAM ?= 512
TARGET := aarch64-unknown-none-softfloat
.PHONY: all boot test clean
all:
	$(CARGO) build --locked --release --target $(TARGET)
	mkdir -p build
	cp target/$(TARGET)/release/phoneai build/phoneai.elf
boot: all
	$(QEMU) -machine virt,gic-version=2 -cpu cortex-a53 -m $(RAM)M -smp 1 -nographic -monitor none -semihosting-config enable=on,target=native -kernel build/phoneai.elf
test:
	$(CARGO) test --locked --lib
	python3 -m unittest discover -s language/tests -v
clean:
	$(CARGO) clean
	rm -rf build
