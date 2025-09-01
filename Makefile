build:
	cargo build --release --target wasm32-wasip2

run:
	./wasmtime-v30.0.2-x86_64-linux/wasmtime wasi.wasm
