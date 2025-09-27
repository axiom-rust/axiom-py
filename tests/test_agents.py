"""
Tests for axiom-ai-agents Python bindings.
"""

import pytest
from axiom_ai_agents_python import (
    AgentConfig, Agent, AgentState, ExecutionPlan, PlanStep,
    Executor, ExecutionResult, ExecutionContext, SafetyGuard,
    SafetyResult, ToolInfo, AgentResponse
)
from axiom_ai_core_python import Message


class TestAgentConfig:
    """Test AgentConfig class functionality."""
    
    def test_agent_config_creation(self):
        """Test basic agent config creation."""
        config = AgentConfig("TestAgent", "A test agent")
        
        assert config.name == "TestAgent"
        assert config.description == "A test agent"
        assert config.system_prompt is None
        assert config.max_iterations == 10
        assert config.temperature == 0.7
        assert config.max_tokens is None
        assert len(config.tools) == 0
    
    def test_agent_config_builder_methods(self):
        """Test agent config builder methods."""
        config = AgentConfig("TestAgent", "A test agent")
        
        config = config.with_system_prompt("You are a helpful assistant.")
        assert config.system_prompt == "You are a helpful assistant."
        
        config = config.with_max_iterations(5)
        assert config.max_iterations == 5
        
        config = config.with_temperature(0.9)
        assert config.temperature == 0.9
        
        config = config.with_max_tokens(200)
        assert config.max_tokens == 200
    
    def test_agent_config_add_tool(self):
        """Test adding tools to agent config."""
        config = AgentConfig("TestAgent", "A test agent")
        tool = ToolInfo("search", "Search for information")
        
        config.add_tool(tool)
        assert len(config.tools) == 1
        assert config.tools[0].name == "search"
    
    def test_agent_config_repr(self):
        """Test agent config string representation."""
        config = AgentConfig("TestAgent", "A test agent")
        assert "AgentConfig(name='TestAgent'" in str(config)


class TestAgent:
    """Test Agent class functionality."""
    
    def test_agent_creation(self):
        """Test basic agent creation."""
        config = AgentConfig("TestAgent", "A test agent")
        agent = Agent(config)
        
        assert agent.get_config().name == "TestAgent"
        assert isinstance(agent.get_state(), AgentState)
    
    def test_agent_process_message(self):
        """Test agent message processing."""
        config = AgentConfig("TestAgent", "A test agent")
        agent = Agent(config)
        
        message = Message.user("Hello")
        response = agent.process_message(message)
        
        assert isinstance(response, AgentResponse)
        assert isinstance(response.message, Message)
        assert isinstance(response.execution_plan, ExecutionPlan)
    
    def test_agent_repr(self):
        """Test agent string representation."""
        config = AgentConfig("TestAgent", "A test agent")
        agent = Agent(config)
        assert "Agent(name='TestAgent'" in str(agent)


class TestAgentState:
    """Test AgentState class functionality."""
    
    def test_agent_state_creation(self):
        """Test basic agent state creation."""
        state = AgentState()
        
        assert state.status == "idle"
        assert state.current_iteration == 0
        assert isinstance(state.conversation, Conversation)
        assert isinstance(state.memory, Memory)
    
    def test_agent_state_status_checks(self):
        """Test agent state status check methods."""
        state = AgentState()
        
        assert state.is_idle()
        assert not state.is_running()
        assert not state.is_finished()
        assert not state.is_error()
        
        state.set_status("running")
        assert not state.is_idle()
        assert state.is_running()
        
        state.set_status("finished")
        assert state.is_finished()
        
        state.set_status("error")
        assert state.is_error()
    
    def test_agent_state_increment_iteration(self):
        """Test incrementing agent state iteration."""
        state = AgentState()
        assert state.current_iteration == 0
        
        state.increment_iteration()
        assert state.current_iteration == 1
        
        state.increment_iteration()
        assert state.current_iteration == 2
    
    def test_agent_state_repr(self):
        """Test agent state string representation."""
        state = AgentState()
        assert "AgentState(status='idle'" in str(state)


class TestExecutionPlan:
    """Test ExecutionPlan class functionality."""
    
    def test_execution_plan_creation(self):
        """Test basic execution plan creation."""
        plan = ExecutionPlan()
        
        assert len(plan.steps) == 0
        assert plan.total_steps == 0
        assert plan.current_step == 0
        assert not plan.is_complete()
    
    def test_execution_plan_add_step(self):
        """Test adding steps to execution plan."""
        plan = ExecutionPlan()
        
        step = PlanStep("step1", "action1", "First step")
        plan.add_step(step)
        
        assert len(plan.steps) == 1
        assert plan.total_steps == 1
        assert plan.current_step == 0
    
    def test_execution_plan_next_step(self):
        """Test getting next step from execution plan."""
        plan = ExecutionPlan()
        
        step1 = PlanStep("step1", "action1", "First step")
        step2 = PlanStep("step2", "action2", "Second step")
        plan.add_step(step1)
        plan.add_step(step2)
        
        next_step = plan.next_step()
        assert next_step is not None
        assert next_step.id == "step1"
        assert plan.current_step == 1
        
        next_step = plan.next_step()
        assert next_step is not None
        assert next_step.id == "step2"
        assert plan.current_step == 2
        
        next_step = plan.next_step()
        assert next_step is None
        assert plan.is_complete()
    
    def test_execution_plan_reset(self):
        """Test resetting execution plan."""
        plan = ExecutionPlan()
        plan.add_step(PlanStep("step1", "action1", "First step"))
        plan.next_step()
        assert plan.current_step == 1
        
        plan.reset()
        assert plan.current_step == 0
    
    def test_execution_plan_repr(self):
        """Test execution plan string representation."""
        plan = ExecutionPlan()
        plan.add_step(PlanStep("step1", "action1", "First step"))
        assert "ExecutionPlan(steps=1" in str(plan)


class TestPlanStep:
    """Test PlanStep class functionality."""
    
    def test_plan_step_creation(self):
        """Test basic plan step creation."""
        step = PlanStep("step1", "action1", "First step")
        
        assert step.id == "step1"
        assert step.action == "action1"
        assert step.description == "First step"
        assert step.tool_name is None
        assert step.parameters is None
        assert step.status == "pending"
    
    def test_plan_step_with_tool(self):
        """Test plan step with tool configuration."""
        step = PlanStep("step1", "action1", "First step")
        parameters = {"query": "test"}
        
        step = step.with_tool("search", parameters)
        assert step.tool_name == "search"
        assert step.parameters == parameters
    
    def test_plan_step_status_methods(self):
        """Test plan step status methods."""
        step = PlanStep("step1", "action1", "First step")
        
        assert step.is_pending()
        assert not step.is_completed()
        assert not step.is_failed()
        
        step.mark_completed()
        assert not step.is_pending()
        assert step.is_completed()
        assert not step.is_failed()
        
        step.mark_failed()
        assert not step.is_pending()
        assert not step.is_completed()
        assert step.is_failed()
    
    def test_plan_step_repr(self):
        """Test plan step string representation."""
        step = PlanStep("step1", "action1", "First step")
        assert "PlanStep(id='step1', action='action1'" in str(step)


class TestExecutor:
    """Test Executor class functionality."""
    
    def test_executor_creation(self):
        """Test basic executor creation."""
        executor = Executor()
        assert isinstance(executor, Executor)
    
    def test_executor_execute_step(self):
        """Test executing a step."""
        executor = Executor()
        step = PlanStep("step1", "action1", "First step")
        
        result = executor.execute_step(step)
        assert isinstance(result, ExecutionResult)
        assert result.step_id == "step1"
        assert result.success is True
    
    def test_executor_repr(self):
        """Test executor string representation."""
        executor = Executor()
        assert "Executor()" in str(executor)


class TestExecutionResult:
    """Test ExecutionResult class functionality."""
    
    def test_execution_result_creation(self):
        """Test basic execution result creation."""
        result = ExecutionResult("step1", "Success", True)
        
        assert result.step_id == "step1"
        assert result.result == "Success"
        assert result.success is True
        assert result.error is None
    
    def test_execution_result_with_error(self):
        """Test execution result with error."""
        result = ExecutionResult("step1", "Success", True)
        result = result.with_error("Something went wrong")
        
        assert result.success is False
        assert result.error == "Something went wrong"
    
    def test_execution_result_repr(self):
        """Test execution result string representation."""
        success_result = ExecutionResult("step1", "Success", True)
        assert "ExecutionResult(step='step1', success=True)" in str(success_result)
        
        error_result = ExecutionResult("step1", "Success", True).with_error("Error")
        assert "ExecutionResult(step='step1', success=False" in str(error_result)


class TestExecutionContext:
    """Test ExecutionContext class functionality."""
    
    def test_execution_context_creation(self):
        """Test basic execution context creation."""
        context = ExecutionContext("agent1", "session1")
        
        assert context.agent_id == "agent1"
        assert context.session_id == "session1"
        assert len(context.variables) == 0
    
    def test_execution_context_variables(self):
        """Test execution context variable management."""
        context = ExecutionContext("agent1", "session1")
        
        context.set_variable("key1", "value1")
        assert context.get_variable("key1") == "value1"
        assert context.get_variable("nonexistent") is None
    
    def test_execution_context_repr(self):
        """Test execution context string representation."""
        context = ExecutionContext("agent1", "session1")
        assert "ExecutionContext(agent='agent1', session='session1'" in str(context)


class TestSafetyGuard:
    """Test SafetyGuard class functionality."""
    
    def test_safety_guard_creation(self):
        """Test basic safety guard creation."""
        guard = SafetyGuard()
        assert isinstance(guard, SafetyGuard)
    
    def test_safety_guard_check_message(self):
        """Test safety guard message checking."""
        guard = SafetyGuard()
        message = Message.user("Hello")
        
        result = guard.check_message(message)
        assert isinstance(result, SafetyResult)
        assert result.is_safe is True
    
    def test_safety_guard_check_plan(self):
        """Test safety guard plan checking."""
        guard = SafetyGuard()
        plan = ExecutionPlan()
        
        result = guard.check_plan(plan)
        assert isinstance(result, SafetyResult)
        assert result.is_safe is True
    
    def test_safety_guard_repr(self):
        """Test safety guard string representation."""
        guard = SafetyGuard()
        assert "SafetyGuard()" in str(guard)


class TestSafetyResult:
    """Test SafetyResult class functionality."""
    
    def test_safety_result_creation(self):
        """Test basic safety result creation."""
        result = SafetyResult(True, "Safe message")
        
        assert result.is_safe is True
        assert result.message == "Safe message"
        assert len(result.warnings) == 0
    
    def test_safety_result_add_warning(self):
        """Test adding warnings to safety result."""
        result = SafetyResult(True, "Safe message")
        
        result.add_warning("Minor concern")
        assert len(result.warnings) == 1
        assert result.warnings[0] == "Minor concern"
    
    def test_safety_result_repr(self):
        """Test safety result string representation."""
        result = SafetyResult(True, "Safe message")
        assert "SafetyResult(safe=True, message='Safe message')" in str(result)


class TestToolInfo:
    """Test ToolInfo class functionality."""
    
    def test_tool_info_creation(self):
        """Test basic tool info creation."""
        tool = ToolInfo("search", "Search for information")
        
        assert tool.name == "search"
        assert tool.description == "Search for information"
        assert tool.parameters is None
        assert tool.required is False
    
    def test_tool_info_with_parameters(self):
        """Test tool info with parameters."""
        tool = ToolInfo("search", "Search for information")
        parameters = {"query": "string"}
        
        tool = tool.with_parameters(parameters)
        assert tool.parameters == parameters
    
    def test_tool_info_with_required(self):
        """Test tool info with required flag."""
        tool = ToolInfo("search", "Search for information")
        
        tool = tool.with_required(True)
        assert tool.required is True
    
    def test_tool_info_repr(self):
        """Test tool info string representation."""
        tool = ToolInfo("search", "Search for information")
        assert "ToolInfo(name='search', required=False)" in str(tool)


class TestAgentResponse:
    """Test AgentResponse class functionality."""
    
    def test_agent_response_creation(self):
        """Test basic agent response creation."""
        message = Message.assistant("Hello")
        plan = ExecutionPlan()
        response = AgentResponse(message, plan)
        
        assert response.message == message
        assert response.execution_plan == plan
        assert response.metadata is None
    
    def test_agent_response_repr(self):
        """Test agent response string representation."""
        message = Message.assistant("Hello")
        plan = ExecutionPlan()
        response = AgentResponse(message, plan)
        
        assert "AgentResponse(message='Hello'" in str(response)
