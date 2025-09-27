use pyo3::prelude::*;
use pyo3::types::PyDict;
use pyo3_asyncio::tokio::future_into_py;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// Re-export the core types from axiom-ai-core and axiom-ai-llm
use axiom_ai_core::*;
use axiom_ai_llm::*;

/// Python bindings for axiom-ai-llm
/// 
/// This module provides Python bindings for the LLM functionality
/// from the axiom-ai-llm Rust crate.

// ============================================================================
// LLM Request and Response bindings
// ============================================================================

#[pyclass]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PyLlmRequest {
    #[pyo3(get, set)]
    pub messages: Vec<PyMessage>,
    #[pyo3(get, set)]
    pub model: String,
    #[pyo3(get, set)]
    pub temperature: Option<f64>,
    #[pyo3(get, set)]
    pub max_tokens: Option<u32>,
    #[pyo3(get, set)]
    pub stream: bool,
    #[pyo3(get, set)]
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

#[pymethods]
impl PyLlmRequest {
    #[new]
    fn new(messages: Vec<PyMessage>, model: String) -> Self {
        Self {
            messages,
            model,
            temperature: None,
            max_tokens: None,
            stream: false,
            metadata: None,
        }
    }

    fn with_temperature(mut self, temperature: f64) -> Self {
        self.temperature = Some(temperature);
        self
    }

    fn with_max_tokens(mut self, max_tokens: u32) -> Self {
        self.max_tokens = Some(max_tokens);
        self
    }

    fn with_streaming(mut self, stream: bool) -> Self {
        self.stream = stream;
        self
    }

    fn __repr__(&self) -> String {
        format!("LlmRequest(model='{}', messages={}, stream={})", 
                self.model, self.messages.len(), self.stream)
    }
}

#[pyclass]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PyLlmResponse {
    #[pyo3(get, set)]
    pub content: String,
    #[pyo3(get, set)]
    pub model: String,
    #[pyo3(get, set)]
    pub usage: Option<PyUsage>,
    #[pyo3(get, set)]
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

#[pymethods]
impl PyLlmResponse {
    #[new]
    fn new(content: String, model: String) -> Self {
        Self {
            content,
            model,
            usage: None,
            metadata: None,
        }
    }

    fn __repr__(&self) -> String {
        format!("LlmResponse(model='{}', content='{}')", self.model, self.content)
    }
}

#[pyclass]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PyUsage {
    #[pyo3(get, set)]
    pub prompt_tokens: u32,
    #[pyo3(get, set)]
    pub completion_tokens: u32,
    #[pyo3(get, set)]
    pub total_tokens: u32,
}

#[pymethods]
impl PyUsage {
    #[new]
    fn new(prompt_tokens: u32, completion_tokens: u32) -> Self {
        Self {
            prompt_tokens,
            completion_tokens,
            total_tokens: prompt_tokens + completion_tokens,
        }
    }

    fn __repr__(&self) -> String {
        format!("Usage(prompt={}, completion={}, total={})", 
                self.prompt_tokens, self.completion_tokens, self.total_tokens)
    }
}

// ============================================================================
// LLM Gateway bindings
// ============================================================================

#[pyclass]
#[derive(Clone, Debug)]
pub struct PyLlmGateway {
    // In a real implementation, this would contain the actual gateway
    // For now, we'll use a placeholder
    provider: String,
}

#[pymethods]
impl PyLlmGateway {
    #[new]
    fn new(provider: Option<String>) -> Self {
        Self {
            provider: provider.unwrap_or_else(|| "default".to_string()),
        }
    }

    fn generate(&self, request: PyLlmRequest) -> PyResult<PyLlmResponse> {
        // This is a placeholder implementation
        // In a real implementation, this would call the actual LLM gateway
        Ok(PyLlmResponse::new(
            "Generated response".to_string(),
            request.model.clone(),
        ))
    }

    async fn generate_async(&self, request: PyLlmRequest) -> PyResult<PyLlmResponse> {
        // This is a placeholder implementation
        // In a real implementation, this would call the actual LLM gateway asynchronously
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        Ok(PyLlmResponse::new(
            "Generated async response".to_string(),
            request.model.clone(),
        ))
    }

    fn generate_stream(&self, request: PyLlmRequest) -> PyResult<Vec<PyStreamChunk>> {
        // This is a placeholder implementation
        // In a real implementation, this would return a stream of chunks
        Ok(vec![
            PyStreamChunk::new("Generated".to_string(), false),
            PyStreamChunk::new(" stream".to_string(), false),
            PyStreamChunk::new(" response".to_string(), true),
        ])
    }

    fn __repr__(&self) -> String {
        format!("LlmGateway(provider='{}')", self.provider)
    }
}

// ============================================================================
// Stream types
// ============================================================================

#[pyclass]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PyStreamChunk {
    #[pyo3(get, set)]
    pub content: String,
    #[pyo3(get, set)]
    pub finished: bool,
    #[pyo3(get, set)]
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

#[pymethods]
impl PyStreamChunk {
    #[new]
    fn new(content: String, finished: bool) -> Self {
        Self {
            content,
            finished,
            metadata: None,
        }
    }

    fn __repr__(&self) -> String {
        format!("StreamChunk(content='{}', finished={})", self.content, self.finished)
    }
}

#[pyclass]
#[derive(Clone, Debug)]
pub struct PyStreamResponse {
    chunks: Vec<PyStreamChunk>,
}

#[pymethods]
impl PyStreamResponse {
    #[new]
    fn new() -> Self {
        Self {
            chunks: Vec::new(),
        }
    }

    fn add_chunk(&mut self, chunk: PyStreamChunk) {
        self.chunks.push(chunk);
    }

    fn get_content(&self) -> String {
        self.chunks.iter().map(|chunk| chunk.content.as_str()).collect()
    }

    fn is_finished(&self) -> bool {
        self.chunks.last().map(|chunk| chunk.finished).unwrap_or(false)
    }

    fn __iter__(slf: PyRef<Self>) -> PyResult<PyObject> {
        let chunks = slf.chunks.clone();
        Ok(chunks.into())
    }

    fn __repr__(&self) -> String {
        format!("StreamResponse(chunks={})", self.chunks.len())
    }
}

// ============================================================================
// Configuration types
// ============================================================================

#[pyclass]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PyRetryConfig {
    #[pyo3(get, set)]
    pub max_retries: u32,
    #[pyo3(get, set)]
    pub initial_delay_ms: u64,
    #[pyo3(get, set)]
    pub max_delay_ms: u64,
    #[pyo3(get, set)]
    pub backoff_multiplier: f64,
}

#[pymethods]
impl PyRetryConfig {
    #[new]
    fn new() -> Self {
        Self {
            max_retries: 3,
            initial_delay_ms: 1000,
            max_delay_ms: 10000,
            backoff_multiplier: 2.0,
        }
    }

    fn with_max_retries(mut self, max_retries: u32) -> Self {
        self.max_retries = max_retries;
        self
    }

    fn with_initial_delay(mut self, delay_ms: u64) -> Self {
        self.initial_delay_ms = delay_ms;
        self
    }

    fn with_max_delay(mut self, delay_ms: u64) -> Self {
        self.max_delay_ms = delay_ms;
        self
    }

    fn with_backoff_multiplier(mut self, multiplier: f64) -> Self {
        self.backoff_multiplier = multiplier;
        self
    }

    fn __repr__(&self) -> String {
        format!("RetryConfig(max_retries={}, initial_delay={}ms, max_delay={}ms)", 
                self.max_retries, self.initial_delay_ms, self.max_delay_ms)
    }
}

#[pyclass]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PyRateLimitConfig {
    #[pyo3(get, set)]
    pub requests_per_minute: u32,
    #[pyo3(get, set)]
    pub tokens_per_minute: u32,
    #[pyo3(get, set)]
    pub burst_size: u32,
}

#[pymethods]
impl PyRateLimitConfig {
    #[new]
    fn new() -> Self {
        Self {
            requests_per_minute: 60,
            tokens_per_minute: 10000,
            burst_size: 10,
        }
    }

    fn with_requests_per_minute(mut self, requests: u32) -> Self {
        self.requests_per_minute = requests;
        self
    }

    fn with_tokens_per_minute(mut self, tokens: u32) -> Self {
        self.tokens_per_minute = tokens;
        self
    }

    fn with_burst_size(mut self, burst: u32) -> Self {
        self.burst_size = burst;
        self
    }

    fn __repr__(&self) -> String {
        format!("RateLimitConfig(requests={}/min, tokens={}/min, burst={})", 
                self.requests_per_minute, self.tokens_per_minute, self.burst_size)
    }
}

// ============================================================================
// Metrics
// ============================================================================

#[pyclass]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PyLlmMetrics {
    #[pyo3(get, set)]
    pub total_requests: u64,
    #[pyo3(get, set)]
    pub successful_requests: u64,
    #[pyo3(get, set)]
    pub failed_requests: u64,
    #[pyo3(get, set)]
    pub total_tokens: u64,
    #[pyo3(get, set)]
    pub average_latency_ms: f64,
}

#[pymethods]
impl PyLlmMetrics {
    #[new]
    fn new() -> Self {
        Self {
            total_requests: 0,
            successful_requests: 0,
            failed_requests: 0,
            total_tokens: 0,
            average_latency_ms: 0.0,
        }
    }

    fn success_rate(&self) -> f64 {
        if self.total_requests == 0 {
            0.0
        } else {
            self.successful_requests as f64 / self.total_requests as f64
        }
    }

    fn add_request(&mut self, success: bool, tokens: u64, latency_ms: f64) {
        self.total_requests += 1;
        if success {
            self.successful_requests += 1;
        } else {
            self.failed_requests += 1;
        }
        self.total_tokens += tokens;
        
        // Update average latency using exponential moving average
        if self.total_requests == 1 {
            self.average_latency_ms = latency_ms;
        } else {
            self.average_latency_ms = 0.9 * self.average_latency_ms + 0.1 * latency_ms;
        }
    }

    fn reset(&mut self) {
        self.total_requests = 0;
        self.successful_requests = 0;
        self.failed_requests = 0;
        self.total_tokens = 0;
        self.average_latency_ms = 0.0;
    }

    fn __repr__(&self) -> String {
        format!("LlmMetrics(requests={}, success_rate={:.2}%, tokens={}, avg_latency={:.1}ms)", 
                self.total_requests, self.success_rate() * 100.0, self.total_tokens, self.average_latency_ms)
    }
}

// ============================================================================
// Module definition
// ============================================================================

#[pymodule]
fn axiom_ai_llm_python(py: Python, m: &PyModule) -> PyResult<()> {
    // Add classes
    m.add_class::<PyLlmRequest>()?;
    m.add_class::<PyLlmResponse>()?;
    m.add_class::<PyUsage>()?;
    m.add_class::<PyLlmGateway>()?;
    m.add_class::<PyStreamChunk>()?;
    m.add_class::<PyStreamResponse>()?;
    m.add_class::<PyRetryConfig>()?;
    m.add_class::<PyRateLimitConfig>()?;
    m.add_class::<PyLlmMetrics>()?;

    // Add version info
    m.add("__version__", "0.1.0")?;

    Ok(())
}
