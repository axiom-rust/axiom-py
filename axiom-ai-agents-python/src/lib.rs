use pyo3::prelude::*;
use pyo3::types::PyDict;
use pyo3_asyncio::tokio::future_into_py;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// Re-export the core types from all axiom-ai crates
use axiom_ai_core::*;
use axiom_ai_llm::*;
use axiom_ai_agents::*;

/// Python bindings for axiom-ai-agents
/// 
/// This module provides Python bindings for the AI agent functionality
/// from the axiom-ai-agents Rust crate.

// ============================================================================
// Agent and AgentConfig bindings
// ============================================================================

#[pyclass]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PyAgentConfig {
    #[pyo3(get, set)]
    pub name: String,
    #[pyo3(get, set)]
    pub description: String,
    #[pyo3(get, set)]
    pub system_prompt: Option<String>,
    #[pyo3(get, set)]
    pub max_iterations: u32,
    #[pyo3(get, set)]
    pub temperature: f64,
    #[pyo3(get, set)]
    pub max_tokens: Option<u32>,
    #[pyo3(get, set)]
    pub tools: Vec<PyToolInfo>,
    #[pyo3(get, set)]
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

#[pymethods]
impl PyAgentConfig {
    #[new]
    fn new(name: String, description: String) -> Self {
        Self {
            name,
            description,
            system_prompt: None,
            max_iterations: 10,
            temperature: 0.7,
            max_tokens: None,
            tools: Vec::new(),
            metadata: None,
        }
    }

    fn with_system_prompt(mut self, prompt: String) -> Self {
        self.system_prompt = Some(prompt);
        self
    }

    fn with_max_iterations(mut self, max_iterations: u32) -> Self {
        self.max_iterations = max_iterations;
        self
    }

    fn with_temperature(mut self, temperature: f64) -> Self {
        self.temperature = temperature;
        self
    }

    fn with_max_tokens(mut self, max_tokens: u32) -> Self {
        self.max_tokens = Some(max_tokens);
        self
    }

    fn add_tool(&mut self, tool: PyToolInfo) {
        self.tools.push(tool);
    }

    fn __repr__(&self) -> String {
        format!("AgentConfig(name='{}', tools={})", self.name, self.tools.len())
    }
}

#[pyclass]
#[derive(Clone, Debug)]
pub struct PyAgent {
    config: PyAgentConfig,
    state: PyAgentState,
    // In a real implementation, this would contain the actual agent
    // For now, we'll use a placeholder
}

#[pymethods]
impl PyAgent {
    #[new]
    fn new(config: PyAgentConfig) -> Self {
        Self {
            state: PyAgentState::new(),
            config,
        }
    }

    fn process_message(&self, message: PyMessage) -> PyResult<PyAgentResponse> {
        // This is a placeholder implementation
        // In a real implementation, this would process the message through the agent
        Ok(PyAgentResponse::new(
            PyMessage::assistant("Agent response".to_string()),
            PyExecutionPlan::new(),
        ))
    }

    async fn process_message_async(&self, message: PyMessage) -> PyResult<PyAgentResponse> {
        // This is a placeholder implementation
        // In a real implementation, this would process the message asynchronously
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        Ok(PyAgentResponse::new(
            PyMessage::assistant("Async agent response".to_string()),
            PyExecutionPlan::new(),
        ))
    }

    fn get_state(&self) -> &PyAgentState {
        &self.state
    }

    fn get_config(&self) -> &PyAgentConfig {
        &self.config
    }

    fn __repr__(&self) -> String {
        format!("Agent(name='{}', state='{}')", self.config.name, self.state.status)
    }
}

// ============================================================================
// Agent State bindings
// ============================================================================

#[pyclass]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PyAgentState {
    #[pyo3(get, set)]
    pub status: String,
    #[pyo3(get, set)]
    pub current_iteration: u32,
    #[pyo3(get, set)]
    pub conversation: PyConversation,
    #[pyo3(get, set)]
    pub memory: PyMemory,
    #[pyo3(get, set)]
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

#[pymethods]
impl PyAgentState {
    #[new]
    fn new() -> Self {
        Self {
            status: "idle".to_string(),
            current_iteration: 0,
            conversation: PyConversation::new(),
            memory: PyMemory::new(),
            metadata: None,
        }
    }

    fn is_idle(&self) -> bool {
        self.status == "idle"
    }

    fn is_running(&self) -> bool {
        self.status == "running"
    }

    fn is_finished(&self) -> bool {
        self.status == "finished"
    }

    fn is_error(&self) -> bool {
        self.status == "error"
    }

    fn increment_iteration(&mut self) {
        self.current_iteration += 1;
    }

    fn set_status(&mut self, status: String) {
        self.status = status;
    }

    fn __repr__(&self) -> String {
        format!("AgentState(status='{}', iteration={})", self.status, self.current_iteration)
    }
}

// ============================================================================
// Planning bindings
// ============================================================================

#[pyclass]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PyExecutionPlan {
    #[pyo3(get, set)]
    pub steps: Vec<PyPlanStep>,
    #[pyo3(get, set)]
    pub total_steps: usize,
    #[pyo3(get, set)]
    pub current_step: usize,
    #[pyo3(get, set)]
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

#[pymethods]
impl PyExecutionPlan {
    #[new]
    fn new() -> Self {
        Self {
            steps: Vec::new(),
            total_steps: 0,
            current_step: 0,
            metadata: None,
        }
    }

    fn add_step(&mut self, step: PyPlanStep) {
        self.steps.push(step);
        self.total_steps = self.steps.len();
    }

    fn next_step(&mut self) -> Option<&PyPlanStep> {
        if self.current_step < self.total_steps {
            let step = &self.steps[self.current_step];
            self.current_step += 1;
            Some(step)
        } else {
            None
        }
    }

    fn is_complete(&self) -> bool {
        self.current_step >= self.total_steps
    }

    fn reset(&mut self) {
        self.current_step = 0;
    }

    fn __len__(&self) -> usize {
        self.total_steps
    }

    fn __repr__(&self) -> String {
        format!("ExecutionPlan(steps={}, current={})", self.total_steps, self.current_step)
    }
}

#[pyclass]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PyPlanStep {
    #[pyo3(get, set)]
    pub id: String,
    #[pyo3(get, set)]
    pub action: String,
    #[pyo3(get, set)]
    pub description: String,
    #[pyo3(get, set)]
    pub tool_name: Option<String>,
    #[pyo3(get, set)]
    pub parameters: Option<HashMap<String, serde_json::Value>>,
    #[pyo3(get, set)]
    pub status: String,
}

#[pymethods]
impl PyPlanStep {
    #[new]
    fn new(id: String, action: String, description: String) -> Self {
        Self {
            id,
            action,
            description,
            tool_name: None,
            parameters: None,
            status: "pending".to_string(),
        }
    }

    fn with_tool(mut self, tool_name: String, parameters: Option<HashMap<String, serde_json::Value>>) -> Self {
        self.tool_name = Some(tool_name);
        self.parameters = parameters;
        self
    }

    fn mark_completed(&mut self) {
        self.status = "completed".to_string();
    }

    fn mark_failed(&mut self) {
        self.status = "failed".to_string();
    }

    fn is_pending(&self) -> bool {
        self.status == "pending"
    }

    fn is_completed(&self) -> bool {
        self.status == "completed"
    }

    fn is_failed(&self) -> bool {
        self.status == "failed"
    }

    fn __repr__(&self) -> String {
        format!("PlanStep(id='{}', action='{}', status='{}')", self.id, self.action, self.status)
    }
}

// ============================================================================
// Execution bindings
// ============================================================================

#[pyclass]
#[derive(Clone, Debug)]
pub struct PyExecutor {
    // In a real implementation, this would contain the actual executor
    // For now, we'll use a placeholder
}

#[pymethods]
impl PyExecutor {
    #[new]
    fn new() -> Self {
        Self {}
    }

    fn execute_step(&self, step: PyPlanStep) -> PyResult<PyExecutionResult> {
        // This is a placeholder implementation
        // In a real implementation, this would execute the step
        Ok(PyExecutionResult::new(
            step.id.clone(),
            "Step executed successfully".to_string(),
            true,
        ))
    }

    async fn execute_step_async(&self, step: PyPlanStep) -> PyResult<PyExecutionResult> {
        // This is a placeholder implementation
        // In a real implementation, this would execute the step asynchronously
        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
        Ok(PyExecutionResult::new(
            step.id.clone(),
            "Step executed asynchronously".to_string(),
            true,
        ))
    }

    fn __repr__(&self) -> String {
        "Executor()".to_string()
    }
}

#[pyclass]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PyExecutionResult {
    #[pyo3(get, set)]
    pub step_id: String,
    #[pyo3(get, set)]
    pub result: String,
    #[pyo3(get, set)]
    pub success: bool,
    #[pyo3(get, set)]
    pub error: Option<String>,
    #[pyo3(get, set)]
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

#[pymethods]
impl PyExecutionResult {
    #[new]
    fn new(step_id: String, result: String, success: bool) -> Self {
        Self {
            step_id,
            result,
            success,
            error: None,
            metadata: None,
        }
    }

    fn with_error(mut self, error: String) -> Self {
        self.error = Some(error);
        self.success = false;
        self
    }

    fn __repr__(&self) -> String {
        if self.success {
            format!("ExecutionResult(step='{}', success=True)", self.step_id)
        } else {
            format!("ExecutionResult(step='{}', success=False, error='{}')", 
                    self.step_id, self.error.as_deref().unwrap_or("Unknown error"))
        }
    }
}

#[pyclass]
#[derive(Clone, Debug)]
pub struct PyExecutionContext {
    #[pyo3(get)]
    pub agent_id: String,
    #[pyo3(get)]
    pub session_id: String,
    #[pyo3(get)]
    pub variables: HashMap<String, serde_json::Value>,
}

#[pymethods]
impl PyExecutionContext {
    #[new]
    fn new(agent_id: String, session_id: String) -> Self {
        Self {
            agent_id,
            session_id,
            variables: HashMap::new(),
        }
    }

    fn set_variable(&mut self, key: String, value: serde_json::Value) {
        self.variables.insert(key, value);
    }

    fn get_variable(&self, key: &str) -> Option<&serde_json::Value> {
        self.variables.get(key)
    }

    fn __repr__(&self) -> String {
        format!("ExecutionContext(agent='{}', session='{}', variables={})", 
                self.agent_id, self.session_id, self.variables.len())
    }
}

// ============================================================================
// Safety bindings
// ============================================================================

#[pyclass]
#[derive(Clone, Debug)]
pub struct PySafetyGuard {
    // In a real implementation, this would contain the actual safety guard
    // For now, we'll use a placeholder
}

#[pymethods]
impl PySafetyGuard {
    #[new]
    fn new() -> Self {
        Self {}
    }

    fn check_message(&self, message: PyMessage) -> PyResult<PySafetyResult> {
        // This is a placeholder implementation
        // In a real implementation, this would check the message for safety issues
        Ok(PySafetyResult::new(true, "Message is safe".to_string()))
    }

    fn check_plan(&self, plan: PyExecutionPlan) -> PyResult<PySafetyResult> {
        // This is a placeholder implementation
        // In a real implementation, this would check the execution plan for safety issues
        Ok(PySafetyResult::new(true, "Plan is safe".to_string()))
    }

    fn __repr__(&self) -> String {
        "SafetyGuard()".to_string()
    }
}

#[pyclass]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PySafetyResult {
    #[pyo3(get, set)]
    pub is_safe: bool,
    #[pyo3(get, set)]
    pub message: String,
    #[pyo3(get, set)]
    pub warnings: Vec<String>,
    #[pyo3(get, set)]
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

#[pymethods]
impl PySafetyResult {
    #[new]
    fn new(is_safe: bool, message: String) -> Self {
        Self {
            is_safe,
            message,
            warnings: Vec::new(),
            metadata: None,
        }
    }

    fn add_warning(&mut self, warning: String) {
        self.warnings.push(warning);
    }

    fn __repr__(&self) -> String {
        format!("SafetyResult(safe={}, message='{}')", self.is_safe, self.message)
    }
}

// ============================================================================
// Tool Info bindings
// ============================================================================

#[pyclass]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PyToolInfo {
    #[pyo3(get, set)]
    pub name: String,
    #[pyo3(get, set)]
    pub description: String,
    #[pyo3(get, set)]
    pub parameters: Option<HashMap<String, serde_json::Value>>,
    #[pyo3(get, set)]
    pub required: bool,
}

#[pymethods]
impl PyToolInfo {
    #[new]
    fn new(name: String, description: String) -> Self {
        Self {
            name,
            description,
            parameters: None,
            required: false,
        }
    }

    fn with_parameters(mut self, parameters: HashMap<String, serde_json::Value>) -> Self {
        self.parameters = Some(parameters);
        self
    }

    fn with_required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    fn __repr__(&self) -> String {
        format!("ToolInfo(name='{}', required={})", self.name, self.required)
    }
}

// ============================================================================
// Agent Response bindings
// ============================================================================

#[pyclass]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PyAgentResponse {
    #[pyo3(get, set)]
    pub message: PyMessage,
    #[pyo3(get, set)]
    pub execution_plan: PyExecutionPlan,
    #[pyo3(get, set)]
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

#[pymethods]
impl PyAgentResponse {
    #[new]
    fn new(message: PyMessage, execution_plan: PyExecutionPlan) -> Self {
        Self {
            message,
            execution_plan,
            metadata: None,
        }
    }

    fn __repr__(&self) -> String {
        format!("AgentResponse(message='{}', plan_steps={})", 
                self.message.content, self.execution_plan.total_steps)
    }
}

// ============================================================================
// Module definition
// ============================================================================

#[pymodule]
fn axiom_ai_agents_python(py: Python, m: &PyModule) -> PyResult<()> {
    // Add classes
    m.add_class::<PyAgentConfig>()?;
    m.add_class::<PyAgent>()?;
    m.add_class::<PyAgentState>()?;
    m.add_class::<PyExecutionPlan>()?;
    m.add_class::<PyPlanStep>()?;
    m.add_class::<PyExecutor>()?;
    m.add_class::<PyExecutionResult>()?;
    m.add_class::<PyExecutionContext>()?;
    m.add_class::<PySafetyGuard>()?;
    m.add_class::<PySafetyResult>()?;
    m.add_class::<PyToolInfo>()?;
    m.add_class::<PyAgentResponse>()?;

    // Add version info
    m.add("__version__", "0.1.0")?;

    Ok(())
}
