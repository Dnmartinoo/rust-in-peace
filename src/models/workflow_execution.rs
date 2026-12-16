use chrono::{DateTime, Utc};

use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct WorkflowExecution {
    pub id: i64,
    pub id_workflow: i64,
    pub state: i64,
    pub time_start: DateTime<Utc>,
    pub time_stop: Option<DateTime<Utc>>,
    pub execution_result: Option<String>,
    pub create_date: DateTime<Utc>,
    pub task_root_id: Option<i64>,
}

impl WorkflowExecution {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: i64,
        id_workflow: i64,
        state: i64,
        time_start: DateTime<Utc>,
        time_stop: Option<DateTime<Utc>>,
        execution_result: Option<String>,
        create_date: DateTime<Utc>,
        task_root_id: Option<i64>,
    ) -> Self {
        WorkflowExecution {
            id,
            id_workflow,
            state,
            time_start,
            time_stop,
            execution_result,
            create_date,
            task_root_id,
        }
    }
}
