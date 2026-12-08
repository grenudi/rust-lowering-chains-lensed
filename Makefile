# Thin entry point. The crate is checked by cargo; the data engine is tad (creation-guidelines/tad-engine), a released
# Rust tool; knowledge-base/tables.toml declares the tables and the rules across them.
SHELL := /bin/bash
TAD ?= tad

.PHONY: setup check-rust check canon render verify
setup:            ## install tad from its pinned release (its checksum checked), and its SQL engine
	./knowledge-base/bin/install-tad.sh
	$(TAD) engine
check-rust:       ## what CI runs on the crate
	cargo fmt --check
	cargo clippy --all-targets --locked -- -D warnings
	cargo test --locked
check:            ## every row and every rule across tables
	$(TAD) check
canon:            ## rewrite data/ in canonical form (only when it checks out)
	$(TAD) canon
render:           ## data/ -> docs/
	$(TAD) render
verify: check     ## what CI runs on the base: data valid and canonical, pages fresh
	@before="$$(find knowledge-base/data knowledge-base/docs -type f -print0 | sort -z | xargs -0 sha256sum)"; \
	$(TAD) canon && $(TAD) render || exit 1; \
	after="$$(find knowledge-base/data knowledge-base/docs -type f -print0 | sort -z | xargs -0 sha256sum)"; \
	if [ "$$before" != "$$after" ]; then \
	  echo "data/ or docs/ was not canonical/fresh and has been rewritten. Review and commit:"; \
	  diff <(echo "$$before") <(echo "$$after") || true; exit 1; \
	fi; echo "verify: data canonical, docs fresh"
