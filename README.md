# Axiom AI Python Bindings

Python bindings for the Axiom AI Rust crates, providing a clean and efficient interface to AI agent functionality.

## Overview

This repository contains Python bindings for three core Rust crates:
- `axiom-ai-core` - Core types and functionality
- `axiom-ai-llm` - Language model integration
- `axiom-ai-agents` - AI agent framework

## Installation

```bash
pip install axiom-ai
```

## Quick Start

```python
import asyncio
from axiom_ai import Agent, Message, LlmGateway

async def main():
    # Create a message
    message = Message.user("Hello, world!")
    
    # Set up LLM gateway
    gateway = LlmGateway()
    
    # Create an agent
    agent = Agent(gateway=gateway)
    
    # Process the message
    response = await agent.process_message(message)
    print(response)

if __name__ == "__main__":
    asyncio.run(main())
```

## Repository Structure

```
axiom-ai-python/
├── Cargo.toml                 # Workspace configuration
├── pyproject.toml            # Python package configuration
├── README.md
├── LICENSE
├── axiom-ai-core-python/     # Python bindings for axiom-ai-core
├── axiom-ai-llm-python/      # Python bindings for axiom-ai-llm
├── axiom-ai-agents-python/   # Python bindings for axiom-ai-agents
└── axiom-ai/                 # Main Python package
```

## Development

### Prerequisites

- Rust 1.70+
- Python 3.8+
- Maturin

### Building

```bash
# Install maturin
pip install maturin

# Build in development mode
maturin develop

# Build wheel
maturin build
```

### Testing

```bash
# Run Python tests
pytest

# Run Rust tests
cargo test
```

## License

This project is licensed under the MIT License - see the LICENSE file for details.
