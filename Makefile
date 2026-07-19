.PHONY: all build test run combined clean

all: build

build:
	cargo build

test:
	cargo test

run:
	cargo run -- $(VAULT)

combined:
	@printf '# %s\n\n' "$$(head -1 Cargo.toml | sed 's/\[package\]/rustsidian/')" > combined.rs
	@echo '//! Auto-generated from src/*.rs — do not edit directly' >> combined.rs
	@echo >> combined.rs
	@for f in src/main.rs src/notes.rs src/graph.rs src/app.rs src/ui.rs src/legacy.rs; do \
		name="$$(basename "$$f" .rs)"; \
		echo "// ===== $$name.rs =====" >> combined.rs; \
		sed '/^mod /d; /^#![allow(dead_code)]/d' "$$f" >> combined.rs; \
		echo >> combined.rs; \
	done
	@wc -l combined.rs

clean:
	cargo clean
	rm -f combined.rs
