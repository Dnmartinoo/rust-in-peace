use serde_json::Value;

pub enum Action {
    // Frontend - Workflows
    GetAllWorkflows,
    GetWorkflow {
        id: i64,
    },
    CreateWorkflow {
        name: Option<String>,
        execution_time: Option<i64>,
        repeats_every: Option<i64>,
        creation_date: Option<i64>,
        task_root_id: Option<i64>,
    },
    DeleteWorkflow {
        id: i64,
    },
    StartWorkflow {
        id: i64,
    },
    StopWorkflow {
        id: i64,
    },
    PauseWorkflow {
        id: i64,
    },
    StopTotal,

    // Frontend - Tasks
    GetAllTasks {
        id_workflow: i64,
    },
    GetTask {
        id: i64,
    },
    CreateTask {
        id_workflow: Option<i64>,
        name: Option<String>,
        task_filename: Option<String>,
        parent_task: Option<i64>,
    },
    StartTask {
        id: i64,
    },
    StopTask {
        id: i64,
    },
    PauseTask {
        id: i64,
    },

    // Agente
    AgentAlive {
        state: i32,
    },

    // Error
    Unknown {
        reason: String,
    },

    RegisterAgent {
        name: Option<String>,
        ip: Option<String>,
        port: Option<String>
    },

    UnregisterAgent {
        id: i64,
    },

    GetFile {
        agent_id: i64,
        filename: Option<String>,
    },
    GetAllAgents,
GetAllWorkflowExecutions,
SetWorkflowRootTask {
    workflow_id: i64,
    task_id: i64,
},

    // Users
    Register {
        name: Option<String>,
        username: Option<String>,
        password: Option<String>,
        is_admin: bool,
    },
    Login {
        username: Option<String>,
        password: Option<String>,
    },
    GetAllUsers,
    EditUser {
        user_id: i64,
        name: Option<String>,
        password: Option<String>,
        is_admin: bool,
    },
    EditWorkflow {
        workflow_id: i64,
        name: Option<String>,
        execution_time: Option<i64>,
        repeats_every: Option<i64>,
        task_root_id: Option<i64>,
    },
    EditTask {
        task_id: i64,
        id_workflow: Option<i64>,
        name: Option<String>,
        task_filename: Option<String>,
        parent_task: Option<i64>,
    },
    DeleteTask {
        task_id: i64,
    },
    DeleteUser { 
        user_id: i64 
    },
}

impl Action {
    pub fn from_json(message: &str) -> Self {
        let parsed: serde_json::Result<Value> = serde_json::from_str(message);

        let json = match parsed {
            Err(_) => {
                return Action::Unknown {
                    reason: "JSON invalido".to_string(),
                };
            }
            Ok(v) => v,
        };

        let action = match json["action"].as_str() {
            None => {
                return Action::Unknown {
                    reason: "falta el campo action".to_string(),
                };
            }
            Some(a) => a,
        };

        let data = &json["data"];

        match action {
            // Workflows
            "GET_ALL_WORKFLOWS" => Action::GetAllWorkflows,
            "GET_WORKFLOW" => extract_id(data)
                .map(|id| Action::GetWorkflow { id })
                .unwrap_or_else(|| Action::Unknown {
                    reason: "falta el campo id".to_string(),
                }),
            "CREATE_WORKFLOW" => Action::CreateWorkflow {
                name: data["name"].as_str().map(String::from),
                execution_time: data["execution_time"].as_i64(),
                repeats_every: data["repeats_every"].as_i64(),
                creation_date: data["creation_date"].as_i64(),
                task_root_id: data["task_root_id"].as_i64(),
            },
            "DELETE_WORKFLOW" => extract_id(data)
                .map(|id| Action::DeleteWorkflow { id })
                .unwrap_or_else(|| Action::Unknown {
                    reason: "falta el campo id".to_string(),
                }),
            "START_WORKFLOW" => extract_id(data)
                .map(|id| Action::StartWorkflow { id })
                .unwrap_or_else(|| Action::Unknown {
                    reason: "falta el campo id".to_string(),
                }),
            "STOP_WORKFLOW" => extract_id(data)
                .map(|id| Action::StopWorkflow { id })
                .unwrap_or_else(|| Action::Unknown {
                    reason: "falta el campo id".to_string(),
                }),
            "PAUSE_WORKFLOW" => extract_id(data)
                .map(|id| Action::PauseWorkflow { id })
                .unwrap_or_else(|| Action::Unknown {
                    reason: "falta el campo id".to_string(),
                }),
            "STOP_TOTAL" => Action::StopTotal,

            // Tasks
            "GET_ALL_TASKS" => data["id_workflow"]
                .as_i64()
                .map(|id_workflow| Action::GetAllTasks { id_workflow })
                .unwrap_or_else(|| Action::Unknown {
                    reason: "falta el campo id_workflow".to_string(),
                }),
            "GET_TASK" => extract_id(data)
                .map(|id| Action::GetTask { id })
                .unwrap_or_else(|| Action::Unknown {
                    reason: "falta el campo id".to_string(),
                }),
            "CREATE_TASK" => Action::CreateTask {
                id_workflow: data["id_workflow"].as_i64(),
                name: data["name"].as_str().map(String::from),
                task_filename: data["task_filename"].as_str().map(String::from),
                parent_task: data["parent_task"].as_i64(),
            },
            "START_TASK" => extract_id(data)
                .map(|id| Action::StartTask { id })
                .unwrap_or_else(|| Action::Unknown {
                    reason: "falta el campo id".to_string(),
                }),
            "STOP_TASK" => extract_id(data)
                .map(|id| Action::StopTask { id })
                .unwrap_or_else(|| Action::Unknown {
                    reason: "falta el campo id".to_string(),
                }),
            "PAUSE_TASK" => extract_id(data)
                .map(|id| Action::PauseTask { id })
                .unwrap_or_else(|| Action::Unknown {
                    reason: "falta el campo id".to_string(),
                }),

            // Agente
            "AGENT_ALIVE" => data["state"]
                .as_i64()
                .map(|state| Action::AgentAlive {
                    state: state as i32,
                })
                .unwrap_or_else(|| Action::Unknown {
                    reason: "falta el campo state".to_string(),
                }),


            "REGISTER_AGENT" => Action::RegisterAgent {
                name: data["name"].as_str().map(|s| s.to_string()),
                ip: data["ip"].as_str().map(|s| s.to_string()),
                port: data["port"].as_str().map(|s| s.to_string()),
            },
            "UNREGISTER_AGENT" => data["agent_id"]
                .as_i64()
                .map(|id| Action::UnregisterAgent {
                    id
                })
                .unwrap_or_else(|| Action::Unknown {
                    reason: "falta el campo ID".to_string(),
                }),

            "GET_FILE" => Action::GetFile {
                agent_id: data["agent_id"].as_i64().unwrap_or(-1),
                filename: data["filename"].as_str().map(String::from),
            },
            "GET_ALL_AGENTS" => Action::GetAllAgents,
            "GET_ALL_WORKFLOW_EXECUTIONS" => Action::GetAllWorkflowExecutions,
            "SET_WORKFLOW_ROOT_TASK" => Action::SetWorkflowRootTask {
                workflow_id: data["workflow_id"].as_i64().unwrap_or(-1),
                task_id: data["task_id"].as_i64().unwrap_or(-1),
            },

            // Users
            "REGISTER" => Action::Register {
                name: data["name"].as_str().map(String::from),
                username: data["username"].as_str().map(String::from),
                password: data["password"].as_str().map(String::from),
                is_admin: data["is_admin"].as_bool().unwrap_or(false),
            },
            "LOGIN" => Action::Login {
                username: data["username"].as_str().map(String::from),
                password: data["password"].as_str().map(String::from),
            },

            "GET_ALL_USERS" => Action::GetAllUsers,

            "EDIT_USER" => Action::EditUser {
                user_id: data["user_id"].as_i64().unwrap_or(-1),
                name: data["name"].as_str().map(String::from),
                password: data["password"].as_str().map(String::from),
                is_admin: data["is_admin"].as_bool().unwrap_or(false),
            },

            "EDIT_WORKFLOW" => Action::EditWorkflow {
                workflow_id: data["workflow_id"].as_i64().unwrap_or(-1),
                name: data["name"].as_str().map(String::from),
                execution_time: data["execution_time"].as_i64(),
                repeats_every: data["repeats_every"].as_i64(),
                task_root_id: data["task_root_id"].as_i64(),
            },

            "EDIT_TASK" => Action::EditTask {
                task_id: data["task_id"].as_i64().unwrap_or(-1),
                id_workflow: data["id_workflow"].as_i64(),
                name: data["name"].as_str().map(String::from),
                task_filename: data["task_filename"].as_str().map(String::from),
                parent_task: data["parent_task"].as_i64(),
            },

            "DELETE_TASK" => Action::DeleteTask {
                task_id: data["task_id"].as_i64().unwrap_or(-1),
            },
            "DELETE_USER" => Action::DeleteUser {
                user_id: data["user_id"].as_i64().unwrap_or(-1),
            },
            _ => Action::Unknown {
                reason: format!("accion desconocida: {}", action),
            },
        }
    }
}

fn extract_id(data: &Value) -> Option<i64> {
    data.get("id")?.as_i64()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_all_workflows() {
        let action = Action::from_json(r#"{"action": "GET_ALL_WORKFLOWS"}"#);
        assert!(matches!(action, Action::GetAllWorkflows));
    }

    #[test]
    fn test_get_workflow_con_id() {
        let action = Action::from_json(r#"{"action": "GET_WORKFLOW", "data": {"id": 1}}"#);
        assert!(matches!(action, Action::GetWorkflow { id: 1 }));
    }

    #[test]
    fn test_get_workflow_sin_id() {
        let action = Action::from_json(r#"{"action": "GET_WORKFLOW", "data": {}}"#);
        assert!(matches!(action, Action::Unknown { .. }));
    }

    #[test]
    fn test_json_invalido() {
        let action = Action::from_json("esto no es json");
        assert!(matches!(action, Action::Unknown { .. }));
    }

    #[test]
    fn test_accion_desconocida() {
        let action = Action::from_json(r#"{"action": "ACCION_INVENTADA"}"#);
        assert!(matches!(action, Action::Unknown { .. }));
    }

    #[test]
    fn test_create_workflow() {
        let action = Action::from_json(
            r#"{"action": "CREATE_WORKFLOW", "data": {"name": "mi workflow", "execution_time": 1234567890}}"#,
        );
        assert!(matches!(action, Action::CreateWorkflow { .. }));
    }

    #[test]
    fn test_agent_alive() {
        let action = Action::from_json(r#"{"action": "AGENT_ALIVE", "data": {"state": 0}}"#);
        assert!(matches!(action, Action::AgentAlive { state: 0 }));
    }
}
