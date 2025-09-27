use pyo3::prelude::*;
use pyo3::types::PyDict;
use pyo3_asyncio::tokio::future_into_py;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// Re-export the core types from axiom-ai-core
use axiom_ai_core::*;

/// Python bindings for axiom-ai-core
/// 
/// This module provides Python bindings for the core types and functionality
/// from the axiom-ai-core Rust crate.

// ============================================================================
// Message and MessageRole bindings
// ============================================================================

#[pyclass]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PyMessage {
    #[pyo3(get, set)]
    pub role: String,
    #[pyo3(get, set)]
    pub content: String,
    #[pyo3(get, set)]
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

#[pymethods]
impl PyMessage {
    #[new]
    fn new(role: String, content: String) -> Self {
        Self {
            role,
            content,
            metadata: None,
        }
    }

    #[staticmethod]
    fn system(content: String) -> Self {
        Self {
            role: "system".to_string(),
            content,
            metadata: None,
        }
    }

    #[staticmethod]
    fn user(content: String) -> Self {
        Self {
            role: "user".to_string(),
            content,
            metadata: None,
        }
    }

    #[staticmethod]
    fn assistant(content: String) -> Self {
        Self {
            role: "assistant".to_string(),
            content,
            metadata: None,
        }
    }

    #[staticmethod]
    fn tool(content: String, tool_call_id: Option<String>) -> Self {
        let mut metadata = HashMap::new();
        if let Some(id) = tool_call_id {
            metadata.insert("tool_call_id".to_string(), serde_json::Value::String(id));
        }
        
        Self {
            role: "tool".to_string(),
            content,
            metadata: Some(metadata),
        }
    }

    fn to_dict(&self, py: Python) -> PyResult<PyObject> {
        let dict = PyDict::new(py);
        dict.set_item("role", &self.role)?;
        dict.set_item("content", &self.content)?;
        if let Some(metadata) = &self.metadata {
            dict.set_item("metadata", metadata)?;
        }
        Ok(dict.into())
    }

    fn __repr__(&self) -> String {
        format!("Message(role='{}', content='{}')", self.role, self.content)
    }

    fn __str__(&self) -> String {
        self.__repr__()
    }
}

// ============================================================================
// Conversation bindings
// ============================================================================

#[pyclass]
#[derive(Clone, Debug)]
pub struct PyConversation {
    #[pyo3(get)]
    pub messages: Vec<PyMessage>,
}

#[pymethods]
impl PyConversation {
    #[new]
    fn new() -> Self {
        Self {
            messages: Vec::new(),
        }
    }

    fn add_message(&mut self, message: PyMessage) {
        self.messages.push(message);
    }

    fn add_system_message(&mut self, content: String) {
        self.messages.push(PyMessage::system(content));
    }

    fn add_user_message(&mut self, content: String) {
        self.messages.push(PyMessage::user(content));
    }

    fn add_assistant_message(&mut self, content: String) {
        self.messages.push(PyMessage::assistant(content));
    }

    fn add_tool_message(&mut self, content: String, tool_call_id: Option<String>) {
        self.messages.push(PyMessage::tool(content, tool_call_id));
    }

    fn clear(&mut self) {
        self.messages.clear();
    }

    fn len(&self) -> usize {
        self.messages.len()
    }

    fn is_empty(&self) -> bool {
        self.messages.is_empty()
    }

    fn __len__(&self) -> usize {
        self.len()
    }

    fn __repr__(&self) -> String {
        format!("Conversation(messages={})", self.messages.len())
    }
}

// ============================================================================
// Error handling
// ============================================================================

#[pyclass]
#[derive(Debug)]
pub struct PyAxiomError {
    message: String,
    error_type: String,
}

#[pymethods]
impl PyAxiomError {
    fn __str__(&self) -> String {
        self.message.clone()
    }

    fn __repr__(&self) -> String {
        format!("AxiomError(type='{}', message='{}')", self.error_type, self.message)
    }
}

impl std::fmt::Display for PyAxiomError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for PyAxiomError {}

impl From<anyhow::Error> for PyAxiomError {
    fn from(err: anyhow::Error) -> Self {
        Self {
            message: err.to_string(),
            error_type: "AnyhowError".to_string(),
        }
    }
}

// ============================================================================
// Result type
// ============================================================================

#[pyclass]
#[derive(Debug)]
pub struct PyResult<T> {
    value: Option<T>,
    error: Option<PyAxiomError>,
}

#[pymethods]
impl<T> PyResult<T> {
    fn is_ok(&self) -> bool {
        self.value.is_some()
    }

    fn is_err(&self) -> bool {
        self.error.is_some()
    }

    fn unwrap(&self) -> PyResult<PyObject> {
        if let Some(value) = &self.value {
            // This is a simplified version - in practice you'd need to handle
            // the conversion from T to PyObject properly
            todo!("Implement proper unwrap for PyResult")
        } else if let Some(error) = &self.error {
            todo!("Implement proper error handling for PyResult")
        } else {
            todo!("Handle empty PyResult")
        }
    }
}

// ============================================================================
// Memory types
// ============================================================================

#[pyclass]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PyMemoryItem {
    #[pyo3(get, set)]
    pub id: String,
    #[pyo3(get, set)]
    pub content: String,
    #[pyo3(get, set)]
    pub memory_type: String,
    #[pyo3(get, set)]
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

#[pymethods]
impl PyMemoryItem {
    #[new]
    fn new(id: String, content: String, memory_type: String) -> Self {
        Self {
            id,
            content,
            memory_type,
            metadata: None,
        }
    }

    fn __repr__(&self) -> String {
        format!("MemoryItem(id='{}', type='{}', content='{}')", 
                self.id, self.memory_type, self.content)
    }
}

#[pyclass]
#[derive(Clone, Debug)]
pub struct PyMemory {
    #[pyo3(get)]
    pub items: Vec<PyMemoryItem>,
}

#[pymethods]
impl PyMemory {
    #[new]
    fn new() -> Self {
        Self {
            items: Vec::new(),
        }
    }

    fn add_item(&mut self, item: PyMemoryItem) {
        self.items.push(item);
    }

    fn get_item(&self, id: &str) -> Option<&PyMemoryItem> {
        self.items.iter().find(|item| item.id == id)
    }

    fn remove_item(&mut self, id: &str) -> bool {
        if let Some(pos) = self.items.iter().position(|item| item.id == id) {
            self.items.remove(pos);
            true
        } else {
            false
        }
    }

    fn clear(&mut self) {
        self.items.clear();
    }

    fn len(&self) -> usize {
        self.items.len()
    }

    fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    fn __len__(&self) -> usize {
        self.len()
    }

    fn __repr__(&self) -> String {
        format!("Memory(items={})", self.items.len())
    }
}

// ============================================================================
// Tool types
// ============================================================================

#[pyclass]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PyTool {
    #[pyo3(get, set)]
    pub name: String,
    #[pyo3(get, set)]
    pub description: String,
    #[pyo3(get, set)]
    pub parameters: Option<HashMap<String, serde_json::Value>>,
}

#[pymethods]
impl PyTool {
    #[new]
    fn new(name: String, description: String) -> Self {
        Self {
            name,
            description,
            parameters: None,
        }
    }

    fn __repr__(&self) -> String {
        format!("Tool(name='{}', description='{}')", self.name, self.description)
    }
}

#[pyclass]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PyToolResult {
    #[pyo3(get, set)]
    pub tool_name: String,
    #[pyo3(get, set)]
    pub result: String,
    #[pyo3(get, set)]
    pub success: bool,
    #[pyo3(get, set)]
    pub error: Option<String>,
}

#[pymethods]
impl PyToolResult {
    #[new]
    fn new(tool_name: String, result: String, success: bool) -> Self {
        Self {
            tool_name,
            result,
            success,
            error: None,
        }
    }

    #[staticmethod]
    fn success(tool_name: String, result: String) -> Self {
        Self {
            tool_name,
            result,
            success: true,
            error: None,
        }
    }

    #[staticmethod]
    fn error(tool_name: String, error: String) -> Self {
        Self {
            tool_name,
            result: String::new(),
            success: false,
            error: Some(error),
        }
    }

    fn __repr__(&self) -> String {
        if self.success {
            format!("ToolResult(tool='{}', success=True)", self.tool_name)
        } else {
            format!("ToolResult(tool='{}', success=False, error='{}')", 
                    self.tool_name, self.error.as_deref().unwrap_or("Unknown error"))
        }
    }
}

// ============================================================================
// Module definition
// ============================================================================

#[pymodule]
fn axiom_ai_core_python(py: Python, m: &PyModule) -> PyResult<()> {
    // Add classes
    m.add_class::<PyMessage>()?;
    m.add_class::<PyConversation>()?;
    m.add_class::<PyAxiomError>()?;
    m.add_class::<PyMemoryItem>()?;
    m.add_class::<PyMemory>()?;
    m.add_class::<PyTool>()?;
    m.add_class::<PyToolResult>()?;

    // Add version info
    m.add("__version__", "0.1.0")?;

    Ok(())
}
