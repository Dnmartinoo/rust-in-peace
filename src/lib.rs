use serde::{Deserialize, Serialize};
pub mod models {
    pub mod agent;
    pub mod definitions;
    pub mod task;
    pub mod user;
    pub mod workflow;
    pub mod workflow_execution;
}

pub mod components {
    pub mod scheduler;
    pub mod task_manager;
}

pub mod services {
    pub mod agentic_messages;
    pub mod agentic_service;
    pub mod db_services;
    pub mod log_services;
    pub mod repository;
    pub mod session_service;
    pub mod tcpservice;
}

pub mod handlers {
    pub mod action;
    pub mod handler;
    pub mod message_handler;
}

pub mod config;
pub mod defines;
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct NotPersisted;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Persisted { pub id: i64 }
