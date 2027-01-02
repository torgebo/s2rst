.DEFAULT_GOAL := help

.PHONY: help
help: ## Show this help (the default target)
	@awk 'BEGIN {FS = ":.*## "} /^[a-zA-Z][a-zA-Z0-9_-]*:.*## / {printf "  \033[36m%-13s\033[0m %s\n", $$1, $$2}' $(MAKEFILE_LIST)

# The last mypy for Python 3.9 reports fewer kinds of difference than the one the other versions use, so
# there some allowlist entries match nothing. On every other version an unused entry is an error.
STUBTEST_FLAGS = $$(uv run python -c 'import sys; print("--ignore-unused-allowlist" if sys.version_info < (3, 10) else "")')

.PHONY: typecheck
typecheck: ## Type-check the package (mypy) and verify the stub matches the runtime (mypy.stubtest)
	uv run mypy -p s2rst
	uv run python -m mypy.stubtest s2rst._core --ignore-positional-only --allowlist stubtest-allowlist.txt $(STUBTEST_FLAGS)

.PHONY: test
test: ## Sync deps, lint/format-check (ruff), type-check (mypy + stubtest), and run pytest
	uv sync --extra test --group dev
	uv run ruff check .
	uv run ruff format --check .
	$(MAKE) typecheck
	uv run pytest
