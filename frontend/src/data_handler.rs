use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use tp3::Persisted;
use tp3::models::workflow::Workflow;
use tp3::services::tcpservice::TcpService;

pub struct DataHandler {
    
    workflows: Arc<Mutex<Vec<Workflow<Persisted>>>>,
    address: String,
    port: u16,
    round_robin_time: u64,
}

impl DataHandler {
    pub fn new(address: &str, port: u16, round_robin_time: u64) -> Self {
        DataHandler {
            workflows: Arc::new(Mutex::new(vec![])),
            address: address.to_string(),
            port,
            round_robin_time,
        }
    }


    pub fn start(&self) {
        let workflows = Arc::clone(&self.workflows);
        let address = self.address.clone();
        let port = self.port;
        let round_robin_time = self.round_robin_time;

        thread::spawn(move || {
            loop {
                
                let service = TcpService::new(address.clone(), port.to_string());
                let message = r#"{"action": "GET_ALL_WORKFLOWS"}"#;

                match service.send(&address, &port.to_string(), message) {
                    Ok(response) => {
                        match serde_json::from_str::<Vec<Workflow<Persisted>>>(&response) {
                            Ok(parsed) => {
                                let mut lock = workflows.lock().unwrap();
                                *lock = parsed;
                            }
                            Err(e) => {
                                eprintln!("[DataHandler] Error parseando respuesta: {}", e);
                            }

                        }
                        
                    },
                    Err(e) => {
                        eprintln!("[DataHandler] Error conectando al Backend: {}", e);
                    }
                }

                thread::sleep(Duration::from_secs(round_robin_time));
            }
        });
    }
}