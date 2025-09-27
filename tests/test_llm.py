"""
Tests for axiom-ai-llm Python bindings.
"""

import pytest
from axiom_ai_llm_python import (
    LlmRequest, LlmResponse, Usage, LlmGateway,
    StreamChunk, StreamResponse, RetryConfig, RateLimitConfig, LlmMetrics
)
from axiom_ai_core_python import Message


class TestLlmRequest:
    """Test LlmRequest class functionality."""
    
    def test_llm_request_creation(self):
        """Test basic LLM request creation."""
        messages = [Message.user("Hello")]
        request = LlmRequest(messages, "gpt-3.5-turbo")
        
        assert request.model == "gpt-3.5-turbo"
        assert len(request.messages) == 1
        assert request.temperature is None
        assert request.max_tokens is None
        assert request.stream is False
    
    def test_llm_request_builder_methods(self):
        """Test LLM request builder methods."""
        messages = [Message.user("Hello")]
        request = LlmRequest(messages, "gpt-3.5-turbo")
        
        request = request.with_temperature(0.7)
        assert request.temperature == 0.7
        
        request = request.with_max_tokens(100)
        assert request.max_tokens == 100
        
        request = request.with_streaming(True)
        assert request.stream is True
    
    def test_llm_request_repr(self):
        """Test LLM request string representation."""
        messages = [Message.user("Hello")]
        request = LlmRequest(messages, "gpt-3.5-turbo")
        assert "LlmRequest(model='gpt-3.5-turbo'" in str(request)


class TestLlmResponse:
    """Test LlmResponse class functionality."""
    
    def test_llm_response_creation(self):
        """Test basic LLM response creation."""
        response = LlmResponse("Generated text", "gpt-3.5-turbo")
        
        assert response.content == "Generated text"
        assert response.model == "gpt-3.5-turbo"
        assert response.usage is None
    
    def test_llm_response_repr(self):
        """Test LLM response string representation."""
        response = LlmResponse("Generated text", "gpt-3.5-turbo")
        assert "LlmResponse(model='gpt-3.5-turbo'" in str(response)


class TestUsage:
    """Test Usage class functionality."""
    
    def test_usage_creation(self):
        """Test basic usage creation."""
        usage = Usage(10, 5)
        
        assert usage.prompt_tokens == 10
        assert usage.completion_tokens == 5
        assert usage.total_tokens == 15
    
    def test_usage_repr(self):
        """Test usage string representation."""
        usage = Usage(10, 5)
        assert "Usage(prompt=10, completion=5, total=15)" in str(usage)


class TestLlmGateway:
    """Test LlmGateway class functionality."""
    
    def test_llm_gateway_creation(self):
        """Test basic LLM gateway creation."""
        gateway = LlmGateway()
        assert gateway.provider == "default"
        
        gateway = LlmGateway("openai")
        assert gateway.provider == "openai"
    
    def test_llm_gateway_generate(self):
        """Test LLM gateway generate method."""
        gateway = LlmGateway()
        messages = [Message.user("Hello")]
        request = LlmRequest(messages, "gpt-3.5-turbo")
        
        response = gateway.generate(request)
        assert isinstance(response, LlmResponse)
        assert response.model == "gpt-3.5-turbo"
    
    def test_llm_gateway_repr(self):
        """Test LLM gateway string representation."""
        gateway = LlmGateway("openai")
        assert "LlmGateway(provider='openai')" in str(gateway)


class TestStreamChunk:
    """Test StreamChunk class functionality."""
    
    def test_stream_chunk_creation(self):
        """Test basic stream chunk creation."""
        chunk = StreamChunk("Hello", False)
        
        assert chunk.content == "Hello"
        assert chunk.finished is False
        assert chunk.metadata is None
    
    def test_stream_chunk_repr(self):
        """Test stream chunk string representation."""
        chunk = StreamChunk("Hello", False)
        assert "StreamChunk(content='Hello', finished=False)" in str(chunk)


class TestStreamResponse:
    """Test StreamResponse class functionality."""
    
    def test_stream_response_creation(self):
        """Test basic stream response creation."""
        response = StreamResponse()
        assert len(response.chunks) == 0
    
    def test_stream_response_add_chunk(self):
        """Test adding chunks to stream response."""
        response = StreamResponse()
        
        chunk1 = StreamChunk("Hello", False)
        response.add_chunk(chunk1)
        assert len(response.chunks) == 1
        
        chunk2 = StreamChunk(" world", True)
        response.add_chunk(chunk2)
        assert len(response.chunks) == 2
    
    def test_stream_response_get_content(self):
        """Test getting content from stream response."""
        response = StreamResponse()
        response.add_chunk(StreamChunk("Hello", False))
        response.add_chunk(StreamChunk(" world", True))
        
        content = response.get_content()
        assert content == "Hello world"
    
    def test_stream_response_is_finished(self):
        """Test checking if stream response is finished."""
        response = StreamResponse()
        assert not response.is_finished()
        
        response.add_chunk(StreamChunk("Hello", False))
        assert not response.is_finished()
        
        response.add_chunk(StreamChunk(" world", True))
        assert response.is_finished()


class TestRetryConfig:
    """Test RetryConfig class functionality."""
    
    def test_retry_config_creation(self):
        """Test basic retry config creation."""
        config = RetryConfig()
        
        assert config.max_retries == 3
        assert config.initial_delay_ms == 1000
        assert config.max_delay_ms == 10000
        assert config.backoff_multiplier == 2.0
    
    def test_retry_config_builder_methods(self):
        """Test retry config builder methods."""
        config = RetryConfig()
        
        config = config.with_max_retries(5)
        assert config.max_retries == 5
        
        config = config.with_initial_delay(2000)
        assert config.initial_delay_ms == 2000
        
        config = config.with_max_delay(20000)
        assert config.max_delay_ms == 20000
        
        config = config.with_backoff_multiplier(1.5)
        assert config.backoff_multiplier == 1.5
    
    def test_retry_config_repr(self):
        """Test retry config string representation."""
        config = RetryConfig()
        assert "RetryConfig(max_retries=3" in str(config)


class TestRateLimitConfig:
    """Test RateLimitConfig class functionality."""
    
    def test_rate_limit_config_creation(self):
        """Test basic rate limit config creation."""
        config = RateLimitConfig()
        
        assert config.requests_per_minute == 60
        assert config.tokens_per_minute == 10000
        assert config.burst_size == 10
    
    def test_rate_limit_config_builder_methods(self):
        """Test rate limit config builder methods."""
        config = RateLimitConfig()
        
        config = config.with_requests_per_minute(120)
        assert config.requests_per_minute == 120
        
        config = config.with_tokens_per_minute(20000)
        assert config.tokens_per_minute == 20000
        
        config = config.with_burst_size(20)
        assert config.burst_size == 20
    
    def test_rate_limit_config_repr(self):
        """Test rate limit config string representation."""
        config = RateLimitConfig()
        assert "RateLimitConfig(requests=60/min" in str(config)


class TestLlmMetrics:
    """Test LlmMetrics class functionality."""
    
    def test_llm_metrics_creation(self):
        """Test basic LLM metrics creation."""
        metrics = LlmMetrics()
        
        assert metrics.total_requests == 0
        assert metrics.successful_requests == 0
        assert metrics.failed_requests == 0
        assert metrics.total_tokens == 0
        assert metrics.average_latency_ms == 0.0
    
    def test_llm_metrics_success_rate(self):
        """Test LLM metrics success rate calculation."""
        metrics = LlmMetrics()
        assert metrics.success_rate() == 0.0
        
        metrics.add_request(True, 100, 1000.0)
        assert metrics.success_rate() == 1.0
        
        metrics.add_request(False, 50, 2000.0)
        assert metrics.success_rate() == 0.5
    
    def test_llm_metrics_add_request(self):
        """Test adding requests to metrics."""
        metrics = LlmMetrics()
        
        metrics.add_request(True, 100, 1000.0)
        assert metrics.total_requests == 1
        assert metrics.successful_requests == 1
        assert metrics.failed_requests == 0
        assert metrics.total_tokens == 100
        assert metrics.average_latency_ms == 1000.0
        
        metrics.add_request(False, 50, 2000.0)
        assert metrics.total_requests == 2
        assert metrics.successful_requests == 1
        assert metrics.failed_requests == 1
        assert metrics.total_tokens == 150
    
    def test_llm_metrics_reset(self):
        """Test resetting metrics."""
        metrics = LlmMetrics()
        metrics.add_request(True, 100, 1000.0)
        assert metrics.total_requests == 1
        
        metrics.reset()
        assert metrics.total_requests == 0
        assert metrics.successful_requests == 0
        assert metrics.failed_requests == 0
        assert metrics.total_tokens == 0
        assert metrics.average_latency_ms == 0.0
    
    def test_llm_metrics_repr(self):
        """Test LLM metrics string representation."""
        metrics = LlmMetrics()
        metrics.add_request(True, 100, 1000.0)
        assert "LlmMetrics(requests=1" in str(metrics)
