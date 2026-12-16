use crate::definition::*;
use eframe::egui;

pub struct SettingsPanel {
    round_robin_time: String,
    database_name: String,
    ip_address: String,
    port_frontend: String,
    port_agents: String,
    port_agent: String,
    workflow_execution_tolerance_secs: String,
    request_timeout: String,
    loaded: bool,
    status: Option<(String, bool)>,
}

impl SettingsPanel {
    pub fn new() -> Self {
        Self {
            round_robin_time: String::new(),
            database_name: String::new(),
            ip_address: String::new(),
            port_frontend: String::new(),
            port_agents: String::new(),
            port_agent: String::new(),
            workflow_execution_tolerance_secs: String::new(),
            request_timeout: String::new(),
            loaded: false,
            status: None,
        }
    }

    fn extract_value_as_string(v: &serde_json::Value) -> String {
        match v {
            serde_json::Value::String(s) => s.clone(),
            serde_json::Value::Number(n) => n.to_string(),
            _ => String::new(),
        }
    }

    pub fn fetch_config(&mut self) {
        match std::fs::read_to_string(PATH_CONFIG) {
            Ok(json) => {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(&json) {
                    self.round_robin_time = Self::extract_value_as_string(&v["round_robin_time"]);
                    self.database_name = v["database_name"].as_str().unwrap_or("").to_string();
                    self.ip_address = v["ip_address"].as_str().unwrap_or("").to_string();
                    self.port_frontend = Self::extract_value_as_string(&v["port_frontend"]);
                    self.port_agents = Self::extract_value_as_string(&v["port_agents"]);
                    self.port_agent = Self::extract_value_as_string(&v["port_agent"]);
                    self.workflow_execution_tolerance_secs =
                        Self::extract_value_as_string(&v["workflow_execution_tolerance_secs"]);
                    self.request_timeout = Self::extract_value_as_string(&v["request_timeout"]);
                    self.loaded = true;
                    self.status = None;
                }
            }
            Err(e) => {
                self.status = Some((format!("{}{}", MSG_SETTINGS_LOAD_ERROR, e), true));
            }
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        ui.heading(LBL_SETTINGS_TITLE);
        ui.add_space(SETTINGS_SPACE_AFTER_HEADING);

        if !self.loaded {
            ui.label(LBL_SETTINGS_LOADING);
            return;
        }

        egui::Grid::new(SETTINGS_GRID_ID)
            .num_columns(SETTINGS_GRID_COLS)
            .spacing(SETTINGS_GRID_SPACING)
            .striped(true)
            .show(ui, |ui| {
                Self::row(ui, LBL_SETTINGS_ROUND_ROBIN, &mut self.round_robin_time);
                Self::row(ui, LBL_SETTINGS_DB_NAME, &mut self.database_name);
                Self::row(ui, LBL_SETTINGS_IP, &mut self.ip_address);
                Self::row(ui, LBL_SETTINGS_PORT_FRONTEND, &mut self.port_frontend);
                Self::row(ui, LBL_SETTINGS_PORT_AGENTS, &mut self.port_agents);
                Self::row(ui, LBL_SETTINGS_PORT_AGENT, &mut self.port_agent);
                Self::row(ui, LBL_SETTINGS_TOLERANCE, &mut self.workflow_execution_tolerance_secs);
                Self::row(ui, LBL_SETTINGS_TIMEOUT, &mut self.request_timeout);
            });

        ui.add_space(SETTINGS_SPACE_AFTER_GRID);

        ui.horizontal(|ui| {
            if ui.button(BTN_SETTINGS_SAVE).clicked() {
                self.save();
            }
            if ui.button(BTN_SETTINGS_RESET).clicked() {
                self.fetch_config();
            }
        });

        ui.add_space(SETTINGS_SPACE_AFTER_BUTTONS);

        if let Some((msg, is_error)) = &self.status {
            let color = if *is_error {
                egui::Color32::RED
            } else {
                egui::Color32::GREEN
            };
            ui.colored_label(color, msg);
        }
    }

    fn row(ui: &mut egui::Ui, label: &str, value: &mut String) {
        ui.label(label);
        ui.add(egui::TextEdit::singleline(value).desired_width(SETTINGS_INPUT_WIDTH));
        ui.end_row();
    }

    fn save(&mut self) {
        let rrt = self.round_robin_time.trim().parse::<u64>();
        let pf_valid = self.port_frontend.trim().parse::<u16>();
        let pa_valid = self.port_agents.trim().parse::<u16>();
        let pag_valid = self.port_agent.trim().parse::<u16>();
        let tol = self.workflow_execution_tolerance_secs.trim().parse::<i64>();
        let rt = self.request_timeout.trim().parse::<u64>();

        match (rrt, pf_valid, pa_valid, pag_valid, tol, rt) {
            (Ok(rrt), Ok(_), Ok(_), Ok(_), Ok(tol), Ok(rt)) => {
                // Los puertos se guardan como String (entre comillas), matching el formato actual del back.
                let config = serde_json::json!({
                    "round_robin_time": rrt,
                    "database_name": self.database_name.trim(),
                    "ip_address": self.ip_address.trim(),
                    "port_frontend": self.port_frontend.trim(),
                    "port_agents": self.port_agents.trim(),
                    "port_agent": self.port_agent.trim(),
                    "workflow_execution_tolerance_secs": tol,
                    "request_timeout": rt,
                });
                match serde_json::to_string_pretty(&config) {
                    Ok(content) => match std::fs::write(PATH_CONFIG, content) {
                        Ok(_) => {
                            self.status = Some((MSG_SETTINGS_SAVE_OK.to_string(), false));
                        }
                        Err(e) => {
                            self.status =
                                Some((format!("{}{}", MSG_SETTINGS_SAVE_ERROR, e), true));
                        }
                    },
                    Err(e) => {
                        self.status = Some((format!("{}{}", MSG_SETTINGS_SAVE_ERROR, e), true));
                    }
                }
            }
            _ => {
                self.status = Some((MSG_SETTINGS_INVALID_FIELDS.to_string(), true));
            }
        }
    }
}