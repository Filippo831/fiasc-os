build:
	cargo build

	cp ./target/x86_64-unknown-none/debug/kernel ./iso_root/boot/

	xorriso -as mkisofs -R -r -J \
    --efi-boot boot/limine/limine-uefi-cd.bin \
    -efi-boot-part --efi-boot-image --protective-msdos-label \
    iso_root -o fiasc-os.iso


	qemu-system-x86_64 \
    -M q35 \
    -m 256M \
	-vga std \
    -drive if=pflash,format=raw,readonly=on,file=/usr/share/edk2/x64/OVMF_CODE.4m.fd \
    -drive if=pflash,format=raw,file=./OVMF_VARS.4m.fd \
    -cdrom fiasc-os.iso \
    -no-reboot \
    -no-shutdown \
	-serial stdio

