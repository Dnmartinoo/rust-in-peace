use native_tls::Identity;
use std::sync::Arc;
use std::thread;
use tp3::handlers::handler::Handler;
use tp3::services::tcpservice::TcpService;
use tp3::components::scheduler::Scheduler;
use tp3::config::load_config;
use tp3::services::db_services::DBServices;
use tp3::services::log_services;
use tp3::services::repository::Repository;
fn main() {
    let config = load_config();
    let db = Arc::new(DBServices::new(Some(&config.database_name)));

    if !db.check_db_existence() {
        log_services::log("[Error] No DB found. Creating".to_string());
        db.init_db().expect("Database initialization failed; set BOOTSTRAP_ADMIN_PASSWORD");
    }

    match db.delete_all_agents() {
        Ok(_) => log_services::log("[OK] Cleared previous agents on startup".to_string()),
        Err(e) => log_services::log(format!("[ERROR] Could not clear previous agents: {}", e)),
    }
  
    // Agents

    println!("Backend running in: {:?}", std::env::current_dir());

    println!("Round Robin START!");
    let mut scheduler = Scheduler::new();

    let db_for_fe = Arc::clone(&db);
    let db_for_agents = Arc::clone(&db);

    let cert_bytes = std::fs::read("identity.p12").expect("identity.p12 no encontrado");
    let identity = Identity::from_pkcs12(&cert_bytes, &std::env::var("IDENTITY_PASSWORD").expect("Set IDENTITY_PASSWORD using your local .env")).expect("identity.p12 inválido");

    let ip = config.ip_address.clone();
    let port_frontend = config.port_frontend.clone();
    let port_agents = config.port_agents.clone();
    let round_robin_time = config.round_robin_time;

    let identity_fe = identity.clone();
    thread::spawn(move || {
        println!("[Red] Escuchando al Frontend en {}:{}", ip, port_frontend);
        let fe_service = TcpService::new(ip.clone(), port_frontend);
        fe_service.listen(Handler::new(db_for_fe), identity_fe);
    });

    thread::spawn(move || {
        println!("[Red] Escuchando a los Agentes en {}:{}", config.ip_address, port_agents);
        let agents_service = TcpService::new(config.ip_address.clone(), port_agents);
        agents_service.listen(Handler::new(db_for_agents), identity);
    });

    loop {
        scheduler.update();
        std::thread::sleep(std::time::Duration::from_secs(round_robin_time));
    }
}
