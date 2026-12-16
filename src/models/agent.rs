use crate::models::definitions::AgentState;
use crate::{NotPersisted, Persisted};

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Agent<State> {
    state: State,
    name: Option<String>,
    agent_state: AgentState,
    current_workflow_id: Option<i64>,
    current_task_id: Option<i64>,
    task_filename: Option<String>,
    ip: Option<String>,
    port: Option<String>,
}

impl Agent<NotPersisted> {
    pub fn new(
        name: Option<String>,
        agent_state: AgentState,
        current_workflow_id: Option<i64>,
        current_task_id: Option<i64>,
        task_filename: Option<String>,
        ip: Option<String>,
        port: Option<String>,
    ) -> Self {
        Agent {
            state: NotPersisted,
            name,
            agent_state,
            current_workflow_id,
            current_task_id,
            task_filename,
            ip,
            port,
        }
    }

    pub fn persist(self, id: i64) -> Agent<Persisted> {
        Agent {
            state: Persisted { id },
            name: self.name,
            agent_state: self.agent_state,
            current_workflow_id: self.current_workflow_id,
            current_task_id: self.current_task_id,
            task_filename: self.task_filename,
            ip: self.ip,
            port: self.port,
        }
    }
}

impl Agent<Persisted> {
    pub fn id(&self) -> i64 {
        self.state.id
    }
}

impl<State> Agent<State> {
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
    pub fn agent_state(&self) -> AgentState {
        self.agent_state
    }
    pub fn current_workflow_id(&self) -> Option<i64> {
        self.current_workflow_id
    }
    pub fn current_task_id(&self) -> Option<i64> {
        self.current_task_id
    }
    pub fn task_filename(&self) -> Option<&str> {
        self.task_filename.as_deref()
    }
    pub fn ip(&self) -> Option<&str> {
        self.ip.as_deref()
    }
    pub fn port(&self) -> Option<&str> {
        self.port.as_deref()
    }
}
