#!/usr/bin/env python3
"""
Basic usage example for Axiom AI Python bindings.

This example demonstrates how to use the core functionality
of the Axiom AI Python bindings.
"""

import asyncio
from axiom_ai import (
    Message, Conversation, Memory, MemoryItem,
    LlmGateway, LlmRequest, LlmResponse,
    Agent, AgentConfig, ToolInfo
)


async def basic_message_example():
    """Demonstrate basic message handling."""
    print("=== Basic Message Example ===")
    
    # Create messages
    system_msg = Message.system("You are a helpful AI assistant.")
    user_msg = Message.user("Hello, how are you?")
    assistant_msg = Message.assistant("I'm doing well, thank you!")
    
    print(f"System: {system_msg}")
    print(f"User: {user_msg}")
    print(f"Assistant: {assistant_msg}")
    
    # Create a conversation
    conversation = Conversation()
    conversation.add_message(system_msg)
    conversation.add_message(user_msg)
    conversation.add_message(assistant_msg)
    
    print(f"Conversation length: {len(conversation)}")
    print()


async def memory_example():
    """Demonstrate memory functionality."""
    print("=== Memory Example ===")
    
    # Create memory
    memory = Memory()
    
    # Add memory items
    memory.add_item(MemoryItem(
        id="user_preference_1",
        content="User prefers concise responses",
        memory_type="preference"
    ))
    
    memory.add_item(MemoryItem(
        id="conversation_context_1",
        content="User is working on a Python project",
        memory_type="context"
    ))
    
    print(f"Memory items: {len(memory)}")
    for item in memory.items:
        print(f"  - {item}")
    print()


async def llm_example():
    """Demonstrate LLM functionality."""
    print("=== LLM Example ===")
    
    # Create LLM gateway
    gateway = LlmGateway("openai")
    
    # Create a request
    messages = [
        Message.system("You are a helpful assistant."),
        Message.user("What is Python?")
    ]
    
    request = LlmRequest(messages, "gpt-3.5-turbo")
    request = request.with_temperature(0.7).with_max_tokens(100)
    
    print(f"Request: {request}")
    
    # Generate response (placeholder)
    response = gateway.generate(request)
    print(f"Response: {response}")
    print()


async def agent_example():
    """Demonstrate agent functionality."""
    print("=== Agent Example ===")
    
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
    
    print(f"Agent: {agent}")
    print(f"Agent state: {agent.get_state()}")
    
    # Process a message
    message = Message.user("Can you help me with Python?")
    response = agent.process_message(message)
    
    print(f"Agent response: {response}")
    print()


async def main():
    """Run all examples."""
    print("Axiom AI Python Bindings - Basic Usage Examples")
    print("=" * 50)
    
    await basic_message_example()
    await memory_example()
    await llm_example()
    await agent_example()
    
    print("All examples completed!")


if __name__ == "__main__":
    asyncio.run(main())
