use std::collections::HashMap;

use crate::client;
use crate::components::dashboard::DashboardAction;
use crate::components::{clock, dashboard, settings, tasks, workflows, users};
use crate::data_handler::DataHandler;
use crate::definition::*;
use eframe::{Frame, egui};
use tp3::Persisted;
use tp3::models::agent::Agent;
use crate::login::LoginPanel;

#[derive(PartialEq, Clone, Copy)]
pub enum Panel {
    Dashboard,
    Tasks,
    Workflows,
    Settings,
    Users,
}

pub struct Application {
    tabs_activated: Panel,
    prev_tab: Panel,
    dashboard: dashboard::Dashboard,
    workflows: workflows::WorkflowsPanel,
    tasks: tasks::TasksPanel,
    settings: settings::SettingsPanel,
    last_log_fetch: std::time::Instant,
    agents: Vec<Agent<Persisted>>,
    last_agent_fetch: std::time::Instant,
    last_task_fetch: std::time::Instant,
    last_global_fetch: std::time::Instant,
    workflow_execution_cache: HashMap<i64, workflows::WorkflowExecutionResponse>, 
    users_panel: users::UsersPanel,
    login:LoginPanel,
    login_resized:bool,
    main_resized:bool,
}

impl eframe::App for Application {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut Frame) {
        let ctx = ui.ctx().clone();
        if !self.login.authenticated{
            if !self.login_resized{
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(400.0, 300.0)));
                self.login_resized = true;
            }
            let closed = self.login.show_login(ui);
            if closed{
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            return;
        }
        if !self.main_resized {
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(1200.0, 600.0)));
            self.main_resized = true;
        }
        self.login_resized = false;
        self.interface(ui, frame);
    }
}

fn load_startup_config() -> (String, u16, u64) {
    let fallback = (IP_ADDRESS.to_string(), PORT_FRONTEND, ROUND_ROBIN_TIME);

    let content = match std::fs::read_to_string(PATH_CONFIG) {
        Ok(c) => c,
        Err(_) => return fallback,
    };

    let v: serde_json::Value = match serde_json::from_str(&content) {
        Ok(v) => v,
        Err(_) => return fallback,
    };

    let ip = v["ip_address"].as_str().unwrap_or(IP_ADDRESS).to_string();

    let port = v["port_frontend"]
        .as_str()
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(PORT_FRONTEND);

    let round_robin_time = v["round_robin_time"].as_u64().unwrap_or(ROUND_ROBIN_TIME);

    (ip, port, round_robin_time)
}

fn read_last_log_lines(path: &str, n: usize) -> Vec<String> {
    match std::fs::read_to_string(path) {
        Ok(content) => content
            .lines()
            .rev()
            .take(n)
            .map(String::from)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect(),
        Err(_) => Vec::new(),
    }
}

impl Application {
    pub fn new() -> Self {
        let (ip, port, round_robin_time) = load_startup_config();
        let data_handler = DataHandler::new(&ip, port, round_robin_time);
        data_handler.start();
        Self {
            tabs_activated: Panel::Workflows,
            prev_tab: Panel::Workflows,
            workflows: workflows::WorkflowsPanel::new(),
            tasks: tasks::TasksPanel::new(),
            dashboard: dashboard::Dashboard::new(),
            settings: settings::SettingsPanel::new(),
            last_log_fetch: std::time::Instant::now(),
            agents: Vec::new(),
            last_agent_fetch: std::time::Instant::now(),
            last_task_fetch: std::time::Instant::now(),
            last_global_fetch: std::time::Instant::now() - std::time::Duration::from_secs(5),
            workflow_execution_cache: HashMap::new(),
            users_panel: users::UsersPanel::new(),
            login:LoginPanel::new(),
            login_resized:false,
            main_resized:false,
        }
    }

    fn interface(&mut self, ui: &mut egui::Ui, _frame: &mut Frame) {
        let context = ui.ctx().clone();
        context.request_repaint_after(std::time::Duration::from_secs(1));
        if self.last_global_fetch.elapsed() >= std::time::Duration::from_secs(2) {
            self.workflows.fetch_workflows();
            self.update_global_states();
            self.last_global_fetch = std::time::Instant::now();
        }

        self.workflows.sync_memory(&self.workflow_execution_cache);
        if self.tabs_activated == Panel::Tasks {
            self.tasks.sync_memory();
        }
        egui::Panel::top("header")
            .frame(
                egui::Frame::default()
                    .fill(context.global_style().visuals.panel_fill)
                    .inner_margin(egui::Margin::symmetric(20, 8)),
            )
            .show_inside(ui, |ui| {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                egui::Frame::group(ui.style())
                    .inner_margin(6.0)
                    .show(ui, |ui| {
                        ui.add(
                            egui::Image::new(egui::include_image!("../assets/workester_morph.gif"))
                                .fit_to_exact_size(egui::vec2(28.0, 28.0)),
                        );
                    });
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Workester").strong().size(20.0));
                    ui.label(
                        egui::RichText::new("Workflow Manager v1.0.0")
                            .size(10.0)
                            .weak(),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    self.draw_clock(ui);
                });
            });
            ui.add_space(8.0);
        });

        egui::Panel::top("tabs")
            .frame(
                egui::Frame::default()
                    .fill(context.global_style().visuals.panel_fill)
                    .inner_margin(egui::Margin::symmetric(20, 8)),
            )
            .   show_inside(ui, |ui| {
            ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let tabs = [
                        (Panel::Dashboard, "Dashboard"),
                        (Panel::Workflows, "Workflows"),
                        (Panel::Tasks, "Tasks"),
                        (Panel::Settings, "Settings"),
                        if self.login.is_admin {
                            (Panel::Users, "Users")
                        } else {
                            (Panel::Settings, "")
                        },
                    ];

                    for (panel, label) in tabs {
                        let selected = self.tabs_activated == panel;
                        let text = if selected {
                            egui::RichText::new(label).size(14.0).strong()
                        } else {
                            egui::RichText::new(label).size(14.0)
                        };
                        if ui.selectable_label(selected, text).clicked() {
                            self.tabs_activated = panel;
                        }
                    }
                });

            ui.add_space(4.0);
        });

        if self.tabs_activated != self.prev_tab {
            if let Panel::Tasks = self.tabs_activated {
                self.tasks.sync_workflows(self.workflows.get_workflows());
                self.tasks.fetch_tasks_for_selected();
            }
            if let Panel::Settings = self.tabs_activated {
                self.settings.fetch_config();
            }
            if let Panel::Users = self.tabs_activated {
                self.users_panel.fetch_users();
            }
            if let Panel::Workflows = self.tabs_activated {
                self.workflows.fetch_workflows();
            }
            self.prev_tab = self.tabs_activated;
        }
        if self.last_agent_fetch.elapsed() >= std::time::Duration::from_secs(REFRESH_TIME) {

            if let Ok(json) = client::get_all_agents() {
                if let Ok(agents) = serde_json::from_str::<Vec<Agent<Persisted>>>(&json) {
                    self.agents = agents;
                }
            }
            self.last_agent_fetch = std::time::Instant::now();
        }

        egui::CentralPanel::default()
            .frame(
                egui::Frame::default()
                    .fill(context.global_style().visuals.panel_fill)
                    .inner_margin(egui::Margin::symmetric(25,20)),

            )
            .show_inside(ui, |ui| match self.tabs_activated{
                Panel::Workflows => self.show_workflows(ui),
                Panel::Dashboard => {
                    if self.last_log_fetch.elapsed() >= std::time::Duration::from_secs(1) {
                    self.dashboard.update_logs(read_last_log_lines(PATH_LOGS, LOGS_MAX_LINES));
                    self.last_log_fetch = std::time::Instant::now();
                    }
                    self.dashboard.sync_agents(&self.agents);

                    let workflows = self.workflows.get_workflows();
                    let executions = self.workflows.get_executions();
                    match self.dashboard.show(ui, &workflows, &executions) {
                        DashboardAction::GoToWorkflows => self.tabs_activated = Panel::Workflows,
                        DashboardAction::ClearLogs => {}
                        DashboardAction::ViewAllWorkflows => self.tabs_activated = Panel::Workflows,
                        DashboardAction::CreateNewWorkflow => {
                            self.tabs_activated = Panel::Workflows;
                            self.workflows.open_create_form();
                        }
                        _ => {}
                    }

                }
                Panel::Tasks => self.show_tasks(ui),
                Panel::Settings => self.show_settings(ui),
                Panel::Users => self.users_panel.show(ui),
            });


    }

    fn show_workflows(&mut self, ui: &mut egui::Ui) {
        self.workflows.sync_agents(&self.agents);  

        if let Some(action) = self.workflows.show(ui) {
            match action {
                workflows::WorkflowAction::OpenTasks(workflow_id) => {
                    self.tasks.sync_workflows(self.workflows.get_workflows());
                    self.tasks.select_workflow_by_id(workflow_id);
                    self.tabs_activated = Panel::Tasks;
                    self.prev_tab = Panel::Tasks;
                }
            }
        }
    }

    fn show_tasks(&mut self, ui: &mut egui::Ui) {
        self.tasks.sync_workflows(self.workflows.get_workflows());
        self.tasks.sync_agents(&self.agents);
        if self.last_task_fetch.elapsed() >= std::time::Duration::from_secs(TASKS_POLLING_INTERVAL) {
            self.tasks.fetch_tasks_for_selected();
            self.last_task_fetch = std::time::Instant::now();
        }
        self.tasks.show(ui);
    }

    fn show_settings(&mut self, ui: &mut egui::Ui) {
        self.settings.show(ui);
    }

    fn draw_clock(&self, ui: &mut egui::Ui) {
        clock::Clock::draw(ui);
    }

    fn update_global_states(&mut self) {
        if let Ok(resp) = client::get_all_workflow_executions() {
            match serde_json::from_str::<Vec<workflows::WorkflowExecutionResponse>>(&resp) {
                Ok(active_execs) => {
                    for exec in &active_execs {
                        let current = self.workflow_execution_cache.get(&exec.id_workflow);
                        if current.is_none() || current.unwrap().id < exec.id {
                            self.workflow_execution_cache.insert(exec.id_workflow, exec.clone());
                        }
                    }

                    for (wf_id, exec) in self.workflow_execution_cache.iter_mut() {
                        if exec.state == 1 {
                            let still_active = active_execs.iter().any(|e| e.id_workflow == *wf_id);
                            
                            if !still_active {
                                exec.state = 2;
                                exec.time_stop = Some(chrono::Utc::now().timestamp());
                            }
                        }
                    }
                }
                Err(e) => {
                    println!("[Frontend Error] Falló el parseo JSON de Workflows: {}", e);
                }
            }
        }
    }
}