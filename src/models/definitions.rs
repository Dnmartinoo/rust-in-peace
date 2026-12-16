use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[repr(i8)]
pub enum AgentState {
    Unresponsive = -2,
    ErrorRunningTask = -1,
    Idle = 0,
    RunningATask = 1,
    FinishedSuccessfully = 2,
}
impl AgentState {
    pub fn from_i32(value: i32) -> &'static str {
        match value {
            -2 => "UNRESPONSIVE",
            -1 => "ERROR_RUNNING_TASK",
            0 => "IDLE",
            1 => "RUNNING_A_TASK",
            2 => "FINISHED_SUCCESSFULLY",
            _ => "UNKNOWN",
        }
    }
}

impl TryFrom<i64> for AgentState {
    type Error = i64;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            -2 => Ok(AgentState::Unresponsive),
            -1 => Ok(AgentState::ErrorRunningTask),
            0 => Ok(AgentState::Idle),
            1 => Ok(AgentState::RunningATask),
            2 => Ok(AgentState::FinishedSuccessfully),
            _ => Err(value),
        }
    }
}

// Task execution states
pub const TASK_NEVER_EXECUTED: i64 = 0;
pub const TASK_EXECUTING: i64 = 1;
pub const TASK_FINISH_SUCCESSFULLY: i64 = 2;
pub const TASK_FINISHED_ERROR: i64 = 3;

// Workflow States
pub const IDLE: i64 = 0;
pub const FINISHED_SUCCESSFULLY: i64 = 2;
pub const STATE_RUNNING: i64 = 1;
pub const WORKFLOW_FAILED: i64 = 4;
// Constants
pub const QUINCE_MINUTOS_EN_SEGUNDOS: u64 = 900;
pub const TEST_DATABASE_NAME: &str = "test_workflow.db";
