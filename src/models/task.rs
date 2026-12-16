use crate::{NotPersisted, Persisted};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Task<State> {
    state: State,
    id_workflow: Option<i64>,
    name: Option<String>,
    task_filename: Option<String>,
    parent_task: Option<i64>,
    task_execution_state: Option<i64>,
}

impl Task<NotPersisted> {
    pub fn new(
        id_workflow: Option<i64>,
        name: Option<String>,
        task_filename: Option<String>,
        parent_task: Option<i64>,
    ) -> Self {
        Task {
            state: NotPersisted,
            id_workflow,
            name,
            task_filename,
            parent_task,
            task_execution_state: None,
        }
    }

    pub fn persist(self, id: i64) -> Task<Persisted> {
        Task {
            state: Persisted { id },
            id_workflow: self.id_workflow,
            name: self.name,
            task_filename: self.task_filename,
            parent_task: self.parent_task,
            task_execution_state: self.task_execution_state,
        }
    }
}

impl Task<Persisted> {
    pub fn id(&self) -> i64 {
        self.state.id
    }
}

impl<State> Task<State> {
    pub fn id_workflow(&self) -> Option<i64> {
        self.id_workflow
    }
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
    pub fn task_filename(&self) -> Option<&str> {
        self.task_filename.as_deref()
    }
    pub fn parent_task(&self) -> Option<i64> {
        self.parent_task
    }
    pub fn with_execution_state(mut self, task_execution_state: Option<i64>) -> Self {
        self.task_execution_state = task_execution_state;
        self
    }
}