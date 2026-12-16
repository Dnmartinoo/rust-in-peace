use std::sync::atomic::{AtomicU64, Ordering};
use tp3::models::agent::Agent;
use tp3::models::definitions::{AgentState, QUINCE_MINUTOS_EN_SEGUNDOS};
use tp3::models::task::Task;
use tp3::models::workflow::Workflow;
use tp3::services::db_services::DBServices;
use tp3::services::repository::Repository;

static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

fn now_seconds_since_midnight() -> i64 {
    use chrono::{Local, Timelike};
    let now = Local::now();
    (now.hour() * 3600 + now.minute() * 60 + now.second()) as i64
}

fn setup() -> (DBServices, String) {
    let n = TEST_COUNTER.fetch_add(1, Ordering::SeqCst);
    let db_name = format!("test_workflow_{}.db", n);
    let _ = std::fs::remove_file(&db_name);
    let db = DBServices::new(Some(&db_name));
    db.init_db().expect("failed to init test db");
    (db, db_name)
}

fn teardown(db_name: &str) {
    let _ = std::fs::remove_file(db_name);
}

//        T1 (root)
//       /         \
//      T2          T3
//      |            |
//      T4          T5

#[test]
fn test_hexagono_ejecucion_paralela() {
    let (db, db_name) = setup();

    let w = db
        .create_workflow(Workflow::new(
            Some("Hexagono".to_string()),
            Some(0),
            Some(900),
            Some(0),
            None,
            None,
            None,
        ))
        .unwrap();

    let t1 = db
        .create_task(Task::new(
            Some(w.id()),
            Some("T1-root".to_string()),
            Some("script.sh".to_string()),
            None,
        ))
        .unwrap();
    let t2 = db
        .create_task(Task::new(
            Some(w.id()),
            Some("T2".to_string()),
            Some("script.sh".to_string()),
            Some(t1.id()),
        ))
        .unwrap();
    let t3 = db
        .create_task(Task::new(
            Some(w.id()),
            Some("T3".to_string()),
            Some("script.sh".to_string()),
            Some(t1.id()),
        ))
        .unwrap();
    let t4 = db
        .create_task(Task::new(
            Some(w.id()),
            Some("T4".to_string()),
            Some("script.sh".to_string()),
            Some(t2.id()),
        ))
        .unwrap();
    let t5 = db
        .create_task(Task::new(
            Some(w.id()),
            Some("T5".to_string()),
            Some("script.sh".to_string()),
            Some(t3.id()),
        ))
        .unwrap();

    db.set_workflow_root_task(w.id(), t1.id()).unwrap();

    let desde_t1 = db.get_all_pointing_tasks(&t1).unwrap();
    assert_eq!(desde_t1.len(), 2); // T2 y T3 — rama paralela

    let desde_t2 = db.get_all_pointing_tasks(&t2).unwrap();
    assert_eq!(desde_t2.len(), 1);
    assert_eq!(desde_t2[0].id(), t4.id());

    let desde_t3 = db.get_all_pointing_tasks(&t3).unwrap();
    assert_eq!(desde_t3.len(), 1);
    assert_eq!(desde_t3[0].id(), t5.id());

    assert_eq!(db.get_all_pointing_tasks(&t4).unwrap().len(), 0); // hoja
    assert_eq!(db.get_all_pointing_tasks(&t5).unwrap().len(), 0); // hoja

    let agt1 = db
        .create_agent(Agent::new(
            Some("Agent 1".to_string()),
            AgentState::Idle,
            None,
            None,
            None,
            None,
            None,
        ))
        .unwrap();
    let agt2 = db
        .create_agent(Agent::new(
            Some("Agent 2".to_string()),
            AgentState::Idle,
            None,
            None,
            None,
            None,
            None,
        ))
        .unwrap();
    assert_eq!(db.get_all_available_agents().unwrap().len(), 2);

    db.set_task_as_running(t2.id()).unwrap();
    db.set_task_as_running(t3.id()).unwrap();
    db.set_agent_as_running(agt1.id(), t2.id(), t2.id_workflow()).unwrap();
    db.set_agent_as_running(agt2.id(), t3.id(), t3.id_workflow()).unwrap();

    assert_eq!(db.get_all_available_agents().unwrap().len(), 0);

    assert_eq!(db.get_all_pointing_tasks(&t1).unwrap().len(), 0);

    assert_eq!(db.get_all_pointing_tasks(&t2).unwrap().len(), 1);
    assert_eq!(db.get_all_pointing_tasks(&t3).unwrap().len(), 1);

    teardown(&db_name);
}

#[test]
fn test_tres_workflows_tres_tareas_tres_agentes() {
    let (db, db_name) = setup();

    // 3 Workflows, cada uno con 3 tareas encadenadas
    for i in 1..=3 {
        let w = db
            .create_workflow(Workflow::new(
                Some(format!("Workflow {}", i)),
                Some(now_seconds_since_midnight()),
                Some(QUINCE_MINUTOS_EN_SEGUNDOS as i64),
                Some(0),
                None,
                None,
                None,
            ))
            .unwrap();  

        let t1 = db
            .create_task(Task::new(
                Some(w.id()),
                Some(format!("W{}-Tarea 1", i)),
                Some("script.sh".to_string()),
                None,
            ))
            .unwrap();
        let t2 = db
            .create_task(Task::new(
                Some(w.id()),
                Some(format!("W{}-Tarea 2", i)),
                Some("script.sh".to_string()),
                Some(t1.id()),
            ))
            .unwrap();
        let _t3 = db
            .create_task(Task::new(
                Some(w.id()),
                Some(format!("W{}-Tarea 3", i)),
                Some("script.sh".to_string()),
                Some(t2.id()),
            ))
            .unwrap();

        db.set_workflow_root_task(w.id(), t1.id()).unwrap();

        // Verificar que la root task quedo bien asociada
        let loaded = db.get_one_workflow(w.id()).unwrap();
        assert_eq!(loaded.task_root_id(), Some(t1.id()));

        // Verificar cadena: t1 → t2 → t3
        let pointing_t1 = db.get_all_pointing_tasks(&t1).unwrap();
        assert_eq!(pointing_t1.len(), 1);
        assert_eq!(pointing_t1[0].id(), t2.id());

        let pointing_t2 = db.get_all_pointing_tasks(&t2).unwrap();
        assert_eq!(pointing_t2.len(), 1);
    }

    // 3 Agentes idle
    for i in 1..=3 {
        let agt = Agent::new(
            Some(format!("Agent {}", i)),
            AgentState::Idle,
            None,
            None,
            None,
            None,
            None,
        );
        let agt = db.create_agent(agt).unwrap();
        assert!(agt.id() > 0);
    }

    // Verificar totales
    let next_workflows = db.get_next_workflows().unwrap();
    assert_eq!(next_workflows.len(), 3);

    let available_agents = db.get_all_available_agents().unwrap();
    assert_eq!(available_agents.len(), 3);

    teardown(&db_name);
}

#[test]
fn test_crear_workflow() {
    let (db, db_name) = setup();

    let w = Workflow::new(
        Some("Workflow 1".to_string()),
        Some(0),
        Some(QUINCE_MINUTOS_EN_SEGUNDOS as i64),
        Some(0),
        None,
        None,
        None,
    );
    let w = db.create_workflow(w).expect("create_workflow failed");

    assert!(w.id() > 0);
    assert_eq!(w.name(), Some("Workflow 1"));
    assert_eq!(w.last_execution(), None);

    teardown(&db_name);
}

#[test]
fn test_crear_cadena_de_tareas() {
    let (db, db_name) = setup();

    let w = Workflow::new(
        Some("W".to_string()),
        Some(0),
        Some(900),
        Some(0),
        None,
        None,
        None,
    );
    let w = db.create_workflow(w).unwrap();

    let t1 = Task::new(
        Some(w.id()),
        Some("Tarea 1".to_string()),
        Some("script.sh".to_string()),
        None,
    );
    let t1 = db.create_task(t1).unwrap();
    assert!(t1.id() > 0);
    assert_eq!(t1.parent_task(), None);

    let t2 = Task::new(
        Some(w.id()),
        Some("Tarea 2".to_string()),
        Some("script.sh".to_string()),
        Some(t1.id()),
    );
    let t2 = db.create_task(t2).unwrap();
    assert_eq!(t2.parent_task(), Some(t1.id()));

    let t3 = Task::new(
        Some(w.id()),
        Some("Tarea 3".to_string()),
        Some("script.sh".to_string()),
        Some(t2.id()),
    );
    let t3 = db.create_task(t3).unwrap();
    assert_eq!(t3.parent_task(), Some(t2.id()));

    db.set_workflow_root_task(w.id(), t1.id()).unwrap();
    let loaded = db.get_one_workflow(w.id()).unwrap();
    assert_eq!(loaded.task_root_id(), Some(t1.id()));

    teardown(&db_name);
}

#[test]
fn test_get_all_pointing_tasks() {
    let (db, db_name) = setup();

    let w = Workflow::new(
        Some("W".to_string()),
        Some(0),
        Some(900),
        Some(0),
        None,
        None,
        None,
    );
    let w = db.create_workflow(w).unwrap();

    let t1 = db
        .create_task(Task::new(
            Some(w.id()),
            Some("T1".to_string()),
            Some("s.sh".to_string()),
            None,
        ))
        .unwrap();
    let t2 = db
        .create_task(Task::new(
            Some(w.id()),
            Some("T2".to_string()),
            Some("s.sh".to_string()),
            Some(t1.id()),
        ))
        .unwrap();
    let _t3 = db
        .create_task(Task::new(
            Some(w.id()),
            Some("T3".to_string()),
            Some("s.sh".to_string()),
            Some(t1.id()),
        ))
        .unwrap();

    let pointing = db.get_all_pointing_tasks(&t1).unwrap();
    assert_eq!(pointing.len(), 2);

    let pointing_from_t2 = db.get_all_pointing_tasks(&t2).unwrap();
    assert_eq!(pointing_from_t2.len(), 0);

    teardown(&db_name);
}

#[test]
fn test_get_next_workflows_solo_devuelve_no_ejecutados() {
    let (db, db_name) = setup();

    let w1 = db
        .create_workflow(Workflow::new(
            Some("W1".to_string()),
            Some(now_seconds_since_midnight()),
            Some(900),
            Some(0),
            None,
            None,
            None,
        ))
        .unwrap();
    let _w2 = db
        .create_workflow(Workflow::new(
            Some("W2".to_string()),
            Some(now_seconds_since_midnight()),
            Some(900),
            Some(0),
            None,
            None,
            None,
        ))
        .unwrap();

    db.update_workflow_execution_time(w1.id()).unwrap();

    let next = db.get_next_workflows().unwrap();
    assert_eq!(next.len(), 1);
    assert_ne!(next[0].id(), w1.id());

    teardown(&db_name);
}

#[test]
fn test_crear_dos_workflows_con_tareas() {
    let (db, db_name) = setup();

    // Workflow 1: T1 → T2 → T3
    let w1 = db
        .create_workflow(Workflow::new(
            Some("Workflow 1".to_string()),
            Some(now_seconds_since_midnight()),
            Some(QUINCE_MINUTOS_EN_SEGUNDOS as i64),
            Some(0),
            None,
            None,
            None,
        ))
        .unwrap();
    let t1 = db
        .create_task(Task::new(
            Some(w1.id()),
            Some("Tarea 1".to_string()),
            Some("script.sh".to_string()),
            None,
        ))
        .unwrap();
    let t2 = db
        .create_task(Task::new(
            Some(w1.id()),
            Some("Tarea 2".to_string()),
            Some("script.sh".to_string()),
            Some(t1.id()),
        ))
        .unwrap();
    let _t3 = db
        .create_task(Task::new(
            Some(w1.id()),
            Some("Tarea 3".to_string()),
            Some("script.sh".to_string()),
            Some(t2.id()),
        ))
        .unwrap();
    db.set_workflow_root_task(w1.id(), t1.id()).unwrap();

    // Workflow 2: T4 → T5 → T6
    let w2 = db
        .create_workflow(Workflow::new(
            Some("Workflow 2".to_string()),
            Some(now_seconds_since_midnight()),
            Some(QUINCE_MINUTOS_EN_SEGUNDOS as i64),
            Some(0),
            None,
            None,
            None,
        ))
        .unwrap();
    let t4 = db
        .create_task(Task::new(
            Some(w2.id()),
            Some("Tarea 4".to_string()),
            Some("script.sh".to_string()),
            None,
        ))
        .unwrap();
    let t5 = db
        .create_task(Task::new(
            Some(w2.id()),
            Some("Tarea 5".to_string()),
            Some("script.sh".to_string()),
            Some(t4.id()),
        ))
        .unwrap();
    let _t6 = db
        .create_task(Task::new(
            Some(w2.id()),
            Some("Tarea 6".to_string()),
            Some("script.sh".to_string()),
            Some(t5.id()),
        ))
        .unwrap();
    db.set_workflow_root_task(w2.id(), t4.id()).unwrap();

    let loaded_w1 = db.get_one_workflow(w1.id()).unwrap();
    assert_eq!(loaded_w1.task_root_id(), Some(t1.id()));

    let loaded_w2 = db.get_one_workflow(w2.id()).unwrap();
    assert_eq!(loaded_w2.task_root_id(), Some(t4.id()));

    let next = db.get_next_workflows().unwrap();
    assert_eq!(next.len(), 2);

    teardown(&db_name);
}

#[test]
fn test_crear_agentes() {
    let (db, db_name) = setup();

    let agt1 = Agent::new(
        Some("Agent 1".to_string()),
        AgentState::Idle,
        None,
        None,
        None,
        None,
        None,
    );
    let agt1 = db.create_agent(agt1).unwrap();
    assert!(agt1.id() > 0);

    let agt2 = Agent::new(
        Some("Agent 2".to_string()),
        AgentState::Idle,
        None,
        None,
        None,
        None,
        None,
    );
    let agt2 = db.create_agent(agt2).unwrap();
    assert!(agt2.id() > 0);
    assert_ne!(agt1.id(), agt2.id());

    let disponibles = db.get_all_available_agents().unwrap();
    assert_eq!(disponibles.len(), 2);

    teardown(&db_name);
}

#[test]
fn test_agente_pasa_a_running_y_deja_de_estar_disponible() {
    let (db, db_name) = setup();

    let w = db
        .create_workflow(Workflow::new(
            Some("W".to_string()),
            Some(0),
            Some(900),
            Some(0),
            None,
            None,
            None,
        ))
        .unwrap();
    let t = db
        .create_task(Task::new(
            Some(w.id()),
            Some("T".to_string()),
            Some("s.sh".to_string()),
            None,
        ))
        .unwrap();

    let agt = db
        .create_agent(Agent::new(
            Some("Agent 1".to_string()),
            AgentState::Idle,
            None,
            None,
            None,
            None,
            None,
        ))
        .unwrap();

    assert_eq!(db.get_all_available_agents().unwrap().len(), 1);

    db.set_agent_as_running(agt.id(), t.id(), t.id_workflow()).unwrap();

    assert_eq!(db.get_all_available_agents().unwrap().len(), 0);

    teardown(&db_name);
}

