# Quick Start Guide - Axiom AI Python Bindings

## Installation

### Prerequisites
- Python 3.8 or higher
- Rust 1.70 or higher
- Maturin (for building)

### Install Maturin
```bash
pip install maturin
```

### Build and Install
```bash
# Clone the repository
git clone https://github.com/your-username/axiom-ai-python.git
cd axiom-ai-python

# Build and install in development mode
maturin develop

# Or build a wheel
maturin build
pip install target/wheels/*.whl
```

## Basic Usage

### 1. Core Types

```python
from axiom_ai import Message, Conversation, Memory, MemoryItem

# Create messages
system_msg = Message.system("You are a helpful AI assistant.")
user_msg = Message.user("Hello, how are you?")
assistant_msg = Message.assistant("I'm doing well, thank you!")

# Create a conversation
conversation = Conversation()
conversation.add_message(system_msg)
conversation.add_message(user_msg)
conversation.add_message(assistant_msg)

print(f"Conversation length: {len(conversation)}")

# Create memory
memory = Memory()
memory.add_item(MemoryItem(
    id="user_preference_1",
    content="User prefers concise responses",
    memory_type="preference"
))
```

### 2. LLM Integration

```python
from axiom_ai import LlmGateway, LlmRequest, LlmResponse

# Create LLM gateway
gateway = LlmGateway("openai")

# Create a request
messages = [
    Message.system("You are a helpful assistant."),
    Message.user("What is Python?")
]

request = LlmRequest(messages, "gpt-3.5-turbo")
request = request.with_temperature(0.7).with_max_tokens(100)

# Generate response
response = gateway.generate(request)
print(f"Response: {response.content}")
```

### 3. Agent Usage

```python
from axiom_ai import Agent, AgentConfig, ToolInfo

# Create agent configuration
config = AgentConfig(
    name="HelpfulAgent",
    description="A helpful AI agent"
)
config = config.with_system_prompt("You are a helpful AI assistant.")
config = config.with_temperature(0.7).with_max_iterations(5)

# Add tools
config.add_tool(ToolInfo(
    name="search",
    description="Search for information"
))

# Create agent
agent = Agent(config)

# Process a message
message = Message.user("Can you help me with Python?")
response = agent.process_message(message)

print(f"Agent response: {response.message.content}")
```

### 4. Async Usage

```python
import asyncio
from axiom_ai import Agent, Message

async def async_example():
    # Create agent
    config = AgentConfig("AsyncAgent", "An async agent")
    agent = Agent(config)
    
    # Process message asynchronously
    message = Message.user("Hello from async!")
    response = await agent.process_message_async(message)
    
    print(f"Async response: {response.message.content}")

# Run async example
asyncio.run(async_example())
```

### 5. Streaming

```python
from axiom_ai import LlmGateway, LlmRequest, StreamChunk

# Create streaming request
gateway = LlmGateway("openai")
messages = [Message.user("Tell me a story")]
request = LlmRequest(messages, "gpt-3.5-turbo")
request = request.with_streaming(True)

# Get streaming response
chunks = gateway.generate_stream(request)
for chunk in chunks:
    print(chunk.content, end="", flush=True)
    if chunk.finished:
        print("\n[Stream finished]")
```

### 6. Memory Management

```python
from axiom_ai import Memory, MemoryItem, Agent

# Create memory
memory = Memory()
memory.add_item(MemoryItem(
    id="context_1",
    content="User is working on a Python project",
    memory_type="context"
))

# Create agent with memory
config = AgentConfig("MemoryAgent", "Agent with memory")
agent = Agent(config)

# Access agent state and memory
state = agent.get_state()
state.memory = memory

print(f"Agent memory items: {len(state.memory)}")
```

### 7. Tool Integration

```python
from axiom_ai import ToolInfo, Tool, ToolResult

# Define a tool
tool = Tool("search", "Search for information")
tool_info = ToolInfo("search", "Search for information")

# Create tool result
result = ToolResult.success("search", "Found 10 results")
print(f"Tool result: {result}")

# Add tool to agent
config = AgentConfig("ToolAgent", "Agent with tools")
config.add_tool(tool_info)
agent = Agent(config)
```

## Advanced Features

### Error Handling

```python
from axiom_ai import AxiomError

try:
    # Some operation that might fail
    response = agent.process_message(message)
except AxiomError as e:
    print(f"Error: {e}")
    print(f"Error type: {e.error_type}")
```

### Configuration

```python
from axiom_ai import RetryConfig, RateLimitConfig, LlmMetrics

# Retry configuration
retry_config = RetryConfig()
retry_config = retry_config.with_max_retries(5)
retry_config = retry_config.with_initial_delay(1000)

# Rate limiting
rate_config = RateLimitConfig()
rate_config = rate_config.with_requests_per_minute(60)

# Metrics
metrics = LlmMetrics()
metrics.add_request(True, 100, 1000.0)
print(f"Success rate: {metrics.success_rate():.2%}")
```

### Safety and Validation

```python
from axiom_ai import SafetyGuard, SafetyResult

# Create safety guard
guard = SafetyGuard()

# Check message safety
message = Message.user("Some potentially unsafe content")
safety_result = guard.check_message(message)

if safety_result.is_safe:
    print("Message is safe to process")
else:
    print(f"Message unsafe: {safety_result.message}")
    for warning in safety_result.warnings:
        print(f"Warning: {warning}")
```

## Development

### Running Tests

```bash
# Run all tests
make test

# Run specific test file
pytest tests/test_core.py -v

# Run with coverage
make test-cov
```

### Code Quality

```bash
# Run linting
make lint

# Format code
make format

# Run all checks
make check
```

### Building

```bash
# Build in development mode
make install

# Build wheel
make build

# Build for release
make build-release
```

## Troubleshooting

### Common Issues

1. **Import Errors**: Make sure you've built the package with `maturin develop`
2. **Rust Compilation Errors**: Ensure you have Rust 1.70+ installed
3. **Python Version Issues**: The package requires Python 3.8+

### Getting Help

- Check the [Implementation Plan](IMPLEMENTATION_PLAN.md) for detailed information
- Look at the [examples](examples/) directory for more usage examples
- Run the tests to verify your installation

### Performance Tips

- Use async methods for better performance with I/O operations
- Reuse agent instances when possible
- Monitor memory usage with large conversations
- Use streaming for long responses

## Next Steps

1. **Explore Examples**: Check out the examples directory
2. **Read Documentation**: Review the implementation plan
3. **Run Tests**: Verify everything is working
4. **Contribute**: Help improve the bindings

Happy coding with Axiom AI Python bindings! 🚀
