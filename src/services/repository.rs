use crate::models::agent::Agent;
use crate::models::task::Task;
use crate::models::user::User;
use crate::models::workflow::Workflow;
use crate::models::workflow_execution::WorkflowExecution;
use crate::{NotPersisted, Persisted};
use rusqlite::Result;

pub trait Repository {
    fn get_workflows(&self, _creator_id: Option<i64>) -> Result<Vec<Workflow<Persisted>>> {
        unimplemented!()
    }
    fn get_one_workflow(&self, _id: i64) -> Result<Workflow<Persisted>> {
        unimplemented!()
    }
    fn create_workflow(&self, _w: Workflow<NotPersisted>) -> Result<Workflow<Persisted>> {
        unimplemented!()
    }
    fn update_workflow_state(&self, _w: Workflow<Persisted>, _new_state: i32) -> Result<()> {
        unimplemented!()
    }
    fn delete_workflow(&self, _workflow_id: i64) -> Result<()> {
        unimplemented!()
    }
    fn get_all_tasks(&self, _id_workflow: i64) -> Result<Vec<Task<Persisted>>> {
        unimplemented!()
    }
    fn create_task(&self, _t: Task<NotPersisted>) -> Result<Task<Persisted>> {
        unimplemented!()
    }
    fn get_next_workflows(&self) -> Result<Vec<Workflow<Persisted>>>;
    fn get_all_finished_tasks(&self) -> Result<Vec<Task<Persisted>>>;
    fn get_all_pointing_tasks(&self, task: &Task<Persisted>) -> Result<Vec<Task<Persisted>>>;
    fn get_all_available_agents(&self) -> Result<Vec<i64>>;
    fn get_all_agents(&self) -> Result<Vec<i64>>;
    fn get_task(&self, id: i64) -> Result<Task<Persisted>>;
    fn get_workflow_root_tasks(&self, workflow_id: i64) -> Result<Vec<Task<Persisted>>>;
    fn set_task_as_running(&self, id: i64) -> Result<()>;
    fn set_task_as_finished_succesfully(&self, task_id: i64) -> Result<()>;
    fn delete_all_agents(&self) -> Result<()> {
        unimplemented!()
    }
    fn set_task_as_error(&self, _task_id: i64) -> Result<()> {
        unimplemented!()
    }
    fn set_workflow_execution_as_failed(&self, _id_workflow: i64, _execution_result: Option<String>) -> Result<()> {
        unimplemented!()
    }
    fn set_agent_as_running(&self, agent_id: i64, task_id: i64, id_workflow: Option<i64>) -> Result<()>;
    fn set_agent_as_idle(&self, agent_id: i64) -> Result<()>;
    fn set_workflow_status_as_running(&self, w: Workflow<Persisted>) -> Result<WorkflowExecution>;
    fn update_workflow_execution_time(&self, id_workflow: i64) -> Result<()>;
    fn delete_task_execution(&self, task_id: i64) -> Result<()>;
    fn delete_workflow_execution(&self, workflow_id: i64) -> Result<()>;
    fn is_workflow_completed(&self, workflow_id: i64) -> Result<bool>;
    fn get_agent(&self, _id: i64) -> Result<Agent<Persisted>> {
        unimplemented!()
    }
    fn get_agent_by_task(&self, _task_id: i64) -> Result<Agent<Persisted>> {
        unimplemented!()
    }
    fn update_agent_state(&self, _agent_id: i64, _state: i32) -> Result<()> {
        unimplemented!()
    }
    fn create_agent(&self, _gt: Agent<NotPersisted>) -> Result<Agent<Persisted>> {
        unimplemented!()
    }
    fn get_all_workflow_executions(&self) -> Result<Vec<WorkflowExecution>> {
        unimplemented!()
    }

    fn set_task_execution_as_finished(&self, _task_id: i64) -> Result<()> {
        unimplemented!()
    }
    fn set_workflow_root_task(&self, _workflow_id: i64, _task_id: i64) -> Result<()> {
        unimplemented!()
    }
    fn set_register_user(&self, _name: Option<String>, _username: Option<String>, _password: Option<String>, _is_admin: bool) -> Result<()> {
        unimplemented!()
    }
    fn get_user_login(&self, _username: Option<String>, _password: Option<String>) -> Result<User> {
        unimplemented!()
    }
    fn get_all_users(&self) -> Result<Vec<User>> {
        unimplemented!()
    }
    fn edit_user(&self, _user_id: i64, _name: Option<String>, _password: Option<String>, _is_admin: bool) -> Result<()> {
        unimplemented!()
    }
    fn edit_task(&self, _task_id: i64, _id_workflow: Option<i64>, _name: Option<String>, _task_filename: Option<String>, _parent_task: Option<i64>) -> Result<()> {
        unimplemented!()
    }
    fn edit_workflow(&self, _workflow_id: i64, _name: Option<String>, _execution_time: Option<i64>, _repeats_every: Option<i64>, _task_root_id: Option<i64>) -> Result<()> {
        unimplemented!()
    }
    fn delete_task(&self, _task_id: i64) -> Result<()> {
        unimplemented!()
    }
    fn delete_user(&self, user_id: i64) -> Result<()>;
}
