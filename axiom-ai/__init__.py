"""
Axiom AI - Python bindings for AI agent functionality.

This package provides Python bindings for the Axiom AI Rust crates,
offering a clean and efficient interface to AI agent functionality.
"""

# Import core types
from axiom_ai_core_python import (
    Message,
    Conversation,
    AxiomError,
    MemoryItem,
    Memory,
    Tool as CoreTool,
    ToolResult,
)

# Import LLM types
from axiom_ai_llm_python import (
    LlmRequest,
    LlmResponse,
    Usage,
    LlmGateway,
    StreamChunk,
    StreamResponse,
    RetryConfig,
    RateLimitConfig,
    LlmMetrics,
)

# Import agent types
from axiom_ai_agents_python import (
    AgentConfig,
    Agent,
    AgentState,
    ExecutionPlan,
    PlanStep,
    Executor,
    ExecutionResult,
    ExecutionContext,
    SafetyGuard,
    SafetyResult,
    ToolInfo,
    AgentResponse,
)

# Re-export everything for easy access
__all__ = [
    # Core types
    "Message",
    "Conversation",
    "AxiomError",
    "MemoryItem",
    "Memory",
    "CoreTool",
    "ToolResult",
    # LLM types
    "LlmRequest",
    "LlmResponse",
    "Usage",
    "LlmGateway",
    "StreamChunk",
    "StreamResponse",
    "RetryConfig",
    "RateLimitConfig",
    "LlmMetrics",
    # Agent types
    "AgentConfig",
    "Agent",
    "AgentState",
    "ExecutionPlan",
    "PlanStep",
    "Executor",
    "ExecutionResult",
    "ExecutionContext",
    "SafetyGuard",
    "SafetyResult",
    "ToolInfo",
    "AgentResponse",
]

# Version information
__version__ = "0.1.0"
__author__ = "Your Name"
__email__ = "your.email@example.com"
__description__ = "Python bindings for Axiom AI Rust crates"
