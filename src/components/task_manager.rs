use crate::Persisted;
use crate::models::task::Task;
use crate::models::workflow::Workflow;
use crate::services::agentic_service::AgenticService;
use crate::services::log_services;
use crate::services::repository::Repository;
use chrono::Local;
use std::collections::VecDeque;
use std::sync::Arc;
use crate::models::definitions::AgentState;

pub struct TaskManager {
    tasks_queu: VecDeque<Task<Persisted>>,
    db: Arc<dyn Repository>,
    agentic_service: AgenticService,
}

impl TaskManager {
    pub fn new(db: Arc<dyn Repository>) -> Self {
        TaskManager {
            tasks_queu: VecDeque::new(),
            agentic_service: AgenticService::new(Arc::clone(&db)),
            db,
        }
    }

    pub fn start_workflow(&mut self, w: Workflow<Persisted>) {

        match self.db.update_workflow_execution_time(w.id()) {
            Ok(_) => {
                log_services::log(format!(
                    "[OK] Updated Workflow (ID = {:?}) as runned {:?}",
                    w.id(),
                    Local::now().timestamp()
                ));
            }
            Err(e) => {
                log_services::log(format!("[ERROR] {}", e));
            }
        }

        let w_exec = match self.db.set_workflow_status_as_running(w) { 
            Ok(w_exec) => {
                log_services::log(format!(
                    "[OK] Workflow (ID = {}) will start executing",
                    w_exec.id_workflow
                ));
                w_exec
            }
            Err(e) => {
                log_services::log(format!("[ERROR] Error al crear workflow_execution: {}", e));
                return;
            }
        };
        let _ = w_exec;

        match self.db.get_workflow_root_tasks(w_exec.id_workflow) { 
            Ok(root_tasks) => {
                if root_tasks.is_empty() {
                    log_services::log(format!("[Warning] Workflow (ID = {}) does not have root.", w_exec.id_workflow));
                }
                
                for task in root_tasks {
                    log_services::log(format!("[OK] Adding root task (ID = {:?}) to queue", task.id()));
                    self.add_to_queu(task);
                }
            }
            Err(e) => {
                log_services::log(format!("[ERROR] Error getting root tasks: {}", e));
            }
        }
    }

    pub fn stop_workflow(&self, _w: Workflow<Persisted>) {
        // TODO: Enviar STOP al Agent
    }

    pub fn pause_workflow(&self, _w: Workflow<Persisted>) {
        // TODO: Enviar PAUSE al Agent
    }

    pub fn tasks_cleanup(&mut self) {

        for agent_id in self.db.get_all_agents().unwrap_or_default() {
            if let Ok(agent) = self.db.get_agent(agent_id) {
                if agent.agent_state() == AgentState::FinishedSuccessfully {
                    if let Some(task_id) = agent.current_task_id() {
                        let _ = self.db.set_task_as_finished_succesfully(task_id);
                    }

                    let _ = self.db.set_agent_as_idle(agent_id);
                } else if agent.agent_state() == AgentState::ErrorRunningTask {
                    if let Some(task_id) = agent.current_task_id() {
                        log_services::log(format!(
                            "[ERROR] Task (ID = {}) failed on Agent (ID = {})",
                            task_id, agent_id
                        ));
                        let _ = self.db.set_task_as_error(task_id);
                    }

                    let _ = self.db.set_agent_as_idle(agent_id);
                }
            }
        }

        match self.db.get_all_finished_tasks() {
            Ok(finished_tasks) => {
                log_services::log(format!("[Warning] Finished Task: {}", finished_tasks.len()));
                
                if !finished_tasks.is_empty() {
                    for task in finished_tasks {
                        log_services::log(format!(
                            "[OK] Task (ID = {}) has finished executing",
                            task.id()
                        ));
                        
                        match self.db.get_all_pointing_tasks(&task) {
                            Ok(associated_task) => {
                                if associated_task.is_empty() {
                                    let wid = task.id_workflow().unwrap();
                                    
                                    let has_tasks_in_queue = self.tasks_queu.iter().any(|t| t.id_workflow() == Some(wid));
                                    
                                    if has_tasks_in_queue {
                                        log_services::log(format!("[INFO] Task {} finished, but Workflow {} has tasks waiting in queue.", task.id(), wid));
                                    } else {
                                        match self.db.is_workflow_completed(wid) {
                                            Ok(true) => {
                                                self.handle_executed_workflow(wid);
                                            }
                                            Ok(false) => {
                                                log_services::log(format!("[INFO] Task {} finished, but Workflow {} has other running tasks.", task.id(), wid));
                                            }
                                            Err(e) => log_services::log(format!("[ERROR] Checking workflow completion: {}", e)),
                                        }
                                    }
                                } else {
                                    self.add_many_to_queu(associated_task);
                                }
                            }
                            Err(e) => {
                                log_services::log(format!("[ERROR] {}", e));
                                return;
                            }
                        };

                        match self.db.delete_task_execution(task.id()) {
                            Ok(_) => {
                                log_services::log(format!(
                                    "[OK] Erased executed task (ID = {})",
                                    task.id()
                                ));
                            }
                            Err(e) => {
                                log_services::log(format!("[ERROR] {}", e));
                            }
                        }
                    }
                }
            }
            Err(e) => {
                log_services::log(format!("[ERROR] {}", e));
            }
        };
    }

fn handle_executed_workflow(&mut self, id_workflow: i64) {
        log_services::log(format!(
            "[OK] El workflow (ID = {:?}) termino.",
            id_workflow
        ));

        match self.db.delete_workflow_execution(id_workflow) {
            Ok(_) => {
                log_services::log(format!(
                    "[OK] Erased executed workflow (ID = {})",
                    id_workflow
                ));
            }
            Err(e) => {
                log_services::log(format!("[ERROR] {}", e));
            }
        }

        match self.db.update_workflow_execution_time(id_workflow) {
            Ok(_) => {
                log_services::log(format!(
                    "[OK] Updated Workflow (ID = {:?}) as runned {:?}",
                    id_workflow,
                    Local::now().timestamp()
                ));
            }
            Err(e) => {
                log_services::log(format!("[ERROR] {}", e));
            }
        }
    }

    pub fn check_available_agents(&mut self) {
        let available_agents = match self.db.get_all_available_agents() {
            Ok(agents) => agents,
            Err(e) => {
                log_services::log(format!("[ERROR] Error finding available agents: {}", e));
                return;
            }
        };

        for agent in available_agents {
            if let Some(task) = self.tasks_queu.pop_front() {
                self.execute_task_on_agent(task, agent);
            } else {
                log_services::log("[Warning] Currently no available tasks".to_string());
            }
        }
    }
    
    pub fn check_alive_agents(&mut self) {
        let agents = match self.db.get_all_agents() {
            Ok(agents) => agents,
            Err(e) => {
                log_services::log(format!("[ERROR] Error finding available agents: {}", e));
                return;
            }
        };

        for agent_id in agents {
            self.agentic_service.send_agent_alive(agent_id);
        }
    }

    pub fn add_to_queu(&mut self, t: Task<Persisted>) {
        log_services::log(format!("[OK] New task (ID: {}) in queu", t.id()));
        self.tasks_queu.push_back(t);
        log_services::log(format!("[Queu] {:?}", self.tasks_queu))
    }

    pub fn add_many_to_queu(&mut self, tasks: Vec<Task<Persisted>>) {
        for task in tasks {
            self.add_to_queu(task);
        }
    }

    pub fn execute_task_on_agent(&self, _t: Task<Persisted>, _id_agent: i64) {
        log_services::log(format!(
            "[EXEC] Executing task (ID = {}) on agent (ID = {})",
            _t.id(),
            _id_agent
        ));

        match self.db.set_task_as_running(_t.id()) {
            Ok(_) => {
                log_services::log(format!("[EXEC] Set Task (ID = {}) as Running", _t.id()));
            }
            Err(e) => {
                log_services::log(format!("[ERROR] Error setting task as running: {}", e));
                return;
            }
        };

        match self.db.set_agent_as_running(_id_agent, _t.id(), _t.id_workflow()) {
            Ok(_) => {
                log_services::log(format!("[EXEC] Set Agent as running (ID = {})", _id_agent));
            }
            Err(e) => {
                log_services::log(format!("[ERROR] Error finding available agents: {}", e));
                return;
            }
        };

        self.agentic_service.execute_task_on_agent(&_t, _id_agent);
    }

    pub fn start_current_workflows(&mut self) {
        let workflows = match self.db.get_next_workflows() {
            Ok(workflows) if workflows.is_empty() => {
                log_services::log("[OK] No new Workflows to process.".to_string());
                return;
            }
            Ok(workflows) => workflows,
            Err(e) => {
                log_services::log(format!("[ERROR] {}", e));
                return;
            }
        };
        for w in workflows {
            log_services::log(format!("[OK] Workflow ready to start (ID = {})", w.id()));
            self.start_workflow(w);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::workflow_execution::WorkflowExecution;
    use chrono::Utc;
    use rusqlite::Result;
    use std::collections::HashMap;

    const DEFAULT_WORKFLOW_ID: i64 = 1;
    const DEFAULT_WORKFLOW_OWNER: i64 = 0;
    const DEFAULT_WORKFLOW_INTERVAL: i64 = 900;
    const DEFAULT_WORKFLOW_SOMETHING: i64 = 0;
    const DEFAULT_WORKFLOW_EXECUTION_ID: i64 = 1;
    const DEFAULT_AGENT_ID: i64 = 1;
    const DEFAULT_AGENT_HOST: &str = "127.0.0.1";
    const DEFAULT_AGENT_PORT: &str = "8080";

    fn make_task(id: i64) -> Task<Persisted> {
        Task::new(
            Some(DEFAULT_WORKFLOW_ID),
            Some(format!("Task {}", id)),
            Some("script.sh".to_string()),
            None,
        )
        .persist(id)
    }

    fn make_task_in_workflow(id: i64, id_workflow: i64) -> Task<Persisted> {
        Task::new(
            Some(id_workflow),
            Some(format!("Task {}", id)),
            Some("script.sh".to_string()),
            None,
        )
        .persist(id)
    }

    fn make_workflow(id: i64, task_root_id: i64) -> Workflow<Persisted> {
        Workflow::new(
            Some(format!("Workflow {}", id)),
            Some(DEFAULT_WORKFLOW_OWNER),
            Some(DEFAULT_WORKFLOW_INTERVAL),
            Some(DEFAULT_WORKFLOW_SOMETHING),
            Some(task_root_id),
            None,
            None,
        )
        .persist(id)
    }

    struct MockRepository {
        next_workflows: Vec<(i64, i64)>,
        tasks: HashMap<i64, ()>,
        finished_tasks: Vec<(i64, i64)>,
        pointing_tasks: HashMap<i64, Vec<i64>>,
        available_agents: Vec<i64>,
    }

    impl MockRepository {
        fn new() -> Self {
            MockRepository {
                next_workflows: vec![],
                tasks: HashMap::new(),
                finished_tasks: vec![],
                pointing_tasks: HashMap::new(),
                available_agents: vec![],
            }
        }
    }

    impl Repository for MockRepository {
        fn get_workflow_root_tasks(&self, workflow_id: i64) -> Result<Vec<Task<Persisted>>> {
            self.next_workflows.iter()
                .filter(|(id, _)| *id == workflow_id)
                .map(|(_, root)| self.get_task(*root))
                .collect()
        }
        fn is_workflow_completed(&self, _workflow_id: i64) -> Result<bool> {
            // This test double never creates running task-execution records.
            Ok(true)
        }
        fn get_next_workflows(&self) -> Result<Vec<Workflow<Persisted>>> {
            Ok(self
                .next_workflows
                .iter()
                .map(|(id, root)| make_workflow(*id, *root))
                .collect())
        }
        fn get_all_finished_tasks(&self) -> Result<Vec<Task<Persisted>>> {
            Ok(self
                .finished_tasks
                .iter()
                .map(|(id, id_wf)| make_task_in_workflow(*id, *id_wf))
                .collect())
        }
        fn get_all_pointing_tasks(&self, task: &Task<Persisted>) -> Result<Vec<Task<Persisted>>> {
            Ok(self
                .pointing_tasks
                .get(&task.id())
                .map(|ids| ids.iter().map(|id| make_task(*id)).collect())
                .unwrap_or_default())
        }
        fn get_all_available_agents(&self) -> Result<Vec<i64>> {
            Ok(self.available_agents.clone())
        }
        fn get_task(&self, id: i64) -> Result<Task<Persisted>> {
            if self.tasks.contains_key(&id) {
                Ok(make_task(id))
            } else {
                Err(rusqlite::Error::QueryReturnedNoRows)
            }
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
        fn get_agent(&self, id: i64) -> Result<crate::models::agent::Agent<Persisted>> {
            use crate::models::agent::Agent;
            use crate::models::definitions::AgentState;
            Ok(Agent::new(
                Some(format!("Agent {}", id)),
                AgentState::Idle,
                None,
                None,
                None,
                Some(DEFAULT_AGENT_HOST.to_string()),
                Some(DEFAULT_AGENT_PORT.to_string()),
            )
            .persist(id))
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
                w.task_root_id(),
            ))
        }
        fn update_workflow_execution_time(&self, _id: i64) -> Result<()> {
            Ok(())
        }
        fn delete_task_execution(&self, _id: i64) -> Result<()> {
            Ok(())
        }
        fn delete_workflow_execution(&self, _id: i64) -> Result<()> {
            Ok(())
        }
        fn delete_user(&self, _user_id: i64) -> Result<()> {
            Ok(())
        }
    }

    #[test]
    fn add_to_queu_incrementa_el_tamano() {
        let mut tm = TaskManager::new(Arc::new(MockRepository::new()));
        assert_eq!(tm.tasks_queu.len(), 0);
        tm.add_to_queu(make_task(1));
        assert_eq!(tm.tasks_queu.len(), 1);
    }

    #[test]
    fn add_many_to_queu_agrega_todas() {
        let mut tm = TaskManager::new(Arc::new(MockRepository::new()));
        tm.add_many_to_queu(vec![make_task(1), make_task(2), make_task(3)]);
        assert_eq!(tm.tasks_queu.len(), 3);
    }

    #[test]
    fn add_to_queu_mantiene_orden_fifo() {
        let mut tm = TaskManager::new(Arc::new(MockRepository::new()));
        tm.add_to_queu(make_task(10));
        tm.add_to_queu(make_task(20));
        assert_eq!(tm.tasks_queu.front().unwrap().id(), 10);
    }

    #[test]
    fn start_current_workflows_sin_workflows_deja_cola_vacia() {
        let mut tm = TaskManager::new(Arc::new(MockRepository::new()));
        tm.start_current_workflows();
        assert_eq!(tm.tasks_queu.len(), 0);
    }

    #[test]
    fn start_current_workflows_encola_la_root_task() {
        let mut mock = MockRepository::new();
        mock.next_workflows = vec![(1, 42)];
        mock.tasks.insert(42, ());
        let mut tm = TaskManager::new(Arc::new(mock));
        tm.start_current_workflows();
        assert_eq!(tm.tasks_queu.len(), 1);
        assert_eq!(tm.tasks_queu.front().unwrap().id(), 42);
    }

    #[test]
    fn tasks_cleanup_sin_finished_tasks_no_modifica_la_cola() {
        let mut tm = TaskManager::new(Arc::new(MockRepository::new()));
        tm.add_to_queu(make_task(1));
        tm.tasks_cleanup();
        assert_eq!(tm.tasks_queu.len(), 1);
    }

    #[test]
    fn tasks_cleanup_encola_las_siguientes_tareas() {
        let mut mock = MockRepository::new();
        mock.finished_tasks = vec![(10, 1)];
        mock.pointing_tasks.insert(10, vec![20, 30]);
        let mut tm = TaskManager::new(Arc::new(mock));
        tm.tasks_cleanup();
        assert_eq!(tm.tasks_queu.len(), 2);
    }

    #[test]
    fn tasks_cleanup_sin_siguientes_tareas_no_encola_nada() {
        let mut mock = MockRepository::new();
        mock.finished_tasks = vec![(10, 1)];
        let mut tm = TaskManager::new(Arc::new(mock));
        tm.tasks_cleanup();
        assert_eq!(tm.tasks_queu.len(), 0);
    }

    #[test]
    fn check_available_agents_sin_agentes_no_modifica_la_cola() {
        let mut tm = TaskManager::new(Arc::new(MockRepository::new()));
        tm.add_to_queu(make_task(1));
        tm.check_available_agents();
        assert_eq!(tm.tasks_queu.len(), 1);
    }

    #[test]
    fn check_available_agents_saca_tarea_de_la_cola() {
        let mut mock = MockRepository::new();
        mock.available_agents = vec![1];
        let mut tm = TaskManager::new(Arc::new(mock));
        tm.add_to_queu(make_task(100));
        tm.check_available_agents();
        assert_eq!(tm.tasks_queu.len(), 0);
    }

    #[test]
    fn check_available_agents_sin_tareas_no_paniquea() {
        let mut mock = MockRepository::new();
        mock.available_agents = vec![1, 2];
        let mut tm = TaskManager::new(Arc::new(mock));
        tm.check_available_agents();
    }

    #[test]
    fn check_available_agents_asigna_un_agente_por_tarea() {
        let mut mock = MockRepository::new();
        mock.available_agents = vec![1, 2];
        let mut tm = TaskManager::new(Arc::new(mock));
        tm.add_to_queu(make_task(1));
        tm.check_available_agents();
        assert_eq!(tm.tasks_queu.len(), 0);
    }
}

