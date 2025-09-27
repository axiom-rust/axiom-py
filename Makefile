# Axiom AI Python Bindings Makefile

.PHONY: help install build test clean dev lint format check

help: ## Show this help message
	@echo "Axiom AI Python Bindings - Available Commands:"
	@echo ""
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | sort | awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-15s\033[0m %s\n", $$1, $$2}'

install: ## Install the package in development mode
	maturin develop

build: ## Build the Python wheel
	maturin build

build-release: ## Build the Python wheel in release mode
	maturin build --release

test: ## Run tests
	pytest tests/ -v

test-cov: ## Run tests with coverage
	pytest tests/ -v --cov=axiom_ai --cov-report=html --cov-report=term

lint: ## Run linting
	ruff check .
	mypy axiom_ai/

format: ## Format code
	black .
	isort .
	ruff check --fix .

check: lint test ## Run all checks (lint + test)

clean: ## Clean build artifacts
	rm -rf target/
	rm -rf dist/
	rm -rf build/
	rm -rf *.egg-info/
	find . -type d -name __pycache__ -exec rm -rf {} +
	find . -type f -name "*.pyc" -delete

dev: install ## Set up development environment
	pip install -e ".[dev]"

ci: ## Run CI checks
	cargo check
	cargo test
	pytest tests/ -v
	ruff check .
	mypy axiom_ai/

# Documentation
docs: ## Build documentation
	@echo "Documentation building not yet implemented"

# Publishing
publish-test: ## Publish to test PyPI
	maturin build --release
	twine upload --repository testpypi dist/*.whl

publish: ## Publish to PyPI
	maturin build --release
	twine upload dist/*.whl

# Development helpers
watch: ## Watch for changes and rebuild
	@echo "Watching for changes..."
	@while true; do \
		inotifywait -e modify -r src/ python/ tests/ 2>/dev/null && make build; \
	done

# Rust-specific commands
rust-check: ## Check Rust code
	cargo check

rust-test: ## Run Rust tests
	cargo test

rust-clippy: ## Run Rust clippy
	cargo clippy -- -D warnings

rust-fmt: ## Format Rust code
	cargo fmt

# Python-specific commands
python-test: ## Run only Python tests
	pytest tests/ -v

python-lint: ## Run only Python linting
	ruff check .
	mypy axiom_ai/

python-format: ## Format only Python code
	black .
	isort .
	ruff check --fix .
