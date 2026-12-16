use std::io::{Read, Write};
use std::net::TcpStream;
use native_tls::TlsStream;
use log::{info, warn};
use crate::MensajeEntrante;
use crate::task_executioner::TaskExecutioner;

pub struct MessageHandler;

impl MessageHandler {
    pub fn manejar_conexion(mut stream: TlsStream<TcpStream>, executioner: TaskExecutioner) {
        let peer = stream.get_ref().peer_addr().unwrap();
        info!("Connection established from: {}", peer);

        let mut buf: Vec<u8> = Vec::new();
        let mut byte = [0u8; 1];
        loop {
            match stream.read(&mut byte) {
                Ok(0) | Err(_) => break,
                Ok(_) if byte[0] == b'\n' => {
                    let linea = String::from_utf8_lossy(&buf).trim().to_string();
                    buf.clear();
                    if linea.is_empty() {
                        break;
                    }
                    Self::procesar_linea(&linea, &mut stream, &executioner);
                }
                Ok(_) => buf.push(byte[0]),
            }
        }
    }

    fn procesar_linea(linea: &str, stream: &mut dyn Write, executioner: &TaskExecutioner) {
        match serde_json::from_str::<MensajeEntrante>(linea) {
            Ok(mensaje_entrante) => {
                let respuesta = executioner.procesar_mensaje(mensaje_entrante);

                if let Ok(json_salida) = serde_json::to_string(&respuesta) {
                    let _ = writeln!(stream, "{}", json_salida);
                }
            }
            Err(_) => {
                warn!("Error parsing incoming JSON: {}", linea);
            }
        }
    }
}
