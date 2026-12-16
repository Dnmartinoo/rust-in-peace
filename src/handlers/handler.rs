use std::sync::Arc;
use crate::Persisted;
use crate::defines::{PAUSE, RESPONSE_OK, START, STOP};
use crate::handlers::action::Action;
use crate::handlers::message_handler::MessageHandler;
use crate::models::agent::Agent;
use crate::models::definitions::AgentState;
use crate::models::task::Task;
use crate::models::workflow::Workflow;
use crate::services::agentic_messages::StartTaskMessage;
use crate::services::log_services;
use crate::services::repository::Repository;
use crate::services::session_service::SessionServices;
use crate::services::tcpservice::TcpService;

pub struct Handler<R: Repository + Send + Sync + 'static> {
    db: Arc<R>,
}

impl<R: Repository + Send + Sync + 'static> Handler<R> {
    pub fn new(db: Arc<R>) -> Self {
        Handler { db }
    }
}

impl<R: Repository + Send + Sync + 'static> MessageHandler for Handler<R> {
    fn handle(&self, action: Action, session: &mut SessionServices) -> String {
        let db_ref = self.db.as_ref();

        match action {
            // Workflows
            Action::GetAllWorkflows => handle_get_all_workflows(db_ref, session),
            Action::GetWorkflow { id } => handle_get_workflow(db_ref, id),
            Action::CreateWorkflow {
                name,
                execution_time,
                repeats_every,
                creation_date,
                task_root_id,
            } => handle_create_workflow(
                db_ref,
                session,
                name,
                execution_time,
                repeats_every,
                creation_date,
                task_root_id,
            ),
            Action::DeleteWorkflow { id } => handle_delete_workflow(db_ref, id),
            Action::StartWorkflow { id } => handle_workflow_state(db_ref, id, START),
            Action::StopWorkflow { id } => handle_workflow_state(db_ref, id, STOP),
            Action::PauseWorkflow { id } => handle_workflow_state(db_ref, id, PAUSE),
            Action::EditWorkflow { workflow_id, name, execution_time, repeats_every, task_root_id }
                => handle_edit_workflow(db_ref, workflow_id, name, execution_time, repeats_every, task_root_id),
            Action::StopTotal => handle_stop_total(),

            // Tasks
            Action::GetAllTasks { id_workflow } => handle_get_all_tasks(db_ref, id_workflow),
            Action::GetTask { id } => handle_get_task(db_ref, id),
            Action::CreateTask {
                id_workflow,
                name,
                task_filename,
                parent_task,
            } => handle_create_task(db_ref, id_workflow, name, task_filename, parent_task),
            Action::StartTask { id } => handle_task_state(db_ref, id, START),
            Action::StopTask { id } => handle_task_state(db_ref, id, STOP),
            Action::PauseTask { id } => handle_task_state(db_ref, id, PAUSE),
            Action::EditTask { task_id, id_workflow, name, task_filename, parent_task }
                => handle_edit_task(db_ref, task_id, id_workflow, name, task_filename, parent_task),
            Action::DeleteTask { task_id } => handle_delete_task(db_ref, task_id),
            // Agente
            Action::AgentAlive { state } => handle_agent_alive(state),
            Action::RegisterAgent { name, ip, port} => handle_agent_register(db_ref, name, ip, port),
            Action::UnregisterAgent { id } => handle_agent_unregister(db_ref, id),
            Action::GetFile { agent_id, filename } => handle_agent_getfile(db_ref, agent_id, filename),
            Action::Unknown { reason } => error_response(-1, &reason),
            Action::GetAllAgents => handle_get_all_agents(db_ref),
            Action::GetAllWorkflowExecutions => handle_get_all_workflow_executions(db_ref),
            Action::SetWorkflowRootTask { workflow_id, task_id } => {
    handle_set_workflow_root_task(db_ref, workflow_id, task_id)
}

            // Users
            Action::Register { name, username, password, is_admin } => {
                handle_user_register(db_ref, name, username, password, is_admin)
            }
            Action::Login { username, password } => handle_user_login(db_ref, session, username, password),
            Action::GetAllUsers => handle_get_all_users(db_ref),
            Action::EditUser { user_id, name, password, is_admin } => handle_edit_user(db_ref, user_id, name, password, is_admin),
            Action::DeleteUser { user_id } => handle_delete_user(db_ref, user_id),
        }
    }
}

// Workflows

fn handle_get_all_workflows<R: Repository>(db: &R, session: &SessionServices) -> String {
    // Si no hay nadie logeado, por ahora se comporta como root (ve todo).
    let creator_filter = match session.logged_user() {
        Some(_) if session.is_root() => None,
        Some(user) => user.id(),
        None => None,
    };
    match db.get_workflows(creator_filter) {
        Ok(workflows) => serde_json::to_string(&workflows)
            .unwrap_or_else(|_| error_response(-1, "error serializando")),
        Err(_) => error_response(-1, "error obteniendo workflows"),
    }
}

fn handle_get_workflow<R: Repository>(db: &R, id: i64) -> String {
    match db.get_one_workflow(id) {
        Ok(w) => {
            serde_json::to_string(&w).unwrap_or_else(|_| error_response(-1, "error serializando"))
        }
        Err(_) => error_response(-1, "workflow no encontrado"),
    }
}

fn handle_create_workflow<R: Repository>(
    db: &R,
    session: &SessionServices,
    name: Option<String>,
    execution_time: Option<i64>,
    repeats_every: Option<i64>,
    creation_date: Option<i64>,
    task_root_id: Option<i64>,
) -> String {
    let creator_id = session.logged_user().and_then(|u| u.id());
    let workflow = Workflow::new(
        name,
        execution_time,
        repeats_every,
        creation_date,
        task_root_id,
        None,
        creator_id,
    );
    match db.create_workflow(workflow) {
        Ok(w) => {
            serde_json::to_string(&w).unwrap_or_else(|_| error_response(-1, "error serializando"))
        }
        Err(_) => error_response(-1, "error creando workflow"),
    }
}

fn handle_delete_workflow<R: Repository>(db: &R, id: i64) -> String {
    match db.delete_workflow(id) {
        Ok(_) => ok_response(),
        Err(_) => error_response(-1, "workflow no encontrado"),
    }
}

fn handle_workflow_state<R: Repository>(db: &R, id: i64, new_state: i32) -> String {
    match db.get_one_workflow(id) {
        Ok(w) => match db.update_workflow_state(w, new_state) {
            Ok(_) => ok_response(),
            Err(_) => error_response(-1, "error actualizando estado"),
        },
        Err(_) => error_response(-1, "workflow no encontrado"),
    }
}

fn handle_stop_total() -> String {
    println!("[Handler] STOP_TOTAL recibido");
    ok_response()
}

// Tasks

fn handle_get_all_tasks<R: Repository>(db: &R, id_workflow: i64) -> String {
    match db.get_all_tasks(id_workflow) {
        Ok(tasks) => serde_json::to_string(&tasks)
            .unwrap_or_else(|_| error_response(-1, "error serializando")),
        Err(_) => error_response(-1, "error obteniendo tasks"),
    }
}

fn handle_get_task<R: Repository>(db: &R, id: i64) -> String {
    match db.get_task(id) {
        Ok(t) => {
            serde_json::to_string(&t).unwrap_or_else(|_| error_response(-1, "error serializando"))
        }
        Err(_) => error_response(-1, "task no encontrada"),
    }
}

fn handle_create_task<R: Repository>(
    db: &R,
    id_workflow: Option<i64>,
    name: Option<String>,
    task_filename: Option<String>,
    parent_task: Option<i64>,
) -> String {
    let task = Task::new(id_workflow, name, task_filename, parent_task);
    match db.create_task(task) {
        Ok(t) => {
            serde_json::to_string(&t).unwrap_or_else(|_| error_response(-1, "error serializando"))
        }
        Err(_) => error_response(-1, "error creando task"),
    }
}

fn handle_task_state<R: Repository>(_db: &R, id: i64, new_state: i32) -> String {
    println!("[Handler] Task (ID = {}) -> state {}", id, new_state);
    match _db.get_task(id) {
        Ok(task) => {
            match _db.get_agent_by_task(id) {
                Ok(agent) => {
                    let ip = agent.ip().unwrap_or("127.0.0.1").to_string();

                    let port = match agent.port() {
                        Some(p) => p.to_string(),
                        None => return error_response(-1, "puerto de agente invalido"),
                    };

                    let json = match new_state {
                        START => match serde_json::to_string(&StartTaskMessage::new(&task)) {
                            Ok(s) => s,
                            Err(_) => return error_response(-1, "error serializando mensaje"),
                        },
                        PAUSE => serde_json::json!({"action":"PAUSE_TASK","data":{"id": id}}).to_string(),
                        STOP => serde_json::json!({"action":"STOP_TASK","data":{"id": id}}).to_string(),
                        _ => return ok_response(),
                    };

                    let svc = TcpService::new("0.0.0.0".to_string(), "0".to_string());
                    match svc.send(&ip, &port, &json) {
                        Ok(_resp) => {
                            if new_state == START && _db.set_task_as_running(id).is_err() {
                                return error_response(-1, "error marcando task como running");
                            }
                            if _db.set_agent_as_running(agent.id(), id, task.id_workflow()).is_err() {
                                return error_response(-1, "error marcando agent como running");
                            }
                            ok_response()
                        }
                        Err(e) => error_response(-1, &format!("error conectando/enviando a agente: {}", e)),
                    }
                }
                Err(_) => error_response(-1, "agente no encontrado para la task"),
            }
        }
        Err(_) => error_response(-1, "task no encontrada"),
    }
}

// Agente

fn handle_agent_alive(state: i32) -> String {
    println!("[Handler] AGENT_ALIVE recibido con state: {}", state);
    ok_response()
}

fn handle_agent_register<R: Repository>(db: &R, name: Option<String>, ip_address: Option<String>, port: Option<String>) -> String {
    let agt = Agent::new(
        name,
        AgentState::Idle,
        None,
        None,
        None,
        ip_address,
        port,
    );

    match db.create_agent(agt) {
        Ok(agent) => {
            log_services::log(format!("[OK] New Agent registered: (ID = {})", agent.id()));
            format!(r#"{{"error_code": {}, "agent_id": {}}}"#, RESPONSE_OK, agent.id())
        },
        Err(_) => error_response(-1, "[ERROR] Could not create new agent"),
    }
}

fn handle_agent_unregister<R: Repository>(_db: &R, state: i64) -> String {
    log_services::log(format!("[Handler] AGENT_ALIVE recibido con state: {}", state));
    ok_response()
}

fn handle_agent_getfile<R: Repository>(_db: &R, _agent_id: i64, filename: Option<String>) -> String {
    let name = match filename {
        Some(f) => f,
        None => return error_response(-1, "filename requerido"),
    };

    let path = format!("scripts/{}", name);
    match std::fs::read_to_string(&path) {
        Ok(content) => format!("{}\n", serde_json::json!({ "error_code": 0, "content": content })),
        Err(_) => error_response(-1, &format!("archivo no encontrado: {}", name)),
    }
}

fn handle_get_all_agents<R: Repository>(db: &R) -> String {
    let ids = db.get_all_agents().unwrap_or_default();
    let agents: Vec<Agent<Persisted>> = ids
        .iter()
        .filter_map(|id| db.get_agent(*id).ok())
        .collect();
    serde_json::to_string(&agents).unwrap_or_else(|_| error_response(-1, "error serializando"))
}
fn handle_get_all_workflow_executions<R: Repository>(db: &R) -> String {
    match db.get_all_workflow_executions() {
        Ok(executions) => serde_json::to_string(&executions)
            .unwrap_or_else(|_| error_response(-1, "error serializando")),
        Err(_) => error_response(-1, "error obteniendo workflow executions"),
    }
}

fn handle_set_workflow_root_task<R: Repository>(db: &R, workflow_id: i64, task_id: i64) -> String {
    match db.set_workflow_root_task(workflow_id, task_id) {
        Ok(_) => ok_response(),
        Err(_) => error_response(-1, "error seteando root task"),
    }
}

fn handle_user_register<R: Repository>(db: &R, name: Option<String>, username: Option<String>, password: Option<String>, is_admin: bool) -> String {
    match db.set_register_user(name, username, password, is_admin) {
        Ok(_) => ok_response(),
        Err(_) => error_response(-1, "error creating user"),
    }
}

fn handle_user_login<R: Repository>(db: &R, session: &mut SessionServices, username: Option<String>, password: Option<String>) -> String {
    match db.get_user_login(username, password) {
        Ok(user) => {
            let is_admin = user.is_admin().unwrap_or(false);
            session.login(user);
            format!(r#"{{"error_code": 0, "is_admin": {}}}"#, is_admin)
        }
        Err(_) => error_response(-1, "error login user"),
    }
}

fn handle_get_all_users<R: Repository>(db: &R) -> String {
    match db.get_all_users() {
        Ok(users) => serde_json::to_string(&users)
            .unwrap_or_else(|_| error_response(-1, "error serializando")),
        Err(_) => error_response(-1, "error obteniendo usuarios"),
    }
}

fn handle_edit_user<R: Repository>(db: &R, user_id: i64, name: Option<String>, password: Option<String>, is_admin: bool) -> String {
    match db.edit_user(user_id, name, password, is_admin) {
        Ok(_) => ok_response(),
        Err(_) => error_response(-1, "usuario no encontrado"),
    }
}

fn handle_delete_user<R: Repository>(db: &R, user_id: i64) -> String {
    match db.delete_user(user_id) {
        Ok(_) => ok_response(),
        Err(_) => error_response(-1, "usuario no encontrado o error al eliminar"),
    }
}

fn handle_edit_workflow<R: Repository>(
    db: &R,
    workflow_id: i64,
    name: Option<String>,
    execution_time: Option<i64>,
    repeats_every: Option<i64>,
    task_root_id: Option<i64>,
) -> String {
    match db.edit_workflow(workflow_id, name, execution_time, repeats_every, task_root_id) {
        Ok(_) => ok_response(),
        Err(_) => error_response(-1, "workflow no encontrado"),
    }
}

fn handle_edit_task<R: Repository>(
    db: &R,
    task_id: i64,
    id_workflow: Option<i64>,
    name: Option<String>,
    task_filename: Option<String>,
    parent_task: Option<i64>,
) -> String {
    match db.edit_task(task_id, id_workflow, name, task_filename, parent_task) {
        Ok(_) => ok_response(),
        Err(_) => error_response(-1, "task no encontrada"),
    }
}

fn handle_delete_task<R: Repository>(db: &R, task_id: i64) -> String {
    match db.delete_task(task_id) {
        Ok(_) => ok_response(),
        Err(_) => error_response(-1, "task no encontrada"),
    }
}

// Helpers

fn ok_response() -> String {
    r#"{"error_code": 0}"#.to_string()
}

fn error_response(code: i32, msg: &str) -> String {
    format!(r#"{{"error_code": {}, "message": "{}"}}"#, code, msg)
}

// Tests

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::user::User;
    use crate::models::workflow_execution::WorkflowExecution;
    use crate::services::session_service::SessionServices;
    use crate::{NotPersisted, Persisted};
    use chrono::Utc;
    use rusqlite::Result;

    const DEFAULT_WORKFLOW_ID: i64 = 1;
    const DEFAULT_EXEC_TIME: i64 = 0;
    const DEFAULT_REPEATS_EVERY: i64 = 0;
    const DEFAULT_CREATION_DATE: i64 = 0;
    const DEFAULT_WORKFLOW_EXECUTION_ID: i64 = 1;
    const DEFAULT_AGENT_ID: i64 = 1;

    struct MockDB;

    impl Repository for MockDB {
        fn get_workflow_root_tasks(&self, workflow_id: i64) -> Result<Vec<Task<Persisted>>> {
            // Every task returned by this test double is created without a parent.
            self.get_all_tasks(workflow_id)
        }
        fn is_workflow_completed(&self, _workflow_id: i64) -> Result<bool> {
            Ok(true)
        }
        fn get_workflows(&self, _creator_id: Option<i64>) -> Result<Vec<Workflow<Persisted>>> {
            let w = Workflow::new(
                Some("Workflow Test".to_string()),
                Some(DEFAULT_EXEC_TIME),
                Some(DEFAULT_REPEATS_EVERY),
                Some(DEFAULT_CREATION_DATE),
                None,
                None,
                None,
            )
            .persist(DEFAULT_WORKFLOW_ID);
            Ok(vec![w])
        }

        fn get_one_workflow(&self, id: i64) -> Result<Workflow<Persisted>> {
            if id == 9999 {
                Err(rusqlite::Error::QueryReturnedNoRows)
            } else {
                Ok(Workflow::new(
                    Some("Workflow Existente".to_string()),
                    Some(DEFAULT_EXEC_TIME),
                    Some(DEFAULT_REPEATS_EVERY),
                    Some(DEFAULT_CREATION_DATE),
                    None,
                    None,
                    None,
                )
                .persist(id))
            }
        }

        fn create_workflow(&self, w: Workflow<NotPersisted>) -> Result<Workflow<Persisted>> {
            Ok(w.persist(DEFAULT_WORKFLOW_ID))
        }

        fn delete_workflow(&self, id: i64) -> Result<()> {
            if id == 9999 {
                Err(rusqlite::Error::QueryReturnedNoRows)
            } else {
                Ok(())
            }
        }

        fn update_workflow_state(&self, _w: Workflow<Persisted>, _new_state: i32) -> Result<()> {
            Ok(())
        }

        fn get_all_tasks(&self, id_workflow: i64) -> Result<Vec<Task<Persisted>>> {
            if id_workflow == 9999 {
                Ok(vec![])
            } else {
                let t = Task::new(
                    Some(id_workflow),
                    Some("Task Test".to_string()),
                    Some("script.sh".to_string()),
                    None,
                )
                .persist(DEFAULT_WORKFLOW_ID);
                Ok(vec![t])
            }
        }

        fn get_task(&self, id: i64) -> Result<Task<Persisted>> {
            if id == 9999 {
                Err(rusqlite::Error::QueryReturnedNoRows)
            } else {
                Ok(Task::new(
                    Some(DEFAULT_WORKFLOW_ID),
                    Some("Task Existente".to_string()),
                    Some("script.sh".to_string()),
                    None,
                )
                .persist(id))
            }
        }

        fn create_task(&self, t: Task<NotPersisted>) -> Result<Task<Persisted>> {
            Ok(t.persist(1))
        }

        fn get_next_workflows(&self) -> Result<Vec<Workflow<Persisted>>> {
            Ok(vec![])
        }
        fn get_all_finished_tasks(&self) -> Result<Vec<Task<Persisted>>> {
            Ok(vec![])
        }
        fn get_all_pointing_tasks(&self, _task: &Task<Persisted>) -> Result<Vec<Task<Persisted>>> {
            Ok(vec![])
        }
        fn get_all_available_agents(&self) -> Result<Vec<i64>> {
            Ok(vec![])
        }
        fn set_task_as_running(&self, _id: i64) -> Result<()> {
            Ok(())
        }
        fn set_agent_as_running(&self, _agent_id: i64, _task_id: i64, _id_workflow: Option<i64>) -> Result<()> {
            Ok(())
        }
        fn get_all_agents(&self) -> Result<Vec<i64>> {
            Ok(vec![])
        }
        fn set_task_as_finished_succesfully(&self, _task_id: i64) -> Result<()> {
            Ok(())
        }
        fn set_agent_as_idle(&self, _agent_id: i64) -> Result<()> {
            Ok(())
        }
        fn set_workflow_status_as_running(
            &self,
            w: Workflow<Persisted>,
        ) -> Result<WorkflowExecution> {
            Ok(WorkflowExecution::new(
                DEFAULT_WORKFLOW_EXECUTION_ID,
                w.id(),
                DEFAULT_AGENT_ID,   
                Utc::now(),
                None,
                None,
                Utc::now(),
                None,
            ))
        }
        fn update_workflow_execution_time(&self, _id_workflow: i64) -> Result<()> {
            Ok(())
        }
        fn delete_task_execution(&self, _task_id: i64) -> Result<()> {
            Ok(())
        }
        fn delete_workflow_execution(&self, _workflow_id: i64) -> Result<()> {
            Ok(())
        }
        fn get_all_workflow_executions(&self) -> Result<Vec<crate::models::workflow_execution::WorkflowExecution>> {
    Ok(vec![])
}

fn set_task_execution_as_finished(&self, _task_id: i64) -> Result<()> {
    Ok(())
}
fn set_workflow_root_task(&self, _workflow_id: i64, _task_id: i64) -> Result<()> {
    Ok(())
}
fn delete_user(&self, _user_id: i64) -> Result<()> {
    Ok(())
}
    }

    fn make_handler() -> Handler<MockDB> {
        Handler::new(Arc::new(MockDB))
    }

    fn root_session() -> SessionServices {
        let mut session = SessionServices::new();
        session.login(User::new(
            0,
            Some("root".to_string()),
            Some("root".to_string()),
            None,
            None,
            Some(true),
        ));
        session
    }

    #[test]
    fn test_get_all_workflows_con_datos() {
        let response = make_handler().handle(Action::GetAllWorkflows, &mut root_session());
        assert!(response.contains("Workflow Test"));
    }

    #[test]
    fn test_get_all_workflows_sin_sesion_se_comporta_como_root() {
        let response = make_handler().handle(Action::GetAllWorkflows, &mut SessionServices::new());
        assert!(response.contains("Workflow Test"));
    }

    #[test]
    fn test_get_workflow_existente() {
        let response = make_handler().handle(Action::GetWorkflow { id: 1 }, &mut SessionServices::new());
        assert!(response.contains("Workflow Existente"));
    }

    #[test]
    fn test_get_workflow_inexistente() {
        let response = make_handler().handle(Action::GetWorkflow { id: 9999 }, &mut SessionServices::new());
        assert!(response.contains("-1"));
    }

    #[test]
    fn test_create_workflow() {
        let response = make_handler().handle(
            Action::CreateWorkflow {
                name: Some("Nuevo Workflow".to_string()),
                execution_time: Some(0),
                repeats_every: Some(0),
                creation_date: Some(0),
                task_root_id: None,
            },
            &mut SessionServices::new(),
        );
        assert!(response.contains("Nuevo Workflow"));
    }

    #[test]
    fn test_delete_workflow_existente() {
        let response = make_handler().handle(Action::DeleteWorkflow { id: 1 }, &mut SessionServices::new());
        assert_eq!(response, r#"{"error_code": 0}"#);
    }

    #[test]
    fn test_delete_workflow_inexistente() {
        let response = make_handler().handle(Action::DeleteWorkflow { id: 9999 }, &mut SessionServices::new());
        assert!(response.contains("-1"));
    }

    #[test]
    fn test_start_workflow_existente() {
        let response = make_handler().handle(Action::StartWorkflow { id: 1 }, &mut SessionServices::new());
        assert_eq!(response, r#"{"error_code": 0}"#);
    }

    #[test]
    fn test_start_workflow_inexistente() {
        let response = make_handler().handle(Action::StartWorkflow { id: 9999 }, &mut SessionServices::new());
        assert!(response.contains("-1"));
    }

    #[test]
    fn test_get_all_tasks_vacio() {
        let response = make_handler().handle(Action::GetAllTasks { id_workflow: 9999 }, &mut SessionServices::new());
        assert_eq!(response, "[]");
    }

    #[test]
    fn test_get_all_tasks_con_datos() {
        let response = make_handler().handle(Action::GetAllTasks { id_workflow: 1 }, &mut SessionServices::new());
        assert!(response.contains("Task Test"));
    }

    #[test]
    fn test_get_task_existente() {
        let response = make_handler().handle(Action::GetTask { id: 1 }, &mut SessionServices::new());
        assert!(response.contains("Task Existente"));
    }

    #[test]
    fn test_get_task_inexistente() {
        let response = make_handler().handle(Action::GetTask { id: 9999 }, &mut SessionServices::new());
        assert!(response.contains("-1"));
    }

    #[test]
    fn test_create_task() {
        let response = make_handler().handle(
            Action::CreateTask {
                id_workflow: Some(1),
                name: Some("Nueva Task".to_string()),
                task_filename: Some("script.sh".to_string()),
                parent_task: None,
            },
            &mut SessionServices::new(),
        );
        assert!(response.contains("Nueva Task"));
    }

    #[test]
    fn test_agent_alive() {
        let response = make_handler().handle(Action::AgentAlive { state: 0 }, &mut SessionServices::new());
        assert_eq!(response, r#"{"error_code": 0}"#);
    }

    #[test]
    fn test_unknown_action() {
        let response = make_handler().handle(
            Action::Unknown {
                reason: "test".to_string(),
            },
            &mut SessionServices::new(),
        );
        assert!(response.contains("-1"));
    }
    #[test]
    fn test_delete_user() {
        let action = Action::DeleteUser { user_id: 1 };
        let response = make_handler().handle(action, &mut SessionServices::new());
        assert_eq!(response, r#"{"error_code": 0}"#);
    }
}