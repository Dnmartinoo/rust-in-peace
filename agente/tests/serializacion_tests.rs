use agente::{MensajeEntrante, MensajeSaliente};

#[test]
fn test_deserializacion_start_task() {
    let json_crudo = r#"{"action": "START_TASK", "data": {"id": 123, "id_workflow": 1, "name": "mi tarea", "task_filename": "script.sh"}}"#;
    let parseado: MensajeEntrante = serde_json::from_str(json_crudo).unwrap();
    assert_eq!(
        parseado,
        MensajeEntrante::START_TASK {
            id: 123,
            id_workflow: 1,
            name: "mi tarea".to_string(),
            task_filename: "script.sh".to_string(),
        }
    );
}

#[test]
fn test_serializacion_mensaje_saliente_limpio() {
    let mensaje = MensajeSaliente { result: Some(0), agent_state: None, logs: None };
    let json_generado = serde_json::to_string(&mensaje).unwrap();
    assert_eq!(json_generado, r#"{"result":0}"#);
}

#[test]
fn test_serializacion_mensaje_saliente_con_logs() {
    let mensaje = MensajeSaliente { result: None, agent_state: Some(2), logs: Some("Hola mundo\n".to_string()) };
    let json_generado = serde_json::to_string(&mensaje).unwrap();
    assert_eq!(json_generado, r#"{"agent_state":2,"logs":"Hola mundo\n"}"#);
}

#[test]
fn test_deserializacion_json_invalido_tipo_de_dato() {
    let json_roto = r#"{"action": "START_TASK", "data": {"id": "ciento_veintitres", "id_workflow": 1, "name": "mi tarea", "task_filename": "script.sh"}}"#;
    let parseado = serde_json::from_str::<MensajeEntrante>(json_roto);
    assert!(parseado.is_err());
}

#[test]
fn test_deserializacion_json_incompleto() {
    let json_incompleto = r#"{"action": "START_TASK", "data": {"id": 123, "id_workflow": 1, "name": "mi tarea"}}"#;
    let parseado = serde_json::from_str::<MensajeEntrante>(json_incompleto);
    assert!(parseado.is_err());
}

#[test]
fn test_deserializacion_accion_desconocida() {
    let json_desconocido = r#"{"action": "EXPLODE_AGENT", "data": {"id": 1}}"#;
    let parseado = serde_json::from_str::<MensajeEntrante>(json_desconocido);
    assert!(parseado.is_err());
}

#[test]
fn test_deserializacion_stop_task() {
    let json_crudo = r#"{"action": "STOP_TASK", "data": {"id": 33}}"#;
    let parseado: MensajeEntrante = serde_json::from_str(json_crudo).unwrap();
    assert_eq!(parseado, MensajeEntrante::STOP_TASK { id: 33 });
}

#[test]
fn test_deserializacion_pause_task() {
    let json_crudo = r#"{"action": "PAUSE_TASK", "data": {"id": 7}}"#;
    let parseado: MensajeEntrante = serde_json::from_str(json_crudo).unwrap();
    assert_eq!(parseado, MensajeEntrante::PAUSE_TASK { id: 7 });
}

#[test]
fn test_deserializacion_set_agent_ready() {
    let json_crudo = r#"{"action": "SET_AGENT_READY", "data": {"id": 99}}"#;
    let parseado: MensajeEntrante = serde_json::from_str(json_crudo).unwrap();
    assert_eq!(parseado, MensajeEntrante::SET_AGENT_READY { id: 99 });
}

#[test]
fn test_deserializacion_agent_alive() {
    let json_crudo = r#"{"action": "AGENT_ALIVE", "data": {"agent_id": 1001}}"#;
    let parseado: MensajeEntrante = serde_json::from_str(json_crudo).unwrap();
    assert_eq!(parseado, MensajeEntrante::AGENT_ALIVE { agent_id: 1001 });
}

#[test]
fn test_deserializacion_start_task_con_caracteres_especiales() {
    let json_crudo = r#"{"action": "START_TASK", "data": {"id": 0, "id_workflow": 0, "name": "tarea \"especial\" / path", "task_filename": "C:\\scripts\\run.sh"}}"#;
    let parseado: MensajeEntrante = serde_json::from_str(json_crudo).unwrap();
    assert_eq!(
        parseado,
        MensajeEntrante::START_TASK {
            id: 0,
            id_workflow: 0,
            name: r#"tarea "especial" / path"#.to_string(),
            task_filename: r"C:\scripts\run.sh".to_string(),
        }
    );
}

#[test]
fn test_roundtrip_mensaje_saliente_completo() {
    let original = MensajeSaliente { result: Some(-1), agent_state: Some(3), logs: Some("error en línea 2\n".to_string()) };
    let json = serde_json::to_string(&original).unwrap();
    let reconstruido: MensajeSaliente = serde_json::from_str(&json).unwrap();
    assert_eq!(reconstruido, original);
}

#[test]
fn test_serializacion_mensaje_saliente_vacio() {
    let mensaje = MensajeSaliente { result: None, agent_state: None, logs: None };
    let json_generado = serde_json::to_string(&mensaje).unwrap();
    assert_eq!(json_generado, r#"{}"#);
}

#[test]
fn test_serializacion_mensaje_saliente_todos_los_campos() {
    let mensaje = MensajeSaliente { result: Some(0), agent_state: Some(1), logs: Some("stdout".to_string()) };
    let json_generado = serde_json::to_string(&mensaje).unwrap();
    assert_eq!(json_generado, r#"{"result":0,"agent_state":1,"logs":"stdout"}"#);
}

#[test]
fn test_deserializacion_json_malformado() {
    let json_invalido = r#"{"action": "START_TASK", "data": {"id": 123"#;
    let parseado = serde_json::from_str::<MensajeEntrante>(json_invalido);
    assert!(parseado.is_err());
}

#[test]
fn test_deserializacion_sin_campo_action() {
    let json_sin_action = r#"{"data": {"id": 1}}"#;
    let parseado = serde_json::from_str::<MensajeEntrante>(json_sin_action);
    assert!(parseado.is_err());
}

#[test]
fn test_deserializacion_stop_task_campo_incorrecto() {
    let json_mal_campo = r#"{"action": "STOP_TASK", "data": {"agent_id": 1}}"#;
    let parseado = serde_json::from_str::<MensajeEntrante>(json_mal_campo);
    assert!(parseado.is_err());
}