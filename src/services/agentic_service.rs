use crate::Persisted;
use crate::models::definitions::AgentState;
use crate::models::task::Task;
use crate::services::agentic_messages::{AgentAliveMessage, AgentAliveResponse, StartTaskMessage};
use crate::services::log_services;
use crate::services::repository::Repository;
use crate::services::tcpservice::TcpService;
use std::sync::Arc;

pub struct AgenticService {
    db: Arc<dyn Repository>,
}

// WORKFLOW_EXECUTION_STATES = { IDLE, STATE_RUNNING }
// AGENTS_STATE = { Unresponsive, ErrorRunningTask, IDLE, RunningATask, FinishedSuccessfully}
// TASK_EXECUTION_STATES = { NEVER_EXECUTED, EXECUTING, FINISH_SUCCESSFULLY, FINISHED_ERROR  }

#[allow(dead_code)]
impl AgenticService {
    pub fn new(db: Arc<dyn Repository>) -> Self {
        AgenticService { db }
    }

    fn update_agents_status(&mut self) {
        todo!()
    }

    fn send_status_request(&self) -> Result<(), rusqlite::Error> {
        todo!()
    }

    fn update_agents(&self) {
        // Si el Agent terminó hay que ponerlo en STATE = IDLE
        // Hay que poner el task_execution = IDLE (tmb)
    }

    fn update_tasks(&self) {}

    // TODO: Esto deberia devolver RESULT!
    pub fn execute_task_on_agent(&self, task: &Task<Persisted>, agent_id: i64) {
        let agent = match self.db.get_agent(agent_id) {
            Ok(a) => a,
            Err(e) => {
                log_services::log(format!(
                    "[ERROR] No se pudo obtener el agente {}: {}",
                    agent_id, e
                ));
                return;
            }
        };

        let ip = match agent.ip() {
            Some(ip) => ip.to_string(),
            None => {
                log_services::log(format!(
                    "[ERROR] El agente {} no tiene IP configurada",
                    agent_id
                ));
                return;
            }
        };

        let port: String = match agent.port() {
            Some(p) => p.to_string(),
            None => {
                log_services::log(format!(
                    "[ERROR] El agente {} no tiene PORT válido",
                    agent_id
                ));
                return;
            }
        };

        let message = serde_json::to_string(&StartTaskMessage::new(task)).unwrap();
        let service = TcpService::new(ip.clone(), port.clone());

        match service.send(&ip, &port, &message) {
            Ok(response) => log_services::log(format!(
                "[AgenticService] Respuesta del Agente {}: {}",
                agent_id, response
            )),
            Err(e) => log_services::log(format!(
                "[ERROR] No se pudo conectar al Agente {}: {}",
                agent_id, e
            )),
        }
    }

    pub fn send_agent_alive(&self, agent_id: i64) {
        let agent = match self.db.get_agent(agent_id) {
            Ok(a) => a,
            Err(e) => {
                log_services::log(format!(
                    "[ERROR] No se pudo obtener el agente {}: {}",
                    agent_id, e
                ));
                return;
            }
        };

        let ip = match agent.ip() {
            Some(ip) => ip.to_string(),
            None => return,
        };

        let port: String = match agent.port() {
            Some(p) => p.to_string(),
            None => return,
        };

        let message = serde_json::to_string(&AgentAliveMessage::new(agent_id)).unwrap();


        let service = TcpService::new(ip.clone(), port.clone());
        match service.send(&ip, &port, &message) {
            Ok(response) => {
                if let Ok(parsed) = serde_json::from_str::<AgentAliveResponse>(&response) {
                    let state = parsed.agent_state.unwrap_or(-2);
                    let tag = AgentState::from_i32(state);
                    log_services::log(format!("[OK] Agent {} ~ STATE: {}", agent_id, tag));
                    if let Err(e) = self.db.update_agent_state(agent_id, state) {
                        log_services::log(format!(
                            "[ERROR] No se pudo actualizar estado del agente {}: {}",
                            agent_id, e
                        ));
                    }

                    if state == AgentState::ErrorRunningTask as i32
                        && let Some(id_workflow) = agent.current_workflow_id() {
                            log_services::log(format!(
                                "[ERROR] Agent {} reported failure on Workflow {}: {}",
                                agent_id, id_workflow, parsed.logs.clone().unwrap_or_default()
                            ));
                            if let Err(e) = self.db.set_workflow_execution_as_failed(id_workflow, parsed.logs.clone()) {
                                log_services::log(format!(
                                    "[ERROR] No se pudo marcar como fallido el workflow {}: {}",
                                    id_workflow, e
                                ));
                            }
                    }
                }
            }
            Err(e) => log_services::log(format!("[ERROR] Agente {} no responde: {}", agent_id, e)),
        }
    }
}
