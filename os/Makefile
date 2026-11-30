TARGET := riscv64gc-unknown-none-elf
MODE := release
KERNEL_ELF := target/$(TARGET)/$(MODE)/os
KERNEL_BIN := $(KERNEL_ELF).bin
USER_DIR := ../user

SBI ?= opensbi
BOOTLOADER := ../bootloader/$(SBI).bin
KERNEL_ENTRY_PA := 0x80200000

OBJCOPY := rust-objcopy --binary-architecture=riscv64

build: $(KERNEL_BIN)

kernel: user
	@cargo build --release

user:
	@$(MAKE) -C $(USER_DIR) build

$(KERNEL_BIN): kernel
	@$(OBJCOPY) $(KERNEL_ELF) --strip-all -O binary $@

clean:
	@cargo clean

run: build
	@qemu-system-riscv64 \
		-machine virt \
		-nographic \
		-bios $(BOOTLOADER) \
		-device loader,file=$(KERNEL_BIN),addr=$(KERNEL_ENTRY_PA)

.PHONY: build kernel user clean run
