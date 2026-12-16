use serde::{Deserialize, Serialize};

pub mod task_executioner;
pub mod message_handler;

#[allow(non_camel_case_types)]
#[derive(Serialize, Deserialize, Debug, PartialEq)]
#[serde(tag = "action", content = "data")]
pub enum MensajeEntrante {
    START_TASK { id: u32, id_workflow: u32, name: String, task_filename: String },
    STOP_TASK { id: u32 },
    PAUSE_TASK { id: u32 },
    SET_AGENT_READY { id: u32 },
    AGENT_ALIVE { agent_id: u32 },
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct MensajeSaliente {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_state: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logs: Option<String>,
}