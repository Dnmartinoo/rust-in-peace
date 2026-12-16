use std::env;
use std::fs::{self, File};
use std::process::{Command, Stdio, Child};
use std::sync::{Arc, Mutex};
use std::thread;
use std::net::TcpStream;
use std::io::{Write, BufReader, BufRead};
use std::path::Path;
use log::{info, warn};
use native_tls::{TlsConnector, TlsStream};
use serde_json::json;
use crate::{MensajeEntrante, MensajeSaliente};

pub const AGENT_STATE_IDLE: i32 = 0;
pub const AGENT_STATE_RUNNING: i32 = 1;
pub const AGENT_STATE_FINISHED: i32 = 2;
pub const AGENT_STATE_PAUSED: i32 = 3;
pub const AGENT_STATE_ERROR: i32 = -1;

pub const RESULT_OK: i32 = 0;
pub const RESULT_ERROR: i32 = -1;

pub const RESPONSE_OK: u64 = 0;
pub const AGENT_REGISTER_RESPONSE_RESULT: &str = "result";
pub const AGENT_REGISTER_RESPONSE_DATA: &str = "data";
pub const AGENT_REGISTER_RESPONSE_ID: &str = "agent_id";

#[derive(Debug)]
pub struct EstadoAgente {
    pub estado_actual: i32,
    pub logs_pendientes: Option<String>,
    pub current_running_pid: Option<u32>,
}

pub struct TaskExecutioner {
    pub state: Arc<Mutex<EstadoAgente>>,
    pub be_ip: String,
    pub be_port: u16,
    pub agent_id: i64,
    pub recovery_timeout: u64,
}



fn tls_connect(direccion: &str) -> Result<TlsStream<TcpStream>, String> {
    let tcp = TcpStream::connect(direccion).map_err(|e| e.to_string())?;
    let connector = TlsConnector::builder()
        .danger_accept_invalid_certs(true)
        .build()
        .map_err(|e| e.to_string())?;
    let host = direccion.split(':').next().unwrap_or("localhost");
    connector.connect(host, tcp).map_err(|e| e.to_string())
}

impl TaskExecutioner {
    pub fn new(state: Arc<Mutex<EstadoAgente>>, be_ip: String, be_port: u16, agent_id: i64, recovery_timeout: u64) -> Self {
        Self {
            state,
            be_ip,
            be_port,
            agent_id,
            recovery_timeout,
        }
    }

    pub fn register_agent(&self, be_ip: &str, be_port: u16, agent_name: &str, agent_ip: &str, agent_port: u16) -> i64 {
        let direccion = format!("{}:{}", be_ip, be_port);
        info!("Attempting to register with Backend at {}...", direccion);

        let mut stream = match tls_connect(&direccion) {
            Ok(s) => s,
            Err(e) => {
                println!("[ERROR] Failed to connect to Backend at {}: {}", direccion, e);
                return -1;
            }
        };

        if let Err(e) = stream.get_ref().set_read_timeout(Some(std::time::Duration::from_secs(15))) {
            println!("[ERROR] Failed to set timeout: {}", e);
            return -1;
        }

        let msg = json!({
          "action": "REGISTER_AGENT",
          "data": {
              "name": agent_name,
              "ip": agent_ip,
              "port": agent_port.to_string()
          }
        });

        if let Err(e) = writeln!(stream, "{}", msg.to_string()) {
            println!("[ERROR] Failed to send registration message: {}", e);
            return -1;
        }

        let mut response = String::new();
        {
            let mut reader = BufReader::new(&mut stream);
            match reader.read_line(&mut response) {
                Ok(0) => {
                    println!("[ERROR] Backend closed connection without responding");
                    return -1;
                }
                Ok(_) => {
                    println!("Respuesta recibida: {}", response.trim());
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock ||
                    e.kind() == std::io::ErrorKind::TimedOut => {
                    println!("[ERROR] Timeout: backend did not respond in 5 seconds");
                    return -1;
                }
                Err(e) => {
                    println!("[ERROR] Error reading response: {}", e);
                    return -1;
                }
            }
        }

        let resp_json = match serde_json::from_str::<serde_json::Value>(&response) {
            Ok(v) => v,
            Err(e) => {
                println!("[ERROR] Invalid JSON response: {}", e);
                return -1;
            }
        };

        let agent_id = match resp_json["agent_id"].as_i64() {
            Some(id) => id,
            None => {
                println!("[ERROR] Backend did not return agent_id");
                return -1;
            }
        };

        info!("Registration successful. Backend assigned agent_id: {}", agent_id);
        agent_id
    }

    pub fn procesar_mensaje(&self, mensaje: MensajeEntrante) -> MensajeSaliente {
        match mensaje {
            MensajeEntrante::START_TASK { task_filename, .. } => self.start_task(&task_filename),
            MensajeEntrante::AGENT_ALIVE { .. } => self.get_status(),
            MensajeEntrante::SET_AGENT_READY { id } => self.set_ready(id),
            MensajeEntrante::STOP_TASK { id } => self.stop_task(id),
            MensajeEntrante::PAUSE_TASK { id } => self.pause_task(id),
        }
    }

    fn iniciar_proceso_bash(&self, nombre_archivo: &str) -> Result<Child, String> {
        let mut ruta_script = env::current_dir().map_err(|e| format!("Directory error: {}", e))?;
        ruta_script.push("scripts");
        ruta_script.push(nombre_archivo);

        if !ruta_script.exists() {
            return Err(format!("Script not found at: {}", ruta_script.display()));
        }

        let comando_bash = env::var("BASH_PATH").unwrap_or_else(|_| "bash".to_string());
        Command::new(&comando_bash)
            .arg(&ruta_script)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("Failed to invoke Bash: {}", e))
    }

    fn start_task(&self, task_filename: &str) -> MensajeSaliente {
        let timeout = self.recovery_timeout;
        
        if let Err(e) = self.asegurar_archivo(&self.be_ip, self.be_port, self.agent_id, task_filename) {
            warn!("Aborting START_TASK. Failed to obtain file: {}", e);
            return MensajeSaliente { result: Some(RESULT_ERROR), agent_state: None, logs: Some(e) };
        }

        match self.iniciar_proceso_bash(task_filename) {
            Ok(proceso) => {
                let pid = proceso.id();
                info!("Task {} running in background with PID: {}", task_filename, pid);

                {
                    let mut estado = self.state.lock().unwrap();
                    estado.estado_actual = AGENT_STATE_RUNNING;
                    estado.logs_pendientes = None;
                    estado.current_running_pid = Some(pid);
                }

                let estado_background = Arc::clone(&self.state);
                thread::spawn(move || {
                    if let Ok(output) = proceso.wait_with_output() {
                        let mut hubo_error = false;
                        
                        {
                            let mut estado = estado_background.lock().unwrap();
                            if estado.estado_actual == AGENT_STATE_RUNNING || estado.estado_actual == AGENT_STATE_PAUSED {
                                
                                let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
                                let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
                                
                                if output.status.success() {
                                    estado.estado_actual = AGENT_STATE_FINISHED;
                                    estado.logs_pendientes = Some(stdout);
                                    info!("[OK] Task finished with success.");
                                } else {
                                    estado.estado_actual = AGENT_STATE_ERROR;
                                    let msg_error = format!("{}\nBash Errors:\n{}", stdout, stderr);
                                    estado.logs_pendientes = Some(msg_error.clone());
                                    log::error!("[ERROR] Error executing script:\n{}", stderr);
                                    hubo_error = true;
                                }
                                estado.current_running_pid = None;
                            }
                        }
                        if hubo_error {
                            let estado_timer = Arc::clone(&estado_background);
                            thread::spawn(move || {
                                warn!("[WARNING] Agent Error. Waiting {} seconds for auto-recovery...", timeout);
                                thread::sleep(std::time::Duration::from_secs(timeout));
                                
                                let mut estado = estado_timer.lock().unwrap();
                                if estado.estado_actual == AGENT_STATE_ERROR {
                                    info!("[RECOVERY] Timer done. Going back to AGENT IDLE.");
                                    estado.estado_actual = AGENT_STATE_IDLE;
                                    estado.logs_pendientes = None;
                                }
                            });
                        }
                    }
                });

                MensajeSaliente { result: Some(RESULT_OK), agent_state: None, logs: None }
            }
            Err(e) => {
                log::error!("[CRITICAL] Failed to start process: {}", e);
                let error_message = e.clone();
                
                let estado_background = Arc::clone(&self.state);
                thread::spawn(move || {
                    {
                        let mut estado = estado_background.lock().unwrap();
                        estado.estado_actual = AGENT_STATE_ERROR;
                        estado.logs_pendientes = Some(error_message);
                    }
                    warn!("[WARNING] Agent ERROR. waiting {} seconds for auto-recovery..", timeout);
                    thread::sleep(std::time::Duration::from_secs(timeout));
                    let mut estado = estado_background.lock().unwrap();
                    if estado.estado_actual == AGENT_STATE_ERROR {
                        estado.estado_actual = AGENT_STATE_IDLE;
                    }
                });

                MensajeSaliente { result: Some(RESULT_ERROR), agent_state: None, logs: Some(e) }
            }
        }
    }

    fn get_status(&self) -> MensajeSaliente {
        let estado = self.state.lock().unwrap();
        MensajeSaliente { result: None, agent_state: Some(estado.estado_actual), logs: estado.logs_pendientes.clone() }
    }

    fn set_ready(&self, id: u32) -> MensajeSaliente {
        info!("Resetting agent {} to IDLE...", id);
        let mut estado = self.state.lock().unwrap();
        estado.estado_actual = AGENT_STATE_IDLE;
        estado.logs_pendientes = None;
        estado.current_running_pid = None;
        MensajeSaliente { result: Some(RESULT_OK), agent_state: None, logs: None }
    }

    fn stop_task(&self, id: u32) -> MensajeSaliente {
        let mut estado = self.state.lock().unwrap();
        if let Some(pid) = estado.current_running_pid {
            info!("Aborting task {} (PID: {})", id, pid);
            #[cfg(target_os = "windows")]
            let res = Command::new("taskkill").args(&["/F", "/T", "/PID", &pid.to_string()]).status();
            #[cfg(not(target_os = "windows"))]
            let res = Command::new("kill").args(&["-9", &pid.to_string()]).status();

            if res.is_ok() {
                estado.estado_actual = AGENT_STATE_ERROR;
                estado.logs_pendientes = Some("Aborted by STOP_TASK".to_string());
                estado.current_running_pid = None;
                MensajeSaliente { result: Some(RESULT_OK), agent_state: None, logs: None }
            } else {
                MensajeSaliente { result: Some(RESULT_ERROR), agent_state: None, logs: Some("Failed to kill process".to_string()) }
            }
        } else {
            MensajeSaliente { result: Some(RESULT_ERROR), agent_state: None, logs: Some("No active task".to_string()) }
        }
    }

    fn pause_task(&self, id: u32) -> MensajeSaliente {
        let mut estado = self.state.lock().unwrap();
        if let Some(pid) = estado.current_running_pid {
            if estado.estado_actual == AGENT_STATE_RUNNING {
                info!("Pausing task {} (PID: {})", id, pid);
                #[cfg(not(target_os = "windows"))]
                let _ = Command::new("kill").args(&["-STOP", &pid.to_string()]).status();
                #[cfg(target_os = "windows")]
                warn!("Warning: Simulated pause in memory.");

                estado.estado_actual = AGENT_STATE_PAUSED;
                MensajeSaliente { result: Some(RESULT_OK), agent_state: Some(AGENT_STATE_PAUSED), logs: None }
            } else if estado.estado_actual == AGENT_STATE_PAUSED {
                info!("Resuming task {} (PID: {})", id, pid);
                #[cfg(not(target_os = "windows"))]
                let _ = Command::new("kill").args(&["-CONT", &pid.to_string()]).status();
                #[cfg(target_os = "windows")]
                warn!("Warning: Simulated resume in memory.");

                estado.estado_actual = AGENT_STATE_RUNNING;
                MensajeSaliente { result: Some(RESULT_OK), agent_state: Some(AGENT_STATE_RUNNING), logs: None }
            } else {
                MensajeSaliente { result: Some(RESULT_ERROR), agent_state: None, logs: Some("Inactive task".to_string()) }
            }
        } else {
            MensajeSaliente { result: Some(RESULT_ERROR), agent_state: None, logs: Some("No active task".to_string()) }
        }
    }

    pub fn asegurar_archivo(&self, be_ip: &str, be_port: u16, agent_id: i64, filename: &str) -> Result<String, String> {
        let dir_path = "./scripts";
        if !Path::new(dir_path).exists() {
            fs::create_dir_all(dir_path).unwrap();
        }

        let file_path = format!("{}/{}", dir_path, filename);

        if Path::new(&file_path).exists() {
            info!("File {} exists locally", filename);
            return Ok(file_path);
        }

        info!("Cache miss: Requesting file {} from BE on port {}...", filename, be_port);

        let direccion_be = format!("{}:{}", be_ip, be_port);
        let mut stream = tls_connect(&direccion_be).map_err(|e| e.to_string())?;

        let msg = json!({
            "action": "GET_FILE",
            "data": { "agent_id": agent_id, "filename": filename }
        });
        writeln!(stream, "{}", msg.to_string()).map_err(|e| e.to_string())?;

        let mut response = String::new();
        {
            let mut reader = BufReader::new(&mut stream);
            reader.read_line(&mut response).map_err(|e| format!("Error reading from BE: {}", e))?;
        }

        if response.trim().is_empty() {
            return Err("Backend closed connection without responding.".to_string());
        }

        let resp_json: serde_json::Value = serde_json::from_str(&response)
            .map_err(|e| format!("Invalid JSON from BE: {}", e))?;

        if resp_json["error_code"].as_i64() == Some(0) {
            let content = resp_json["content"].as_str().ok_or("JSON does not have 'content' field")?;

            let mut file = File::create(&file_path).map_err(|e| e.to_string())?;
            file.write_all(content.as_bytes()).map_err(|e| e.to_string())?;

            info!("File {} created successfully from JSON.", filename);
            Ok(file_path)
        } else {
            Err(format!("Backend returned error: {:?}", resp_json))
        }
    }
}
