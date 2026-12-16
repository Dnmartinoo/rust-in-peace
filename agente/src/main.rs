use std::fs;
use std::net::{TcpListener, TcpStream};
use std::io::Write;
use std::sync::{Arc, Mutex};
use std::thread;
use std::process;
use log::info;
use native_tls::{Identity, TlsAcceptor, TlsConnector};
use serde::Deserialize;
use serde_json::json;
use simplelog::*;
use std::fs::OpenOptions;

use agente::task_executioner::{TaskExecutioner, EstadoAgente, AGENT_STATE_IDLE};
use agente::message_handler::MessageHandler;

#[derive(Deserialize, Debug, Clone)]
pub struct Configuracion {
    pub ip: String,
    pub puerto: u16,
    pub nombre: String,
    pub log_level: String,
    pub backend_ip: String,
    pub backend_puerto: u16,
    pub recovery_timeout: u64,
}

fn start_executioner(config: &Configuracion, estado: Arc<Mutex<EstadoAgente>>) -> i64 {
    let executioner = TaskExecutioner::new(Arc::clone(&estado), config.backend_ip.clone(), config.backend_puerto, 0, config.recovery_timeout);
    let agent_id = executioner.register_agent(
        &config.backend_ip,
        config.backend_puerto,
        &config.nombre,
        &config.ip,
        config.puerto
    );
    let be_ip = config.backend_ip.clone();
    let be_port = config.backend_puerto;

    ctrlc::set_handler(move || {
        info!("Shutdown signal detected. Unregistering agent {} from backend...", agent_id);

        if let Ok(tcp) = TcpStream::connect(format!("{}:{}", be_ip, be_port)) {
            let connector = TlsConnector::builder()
                .danger_accept_invalid_certs(true)
                .build()
                .unwrap();
            if let Ok(mut stream) = connector.connect(&be_ip, tcp) {
                let msg = json!({
                    "action": "UNREGISTER_AGENT",
                    "data": { "agent_id": agent_id }
                });
                let _ = writeln!(stream, "{}", msg.to_string());
            }
        }

        process::exit(0);
    }).expect("Error setting Ctrl-C handler");
    agent_id
}

fn main() {
    let archivo_log = OpenOptions::new()
        .create(true)
        .append(true)
        .open("agent.log")
        .unwrap();

    CombinedLogger::init(vec![
        TermLogger::new(
            LevelFilter::Info,
            Config::default(),
            TerminalMode::Mixed,
            ColorChoice::Auto,
        ),
        WriteLogger::new(
            LevelFilter::Info,
            Config::default(),
            archivo_log,
        ),
    ]).expect("Error al inicializar el logger dual");

    let config_str = fs::read_to_string("config.json")
        .expect("config.json file not found.");
    let config: Configuracion = serde_json::from_str(&config_str)
        .expect("Invalid config.json format");

    let cert_bytes = fs::read("identity.p12").expect("identity.p12 no encontrado");
    let identity = Identity::from_pkcs12(&cert_bytes, &std::env::var("IDENTITY_PASSWORD").expect("Set IDENTITY_PASSWORD using your local .env")).expect("identity.p12 inválido");
    let acceptor = Arc::new(TlsAcceptor::new(identity).unwrap());

    let estado_compartido = Arc::new(Mutex::new(EstadoAgente {
        estado_actual: AGENT_STATE_IDLE,
        logs_pendientes: None,
        current_running_pid: None,
    }));
    
    let recovery_timeout = config.recovery_timeout;
    let agent_id = start_executioner(&config, Arc::clone(&estado_compartido));
    let direccion = format!("{}:{}", config.ip, config.puerto);
    let listener = TcpListener::bind(&direccion).unwrap();
    
    info!("Starting Agent...");
    info!("Agent {} (ID: {}) listening for requests on {}", config.nombre, agent_id, direccion);

    for stream in listener.incoming().flatten() {
        let estado_clonado = Arc::clone(&estado_compartido);
        let backend_ip = config.backend_ip.clone();
        let backend_puerto = config.backend_puerto;
        let acceptor = Arc::clone(&acceptor);

        thread::spawn(move || {
            match acceptor.accept(stream) {
                Ok(tls_stream) => {
                    let executioner = TaskExecutioner::new(estado_clonado, backend_ip, backend_puerto, agent_id, recovery_timeout);
                    MessageHandler::manejar_conexion(tls_stream, executioner);
                }
                Err(e) => log::warn!("TLS accept error: {}", e),
            }
        });
    }
}