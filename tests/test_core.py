"""
Tests for axiom-ai-core Python bindings.
"""

import pytest
from axiom_ai_core_python import (
    Message, Conversation, Memory, MemoryItem, Tool, ToolResult
)


class TestMessage:
    """Test Message class functionality."""
    
    def test_message_creation(self):
        """Test basic message creation."""
        msg = Message("user", "Hello, world!")
        assert msg.role == "user"
        assert msg.content == "Hello, world!"
        assert msg.metadata is None
    
    def test_message_factory_methods(self):
        """Test message factory methods."""
        system_msg = Message.system("System message")
        assert system_msg.role == "system"
        assert system_msg.content == "System message"
        
        user_msg = Message.user("User message")
        assert user_msg.role == "user"
        assert user_msg.content == "User message"
        
        assistant_msg = Message.assistant("Assistant message")
        assert assistant_msg.role == "assistant"
        assert assistant_msg.content == "Assistant message"
        
        tool_msg = Message.tool("Tool result", "call_123")
        assert tool_msg.role == "tool"
        assert tool_msg.content == "Tool result"
        assert tool_msg.metadata is not None
        assert tool_msg.metadata["tool_call_id"] == "call_123"
    
    def test_message_repr(self):
        """Test message string representation."""
        msg = Message("user", "Hello")
        assert "Message(role='user', content='Hello')" in str(msg)
        assert "Message(role='user', content='Hello')" in repr(msg)


class TestConversation:
    """Test Conversation class functionality."""
    
    def test_conversation_creation(self):
        """Test basic conversation creation."""
        conv = Conversation()
        assert len(conv) == 0
        assert conv.is_empty()
    
    def test_conversation_add_messages(self):
        """Test adding messages to conversation."""
        conv = Conversation()
        
        conv.add_system_message("System message")
        assert len(conv) == 1
        assert conv.messages[0].role == "system"
        
        conv.add_user_message("User message")
        assert len(conv) == 2
        assert conv.messages[1].role == "user"
        
        conv.add_assistant_message("Assistant message")
        assert len(conv) == 3
        assert conv.messages[2].role == "assistant"
    
    def test_conversation_clear(self):
        """Test clearing conversation."""
        conv = Conversation()
        conv.add_user_message("Test message")
        assert len(conv) == 1
        
        conv.clear()
        assert len(conv) == 0
        assert conv.is_empty()
    
    def test_conversation_repr(self):
        """Test conversation string representation."""
        conv = Conversation()
        conv.add_user_message("Test")
        assert "Conversation(messages=1)" in str(conv)


class TestMemory:
    """Test Memory class functionality."""
    
    def test_memory_creation(self):
        """Test basic memory creation."""
        memory = Memory()
        assert len(memory) == 0
        assert memory.is_empty()
    
    def test_memory_add_items(self):
        """Test adding items to memory."""
        memory = Memory()
        
        item1 = MemoryItem("id1", "Content 1", "preference")
        memory.add_item(item1)
        assert len(memory) == 1
        
        item2 = MemoryItem("id2", "Content 2", "context")
        memory.add_item(item2)
        assert len(memory) == 2
    
    def test_memory_get_item(self):
        """Test getting items from memory."""
        memory = Memory()
        item = MemoryItem("test_id", "Test content", "preference")
        memory.add_item(item)
        
        retrieved = memory.get_item("test_id")
        assert retrieved is not None
        assert retrieved.id == "test_id"
        assert retrieved.content == "Test content"
        
        not_found = memory.get_item("nonexistent")
        assert not_found is None
    
    def test_memory_remove_item(self):
        """Test removing items from memory."""
        memory = Memory()
        item = MemoryItem("test_id", "Test content", "preference")
        memory.add_item(item)
        assert len(memory) == 1
        
        removed = memory.remove_item("test_id")
        assert removed is True
        assert len(memory) == 0
        
        removed_again = memory.remove_item("test_id")
        assert removed_again is False
    
    def test_memory_clear(self):
        """Test clearing memory."""
        memory = Memory()
        memory.add_item(MemoryItem("id1", "Content 1", "preference"))
        memory.add_item(MemoryItem("id2", "Content 2", "context"))
        assert len(memory) == 2
        
        memory.clear()
        assert len(memory) == 0
        assert memory.is_empty()


class TestTool:
    """Test Tool class functionality."""
    
    def test_tool_creation(self):
        """Test basic tool creation."""
        tool = Tool("search", "Search for information")
        assert tool.name == "search"
        assert tool.description == "Search for information"
        assert tool.parameters is None
    
    def test_tool_repr(self):
        """Test tool string representation."""
        tool = Tool("search", "Search for information")
        assert "Tool(name='search', description='Search for information')" in str(tool)


class TestToolResult:
    """Test ToolResult class functionality."""
    
    def test_tool_result_creation(self):
        """Test basic tool result creation."""
        result = ToolResult("search", "Search completed", True)
        assert result.tool_name == "search"
        assert result.result == "Search completed"
        assert result.success is True
        assert result.error is None
    
    def test_tool_result_factory_methods(self):
        """Test tool result factory methods."""
        success_result = ToolResult.success("search", "Search completed")
        assert success_result.success is True
        assert success_result.error is None
        
        error_result = ToolResult.error("search", "Search failed")
        assert error_result.success is False
        assert error_result.error == "Search failed"
    
    def test_tool_result_repr(self):
        """Test tool result string representation."""
        success_result = ToolResult.success("search", "Completed")
        assert "ToolResult(tool='search', success=True)" in str(success_result)
        
        error_result = ToolResult.error("search", "Failed")
        assert "ToolResult(tool='search', success=False" in str(error_result)
