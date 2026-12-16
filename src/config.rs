use serde::Deserialize;
use std::fs;

#[derive(Deserialize)]
pub struct Config {
    pub round_robin_time: u64,
    pub database_name: String,
    pub ip_address: String,
    pub port_frontend: String,
    pub port_agents: String,
    pub port_agent: String,
    pub workflow_execution_tolerance_secs: i64,
    pub request_timeout: u64,
}

pub fn load_config() -> Config {

    let content = fs::read_to_string("src/config.json").expect("config.json not found");
    serde_json::from_str(&content).expect("Invalid config.json format")
}
