use crate::Persisted;
use crate::models::task::Task;
use serde::Deserialize;
use serde::Serialize;

#[derive(Serialize)]
pub struct StartTaskMessage {
    pub action: String,
    pub data: StartTaskData,
}

#[derive(Serialize)]
pub struct StartTaskData {
    pub id: i64,
    pub id_workflow: Option<i64>,
    pub name: Option<String>,
    pub task_filename: Option<String>,
}

impl StartTaskMessage {
    pub fn new(task: &Task<Persisted>) -> Self {
        StartTaskMessage {
            action: "START_TASK".to_string(),
            data: StartTaskData {
                id: task.id(),
                id_workflow: task.id_workflow(),
                name: task.name().map(String::from),
                task_filename: task.task_filename().map(String::from),
            },
        }
    }
}

#[derive(Serialize)]
pub struct AgentAliveMessage {
    pub action: String,
    pub data: AgentAliveData,
}

#[derive(Serialize)]
pub struct AgentAliveData {
    pub agent_id: i64,
}

#[derive(Deserialize)]
pub struct AgentAliveResponse {
    pub agent_state: Option<i32>,
    pub logs: Option<String>,
}

impl AgentAliveMessage {
    pub fn new(agent_id: i64) -> Self {
        AgentAliveMessage {
            action: "AGENT_ALIVE".to_string(),
            data: AgentAliveData { agent_id },
        }
    }
}
