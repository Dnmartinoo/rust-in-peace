use crate::handlers::action::Action;
use crate::handlers::message_handler::MessageHandler;
use crate::services::log_services;
use crate::services::session_service::SessionServices;
use crate::defines::REQUEST_TIMEOUT;
use native_tls::{Identity, TlsAcceptor, TlsConnector, TlsStream};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

pub struct TcpService {
    address: String,
    port: String,
}

impl TcpService {
    pub fn new(address: String, port: String) -> Self {
        TcpService { address, port }
    }

    pub fn listen<H: MessageHandler>(&self, handler: H, identity: Identity) {
        let ip = format!("{}:{}", self.address, self.port);
        let listener = TcpListener::bind(&ip)
            .unwrap_or_else(|_| panic!("[TcpService] No se pudo bindear en {}", ip));
        log_services::log(format!("[TcpService] Escuchando en {}", ip));

        let acceptor = Arc::new(TlsAcceptor::new(identity).unwrap());
        let handler = Arc::new(handler);
        for stream in listener.incoming() {
            match stream {
                Ok(stream) => {
                    let handler = Arc::clone(&handler);
                    let acceptor = Arc::clone(&acceptor);
                    thread::spawn(move || match acceptor.accept(stream) {
                        Ok(tls_stream) => handle_connection(tls_stream, handler),
                        Err(e) => log_services::log(format!("[TcpService] TLS handshake error: {}", e)),
                    });
                }
                Err(e) => {
                    log_services::log(format!("[TcpService] Error aceptando conexión: {}", e));
                }
            }
        }
    }

    pub fn send(
        &self,
        target_address: &str,
        target_port: &str,
        message: &str,
    ) -> std::io::Result<String> {
        let addr: SocketAddr = format!("{}:{}", target_address, target_port)
            .parse()
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidInput, e))?;
        let tcp = TcpStream::connect_timeout(&addr, Duration::from_secs(REQUEST_TIMEOUT))?;
        tcp.set_read_timeout(Some(Duration::from_secs(REQUEST_TIMEOUT)))?;

        let connector = TlsConnector::builder()
            .danger_accept_invalid_certs(true)
            .build()
            .map_err(std::io::Error::other)?;
        let mut stream = connector
            .connect(target_address, tcp)
            .map_err(std::io::Error::other)?;

        stream.write_all(message.as_bytes())?;
        stream.write_all(b"\n")?;

        let mut response = String::new();
        let mut buf = [0u8; 4096];
        let n = stream.read(&mut buf)?;
        response.push_str(&String::from_utf8_lossy(&buf[..n]));

        Ok(response)
    }
}

fn handle_connection<H: MessageHandler>(mut stream: TlsStream<TcpStream>, handler: Arc<H>) {
    let peer = stream
        .get_ref()
        .peer_addr()
        .map(|a| a.to_string())
        .unwrap_or("desconocido".to_string());
    let mut buffer = [0u8; 4096];
    let mut session = SessionServices::new();

    loop {
        match stream.read(&mut buffer) {
            Ok(0) => {
                break;
            }
            Ok(n) => {
                let message = String::from_utf8_lossy(&buffer[..n]);
                let message = message.trim();
                let action = Action::from_json(message);
                match &action {
                    Action::GetAllWorkflows => {}
                    _ => {
                        log_services::log(format!(
                            "[TcpService] Mensaje recibido de {}: {}",
                            peer, message
                        ));
                    }
                }
                let response = handler.handle(action, &mut session);
                if let Err(e) = stream.write_all(format!("{}\n", response).as_bytes()) {
                    log_services::log(format!(
                        "[TcpService] Error enviando respuesta a {}: {}",
                        peer, e
                    ));
                    break;
                }
            }
            Err(e) => {
                log_services::log(format!("[TcpService] Error leyendo de {}: {}", peer, e));
                break;
            }
        }
    }
}
