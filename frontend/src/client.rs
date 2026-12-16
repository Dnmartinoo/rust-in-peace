use std::io::{ Read, Write};
use std::net::TcpStream;
use native_tls::{TlsConnector, TlsStream};
use std::sync::OnceLock;
use std::sync::Mutex;
use crate::definition::{IP_ADDRESS, PORT_FRONTEND};

static CONNECTION: OnceLock<Mutex<Option<TlsStream<TcpStream>>>> = OnceLock::new();
fn connection() -> &'static Mutex<Option<TlsStream<TcpStream>>> {
    CONNECTION.get_or_init(|| Mutex::new(None))
}
fn connect() -> Result<TlsStream<TcpStream>, String> {
    let addr = format!("{}:{}", IP_ADDRESS, PORT_FRONTEND);
    let tcp = TcpStream::connect(addr.as_str()).map_err(|e| format!("Can not connect:{}", e))?;
    let connector = TlsConnector::builder()
        .danger_accept_invalid_certs(true)
        .build()
        .map_err(|e| format!("TLS build error:{}", e))?;
    connector
        .connect(IP_ADDRESS, tcp)
        .map_err(|e| format!("TLS handshake:{}", e))
}

#[derive(serde::Deserialize)]
struct ActionResponse{
    error_code:i32,
    #[serde(default)]
    message: Option<String>,
    #[serde(default)]
    is_admin: Option<bool>,
}


fn send_action(json: &str) -> Result<String, String> {

    let mut guard = connection().lock().unwrap();
    if guard.is_none(){
        *guard = Some(connect()?);
    }

    let msg = format!("{}\n", json);

    let mut buf = [0u8; 4096];

    let result = (|| -> Result<String,String>{
        let stream= guard.as_mut().unwrap();
        stream.write_all(msg.as_bytes()).map_err(|e| format!("Error sending:{}", e))?;
        let n = stream.read(&mut buf).map_err(|e| format!("Error writing:{}",e))?;
        if n == 0{
            return Err("Connection closed for the server".to_string());
        }
        Ok(String::from_utf8_lossy(&buf[0..n]).to_string())
    })();
    match result {
        Ok(resp) => Ok(resp),
        Err(_) => {
            *guard = Some(connect()?);
            let stream = guard.as_mut().unwrap();
            stream.write_all(msg.as_bytes()).map_err(|e| format!("Error sending:{}", e))?;
            let n = stream.read(&mut buf).map_err(|e| format!("Error reading:{}",e))?;
            if n == 0{
                *guard = None;
                return Err("Connection closed for the service".to_string());
            }
            Ok(String::from_utf8_lossy(&buf[..n]).trim().to_string())
        }
    }

}
fn validate_of_credentials(username:&str, password:&str)-> Result<(), String>{

    if username.trim().is_empty() || password.is_empty() {
        return Err("User and password are required.".to_string());
    }
    if username.chars().count() > 10 || password.chars().count() > 10 {
        return Err("Username and password must be less than 11 characters.".to_string());
    }
    Ok(())
}
fn parse_response(raw: &str) -> Result<bool, String>{
    let res:ActionResponse = serde_json::from_str(&raw).map_err(|e| format!("Response invalid of service: {}", e))?;
    if res.error_code == 0{
        Ok(res.is_admin.unwrap_or(false))
    }else{
        Err(res.message.unwrap_or_else(|| "User or password are incorrect".to_string()))
    }
}
pub fn login(username:&str, password:&str) -> Result<bool, String>{
    validate_of_credentials(username, password)?;
    let json = serde_json::json!({
        "action": "LOGIN",
        "data": {"username":username,"password":password}
    }).to_string();
    let raw = send_action(&json)?;
    parse_response(&raw)
}
pub fn get_all_workflows() -> Result<String, String> {
    send_action(r#"{"action": "GET_ALL_WORKFLOWS"}"#)
}
pub fn create_workflow(
    name: &str,
    execution_time: Option<i64>,
    repeats_every: Option<i64>,
) -> Result<String, String> {
    let json = serde_json::json!({
        "action":"CREATE_WORKFLOW",
        "data": {
            "name":name,
            "execution_time": execution_time,
            "repeats_every": repeats_every,
            "creation_date": null,
            "task_root_id": null,
        }
    })
    .to_string();
    send_action(&json)
}
pub fn edit_workflow(id: i64, name: &str, execution_time: Option<i64>, repeats_every: Option<i64>) -> Result<String, String> {
    let json = serde_json::json!({
        "action":"EDIT_WORKFLOW",
        "data": {
            "workflow_id": id,
            "name": name,
            "execution_time": execution_time,
            "repeats_every": repeats_every
        }
    })
    .to_string();
    send_action(&json)
}
pub fn delete_workflow(id: i64) -> Result<(), String> {
    let raw = send_action(&serde_json::json!({"action":"DELETE_WORKFLOW","data":{"id":id}}).to_string())?;
    let value: serde_json::Value = serde_json::from_str(&raw)
        .map_err(|e| format!("Respuesta inválida: {}", e))?;
    let error_code = value["error_code"].as_i64().unwrap_or(-1);
    if error_code == 0 {
        Ok(())
    } else {
        let msg = value["message"].as_str().unwrap_or("Error eliminando workflow");
        Err(msg.to_string())
    }
}



pub fn get_all_tasks(id_workflow: i64) -> Result<String, String> {
    send_action(
        &serde_json::json!({"action":"GET_ALL_TASKS","data":{"id_workflow":id_workflow}})
            .to_string(),
    )
}
pub fn create_task(
    id_workflow: i64,
    name: &str,
    task_filename: &str,
    parent_task: Option<i64>,
) -> Result<String, String> {
    let json = serde_json::json!({
        "action":"CREATE_TASK",
        "data":{
            "id_workflow":id_workflow,
            "name":name,
            "task_filename":task_filename,
            "parent_task":parent_task,
        }
    })
    .to_string();
    send_action(&json)
}

pub fn edit_task(
    task_id: i64,
    id_workflow: Option<i64>,
    name: &str,
    task_filename: &str,
    parent_task: Option<i64>,
) -> Result<(), String> {
    let json = serde_json::json!({
        "action":"EDIT_TASK",
        "data":{
            "task_id": task_id,
            "id_workflow": id_workflow,
            "name": name,
            "task_filename": task_filename,
            "parent_task": parent_task,
        }
    })
    .to_string();
    let raw = send_action(&json)?;
    let value: serde_json::Value = serde_json::from_str(&raw)
        .map_err(|e| format!("Respuesta inválida: {}", e))?;
    let error_code = value["error_code"].as_i64().unwrap_or(-1);
    if error_code == 0 {
        Ok(())
    } else {
        let msg = value["message"].as_str().unwrap_or("Error editando tarea");
        Err(msg.to_string())
    }
}

pub fn get_all_agents() -> Result<String, String> {
    send_action(r#"{"action":"GET_ALL_AGENTS"}"#)
}

pub fn start_agent(id:i64)-> Result<String, String>{
    send_action(&serde_json::json!({"action": "START_AGENT","data": {"id":id}}).to_string())
}
pub fn pause_agent(id:i64) -> Result<String, String> {
    send_action(&serde_json::json!({"action": "PAUSE_AGENT","data": {"id":id}}).to_string())
}
pub fn stop_agent(id:i64) -> Result<String,String> {
    send_action(&serde_json::json!({"action": "STOP_AGENT","data": {"id":id}}).to_string())
}
pub fn set_workflow_root_task(workflow_id: i64, task_id: i64) -> Result<String, String> {
    send_action(
        &serde_json::json!({
            "action": "SET_WORKFLOW_ROOT_TASK",
            "data": {
                "workflow_id": workflow_id,
                "task_id": task_id
            }
        })
        .to_string(),
    )
}

pub fn get_all_workflow_executions() -> Result<String, String> {
    send_action(r#"{"action":"GET_ALL_WORKFLOW_EXECUTIONS"}"#)
}

pub fn get_all_users() -> Result<String, String> {
    send_action(r#"{"action":"GET_ALL_USERS"}"#)
}

pub fn edit_user(id: i64, name: &str, password: Option<&str>, is_admin: bool) -> Result<String, String> {
    let json = serde_json::json!({
        "action":"EDIT_USER",
        "data": { "user_id": id, "name": name, "password": password, "is_admin": is_admin }
    })
    .to_string();
    send_action(&json)
}

pub fn register_user(name: &str, username: &str, password: &str, is_admin: bool) -> Result<String, String> {
    let json = serde_json::json!({
        "action":"REGISTER",
        "data": { "name": name, "username": username, "password": password, "is_admin": is_admin }
    })
    .to_string();
    send_action(&json)
}
pub fn delete_user(id: i64) -> Result<String, String> {
    send_action(&serde_json::json!({"action":"DELETE_USER","data":{"user_id":id}}).to_string())
}
pub fn delete_task(id: i64) -> Result<(), String> {
    let raw = send_action(&serde_json::json!({"action":"DELETE_TASK","data":{"task_id":id}}).to_string())?;
    let value: serde_json::Value = serde_json::from_str(&raw)
        .map_err(|e| format!("Respuesta inválida: {}", e))?;
    let error_code = value["error_code"].as_i64().unwrap_or(-1);
    if error_code == 0 {
        Ok(())
    } else {
        let msg = value["message"].as_str().unwrap_or("Error eliminando tarea");
        Err(msg.to_string())
    }
}


#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn test_validate_of_credentials_empties(){
        let res = validate_of_credentials(" "," ");
        assert_eq!(res.unwrap_err(),"User and password are required.");
    }
    #[test]
    fn test_validate_of_credential_admin_ok(){
        let res = validate_of_credentials("root","Geheim");
        assert!(res.is_ok());
    }
    #[test]
    fn test_validate_of_credentials_long_username(){
        let res = validate_of_credentials("daniela2026","Geheim");
        assert_eq!(res.unwrap_err(),"Username and password must be less than 11 characters.");
    }
    #[test]
    fn test_validate_of_credentials_long_password(){
        let res = validate_of_credentials("daniela","12345678910");
        assert_eq!(res.unwrap_err(),"Username and password must be less than 11 characters.");
    }
    #[test]
    fn test_parse_response_successful() {
        let raw = r#"{"error_code":0}"#;
        let res = parse_response(raw);
        assert!(res.is_ok());
    }
    #[test]
    fn test_parse_reponse_error(){
        let raw = r#"{"error_code":-1}"#;
        let res = parse_response(raw);
        assert_eq!(res.unwrap_err(),"User or password are incorrect");
    }
}