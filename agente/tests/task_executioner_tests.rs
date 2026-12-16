use agente::task_executioner::{
    TaskExecutioner, EstadoAgente,
    AGENT_STATE_IDLE, AGENT_STATE_RUNNING,
    AGENT_STATE_PAUSED, AGENT_STATE_ERROR
};
use std::sync::{Arc, Mutex};
use std::fs::{self, File};
use std::io::Write;
use std::env;
use agente::MensajeEntrante;

fn setup_executioner() -> (TaskExecutioner, Arc<Mutex<EstadoAgente>>) {
    let estado = Arc::new(Mutex::new(EstadoAgente {
        estado_actual: AGENT_STATE_IDLE,
        logs_pendientes: None,
        current_running_pid: None,
    }));
    (TaskExecutioner::new(Arc::clone(&estado), "127.0.0.1".to_string(), 0, 0, 30), estado)
}

#[test]
fn test_transicion_estado_inicial_alive() {
    let (executioner, _) = setup_executioner();

    let mensaje = MensajeEntrante::AGENT_ALIVE { agent_id: 1 };

    let respuesta = executioner.procesar_mensaje(mensaje);

    assert_eq!(respuesta.agent_state, Some(AGENT_STATE_IDLE));
}

#[test]
fn test_transicion_start_task_cambia_de_idle_a_running() {
    let (executioner, estado) = setup_executioner();

    let dir_tasks = env::current_dir().unwrap().join("scripts");
    fs::create_dir_all(&dir_tasks).unwrap();
    let script_path = dir_tasks.join("dummy_test.sh");
    let mut file = File::create(&script_path).unwrap();
    writeln!(file, "echo 'test'").unwrap();

    let mensaje = MensajeEntrante::START_TASK {
        id: 123,
        id_workflow: 1,
        name: "Tarea de prueba".to_string(),
        task_filename: "dummy_test.sh".to_string()
    };

    let respuesta = executioner.procesar_mensaje(mensaje);

    assert_eq!(respuesta.result, Some(0));

    let estado_interno = estado.lock().unwrap();
    assert_eq!(estado_interno.estado_actual, AGENT_STATE_RUNNING);
    assert!(estado_interno.current_running_pid.is_some(), "Debería haber guardado el PID del proceso");
}

#[test]
fn test_transicion_pause_task_funciona_como_toggle() {
    let (executioner, estado) = setup_executioner();

    {
        let mut e = estado.lock().unwrap();
        e.estado_actual = AGENT_STATE_RUNNING;
        e.current_running_pid = Some(99999);
    }

    let mensaje_pausa = MensajeEntrante::PAUSE_TASK { id: 123 };
    let respuesta_pausa = executioner.procesar_mensaje(mensaje_pausa);

    assert_eq!(respuesta_pausa.agent_state, Some(AGENT_STATE_PAUSED));
    assert_eq!(estado.lock().unwrap().estado_actual, AGENT_STATE_PAUSED);

    let mensaje_reanudar = MensajeEntrante::PAUSE_TASK { id: 123 };
    let respuesta_reanudar = executioner.procesar_mensaje(mensaje_reanudar);

    assert_eq!(respuesta_reanudar.agent_state, Some(AGENT_STATE_RUNNING));
    assert_eq!(estado.lock().unwrap().estado_actual, AGENT_STATE_RUNNING);
}

#[test]
fn test_transicion_set_ready_limpia_memoria_y_vuelve_a_idle() {
    let (executioner, estado) = setup_executioner();

    {
        let mut e = estado.lock().unwrap();
        e.estado_actual = AGENT_STATE_ERROR;
        e.logs_pendientes = Some("Error grave".to_string());
        e.current_running_pid = Some(1234);
    }

    let mensaje = MensajeEntrante::SET_AGENT_READY { id: 123 };
    let respuesta = executioner.procesar_mensaje(mensaje);

    assert_eq!(respuesta.result, Some(0));

    let e = estado.lock().unwrap();
    assert_eq!(e.estado_actual, AGENT_STATE_IDLE);
    assert_eq!(e.logs_pendientes, None);
    assert_eq!(e.current_running_pid, None);
}

#[test]
fn test_pausar_sin_tarea_activa_devuelve_error() {
    let (executioner, _) = setup_executioner();

    let mensaje = MensajeEntrante::PAUSE_TASK { id: 123 };
    let respuesta = executioner.procesar_mensaje(mensaje);

    assert_eq!(respuesta.result, Some(-1));
    assert!(respuesta.logs.unwrap().contains("No active task"));
}