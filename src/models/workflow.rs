use crate::{NotPersisted, Persisted};
use serde::{Deserialize, Serialize};
use serde::de::DeserializeOwned;

#[derive(Serialize, Deserialize, Clone)]
#[serde(bound = "State: Serialize + DeserializeOwned + Clone")]
pub struct Workflow<State: Serialize + DeserializeOwned + Clone> {
    state: State,
    name: Option<String>,
    execution_time: Option<i64>,
    repeats_every: Option<i64>,
    creation_date: Option<i64>,
    task_root_id: Option<i64>,
    last_execution: Option<i64>,
    creator_id: Option<i64>,

}

impl Workflow<NotPersisted> {
    pub fn new(
        name: Option<String>,
        execution_time: Option<i64>,
        repeats_every: Option<i64>,
        creation_date: Option<i64>,
        task_root_id: Option<i64>,
        last_execution: Option<i64>,
        creator_id: Option<i64>,
    ) -> Self {
        Workflow {
            state: NotPersisted,
            name,
            execution_time,
            repeats_every,
            creation_date,
            task_root_id,
            last_execution,
            creator_id,
        }
    }

    pub fn persist(self, id: i64) -> Workflow<Persisted> {
        Workflow {
            state: Persisted { id },
            name: self.name,
            execution_time: self.execution_time,
            repeats_every: self.repeats_every,
            creation_date: self.creation_date,
            task_root_id: self.task_root_id,
            last_execution: self.last_execution,
            creator_id: self.creator_id,
        }
    }
}


impl<State: Serialize + DeserializeOwned + Clone> Workflow<State> {
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
    pub fn execution_time(&self) -> Option<i64> {
        self.execution_time
    }
    pub fn repeats_every(&self) -> Option<i64> {
        self.repeats_every
    }
    pub fn creation_date(&self) -> Option<i64> {
        self.creation_date
    }
    pub fn task_root_id(&self) -> Option<i64> {
        self.task_root_id
    }
    pub fn last_execution(&self) -> Option<i64> {
        self.last_execution
    }
    pub fn creator_id(&self) -> Option<i64> {
        self.creator_id
    }

}

impl Workflow<Persisted> {
    pub fn id(&self) -> i64 {
        self.state.id
    }
}
