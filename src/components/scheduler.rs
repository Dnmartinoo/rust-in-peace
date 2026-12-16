use std::sync::Arc;

use crate::components::task_manager::TaskManager;
use crate::services::db_services::DBServices;

pub struct Scheduler {
    task_manager: TaskManager,
}

pub fn log(input: String) {
    println!("{}", input);
}

impl Default for Scheduler {
    fn default() -> Self {
        Self::new()
    }
}

impl Scheduler {
    pub fn new() -> Self {
        Scheduler {
            task_manager: TaskManager::new(Arc::new(DBServices::new(None))),
        }
    }

    pub fn update(&mut self) {
        self.task_manager.start_current_workflows();
        self.task_manager.tasks_cleanup();
        self.task_manager.check_available_agents();
        self.task_manager.check_alive_agents();
    }
}
