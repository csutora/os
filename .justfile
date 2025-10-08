check:
    cargo clippy

build:
    cargo build --release

run: build
    clear -x
    qemu-system-aarch64 -machine raspi4b -kernel target/aarch64-unknown-none/release/atlas -serial stdio -display none
