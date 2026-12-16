use crate::definition::*;
use eframe::egui;
use std::collections::VecDeque;
use crate::components::workflows::{WorkflowResponse, WorkflowExecutionResponse};
use tp3::Persisted;
use tp3::models::agent::Agent;
use tp3::models::definitions::AgentState;
use crate::client;

pub enum DashboardAction {
    GoToWorkflows,
    CreateNewWorkflow,
    ViewAllWorkflows,
    ClearLogs,
    None,
}

fn agent_state_color(state: &AgentState) -> egui::Color32{
    match state{
        AgentState::Idle => egui::Color32::LIGHT_GRAY,
        AgentState::RunningATask => RUNNING_COLOR,
        AgentState::ErrorRunningTask => egui::Color32::RED,
        AgentState::Unresponsive => egui::Color32::DARK_GRAY,
        AgentState::FinishedSuccessfully => egui::Color32::GREEN,
    }
}
fn agent_state_label(state: &AgentState) -> &'static str{
    match state{
        AgentState::Idle => "Idle",
        AgentState::RunningATask => "Running",
        AgentState::ErrorRunningTask => "Error",
        AgentState::Unresponsive => "Unresponsive",
        AgentState::FinishedSuccessfully => "Finished",
    }
}
fn draw_agent_state_cell(ui: &mut egui::Ui, state:&AgentState, text_color: egui::Color32){
    let color = agent_state_color(state);
    let current_state = agent_state_label(state);
    ui.horizontal(|ui|{
        let (rect, _) = ui.allocate_exact_size(egui::vec2(12.0,12.0),egui::Sense::hover());
        ui.painter().circle_filled(rect.center(), 5.0, color);
        ui.label(egui::RichText::new(current_state).color(text_color));
    });
}
fn highlight_row(ui:&egui::Ui, rect:egui::Rect, row_left:f32,row_right:f32){
    let full_row_rect = egui::Rect::from_min_max(
        egui::pos2(row_left, rect.top() - 2.0),
        egui::pos2(row_right, rect.bottom() + 2.0),
    );
    let painter = ui.ctx().layer_painter(egui::LayerId::background());
    painter.rect_filled(
        full_row_rect,
        2.0,
        egui::Color32::from_rgba_unmultiplied(100, 170, 210, 60),
    );
}
pub struct Dashboard {
    logs_visibles: VecDeque<String>,
    agents:Vec<Agent<Persisted>>,
    selected_agent_id:Option<i64>,
    agent_status_msg:Option<String>,
 }
fn is_completed_today(time_start:i64) -> bool{
    chrono::DateTime::from_timestamp(time_start,0)
        .map(|dt| dt.with_timezone(&chrono::Local).date_naive() == chrono::Local::now().date_naive())
        .unwrap_or(false)
}
fn compute_metrics(workflows: &[WorkflowResponse], executions: &[WorkflowExecutionResponse]) -> (usize,usize,usize, Option<i64>){
    let size_workflows = workflows.len();
    let ran_ever = workflows.iter().filter(|w| executions.iter().any(|e| e.id_workflow == w.state.id))
    .count();
    let completed_today = executions
        .iter()
        .filter(|e| e.state == 2 || e.state == 3)
        .filter(|e| is_completed_today(e.time_start))
        .count();
    let repeats_vals: Vec<i64> = workflows.iter().filter_map(|w| w.repeats_every).collect();
    let avg_repeats = if repeats_vals.is_empty() {
        None
    } else {
        let sum: i64 = repeats_vals.iter().sum();
        Some(sum / (repeats_vals.len() as i64))
    };
    (size_workflows,ran_ever,completed_today,avg_repeats)
}
fn metric_card(ui: &mut egui::Ui, value: &str, label: &str) {
    egui::Frame::group(ui.style())
        .inner_margin(METRIC_CARD_MARGIN)
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.heading(egui::RichText::new(value).size(METRIC_VALUE_SIZE).strong());
                ui.label(label);
            });
        });
}
fn show_metrics(ui: &mut egui::Ui,total:&usize,ran_ever:&usize,completed_today:&usize,avg_repeats:&Option<i64>){
    ui.columns(DASHBOARD_GRID_COLS, |cols| {
        metric_card(&mut cols[0], &format!("{}", total), METRIC_TOTAL_WFS);
        metric_card(&mut cols[1], &format!("{}", ran_ever), METRIC_TOTAL_RUNS);
        metric_card(&mut cols[2], &format!("{}", completed_today), METRIC_COMPLETED_TODAY);
        let avg_label = match avg_repeats {
            Some(s) => {
                if s >= &SECONDS_IN_MINUTE {
                    format!("{}m", s / SECONDS_IN_MINUTE)
                } else {
                    format!("{}s", s)
                }
            }
            None => TXT_FALLBACK_DASH.to_string(),
        };
        metric_card(&mut cols[3], &avg_label, METRIC_AVG_REPEAT);
    });
}

fn show_agent_row(ui: &mut egui::Ui, agent: &Agent<Persisted>,is_selected:bool, row_left:f32, row_right:f32) -> Option<i64> {
    let mut clicked_agent_id = None;
    let  text_color = if is_selected {
        egui::Color32::WHITE
    } else {
        ui.visuals().text_color()
    };
    let mut row_rect: Option<egui::Rect> = None;
    let  accumulate = |r: egui::Rect, row_rect: &mut Option<egui::Rect>| {
        *row_rect = Some(row_rect.map_or(r, |cur| cur.union(r)));
    };
    let name_resp = ui.add(
        egui::Label::new(
            egui::RichText::new(agent.name().unwrap_or(TXT_NO_TASK)).color(text_color),
        )
            .sense(egui::Sense::click()),
    );
    if name_resp.clicked() {
        clicked_agent_id = Some(agent.id());
    }
    accumulate(name_resp.rect, &mut row_rect);
    let state_resp = ui.horizontal(|ui| {
        draw_agent_state_cell(ui, &agent.agent_state(), text_color)
    });
    accumulate(state_resp.response.rect, &mut row_rect);

    let task_label = agent
        .current_task_id()
        .map(|id| format!("Task #{}", id))
        .unwrap_or_else(|| TXT_NO_TASK.to_string());
    let task_resp = ui.label(egui::RichText::new(task_label).color(text_color));
    accumulate(task_resp.rect, &mut row_rect);

    let ip_port = match (agent.ip(), agent.port()) {
        (Some(ip), Some(port)) => format!("{}:{}", ip, port),
        _ => TXT_NO_TASK.to_string(),
    };
    let ip_resp = ui.label(egui::RichText::new(ip_port).color(text_color));
    accumulate(ip_resp.rect, &mut row_rect);

    if is_selected {
        if let Some(rect) = row_rect {
            highlight_row(ui,rect,row_left,row_right);
        }
    }
    ui.end_row();
    clicked_agent_id
}
impl Dashboard {
    pub fn new() -> Self {

        Self {
            logs_visibles: VecDeque::new(),
            agents: Vec::new(),
            selected_agent_id: None,
            agent_status_msg:None,
        }
    }
    pub fn sync_agents(&mut self, agents: &[Agent<Persisted>]) {
        self.agents = agents.to_vec();
    }
    pub fn get_logs(&self) -> &VecDeque<String> {
        &self.logs_visibles
    }

    pub fn update_logs(&mut self, logs: Vec<String>) {
        self.logs_visibles = VecDeque::from(logs);
    }



    fn add_quick_action(&self, ui: &mut egui::Ui) -> DashboardAction {
        let mut action = DashboardAction::None;
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.strong(LBL_QUICK_ACTIONS);
            ui.add_space(SPACE_REGULAR);
            if ui
                .add_sized(
                    [ui.available_width(), QUICK_ACTION_BTN_HEIGHT],
                    egui::Button::new(BTN_CREATE_NEW_WF),
                )
                .clicked()
            {
                action = DashboardAction::CreateNewWorkflow;
            }
            ui.add_space(SPACE_SMALL);
            ui.add_space(SPACE_SMALL);
            if ui
                .add_sized(
                    [ui.available_width(), QUICK_ACTION_BTN_HEIGHT],
                    egui::Button::new(VIEW_ALL_WORKFLOWS),
                )
                .clicked()
            {
                action = DashboardAction::ViewAllWorkflows;
            }
        });
        action
    }

    fn add_title_botton_manager(&self, ui: &mut egui::Ui) -> DashboardAction {
        let mut action = DashboardAction::None;
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading(
                    egui::RichText::new(LBL_DASHBOARD_HEADER)
                        .strong()
                        .size(DASHBOARD_TITLE_SIZE),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let botton_size = egui::vec2(MGR_BTN_WIDTH, MGR_BTN_HEIGHT);
                    if ui
                        .add_sized(botton_size, egui::Button::new(BTN_MGR_WORKFLOWS))
                        .clicked()
                    {
                        action = DashboardAction::GoToWorkflows;
                    }
                });
            });
        });
        ui.add_space(SPACE_LARGE);
        action
    }
    fn create_cotroller_buton(&mut self,msg_state:&str, ui: &mut egui::Ui,icon:&str, enabled:bool, action_client: fn(i64) -> Result<String,String> ) {
        let btn_size = egui::vec2(CONTROL_BTN_WIDTH, CONTROL_BTN_HEIGHT);
        ui.add_enabled_ui(enabled, |ui| {
            if ui.add_sized(btn_size, egui::Button::new(icon)).clicked() {
                if let Some(id) = self.selected_agent_id {
                    match action_client(id) {
                        Ok(_) => {
                            self.agent_status_msg = Some(msg_state.to_string());
                        }
                        Err(err) => {
                            self.agent_status_msg = Some(format!("Error: {}", err));
                        }
                    }
                }
            }
        });

    }
    fn show_controls(&mut self, ui: &mut egui::Ui){
        if self.agents.is_empty(){
            return;
        }
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label("Agent:");
                let agent_name = self
                    .selected_agent_id
                    .and_then(|id| self.agents.iter().find(|a| a.id() == id))
                    .and_then(|w| w.name())
                    .unwrap_or("None");
                ui.strong(agent_name);
            });
            ui.add_space(SPACE_SMALL);
            let selected_state = self.selected_agent_id.and_then(|id| self.agents.iter().find(|a| a.id() == id))
                .map(|a| a.agent_state());
            let can_play = matches!(
                selected_state,
                Some(AgentState::Idle)
            );
            let can_pause = matches!(selected_state, Some(AgentState::RunningATask));
            let can_stop = matches!(selected_state, Some(AgentState::RunningATask));
            ui.horizontal(|ui| {
                self.create_cotroller_buton("Agent started", ui, BTN_PLAY,can_play,client::start_agent);
                self.create_cotroller_buton("Agent paused", ui, BTN_PAUSE, can_pause, client::pause_agent);
                self.create_cotroller_buton("Agent stoped", ui, BTN_STOP, can_stop, client::stop_agent);
            });
        });
    }
    fn resolve_action(action: DashboardAction, quick_action: DashboardAction, log_action:DashboardAction) ->DashboardAction{
        match action{
            DashboardAction:: None => match quick_action{
                DashboardAction::None => log_action,
                other => other,
            },
            other => other,
        }

    }
    fn show_agents_table(&self,ui:&mut egui::Ui, left_width:f32) -> Option<i64>{
        let mut clicked_agent_id: Option<i64> = None;
        let content_rect = ui.available_rect_before_wrap();
        let row_left = content_rect.left();
        let row_right = content_rect.right();
        egui::Grid::new(GRID_ID_RESUMEN)
            .num_columns(4)
            .striped(true)
            .min_col_width(
                left_width / (DASHBOARD_GRID_COLS as f32) - DASHBOARD_GRID_COL_SUB,
            )
            .show(ui, |ui| {
                ui.strong(HDR_NAME);
                ui.strong(HDR_STATUS);
                ui.strong(HDR_CURRENT_TASK);
                ui.strong(HDR_IP_PORT);
                ui.end_row();
                if self.agents.is_empty() {
                    ui.label(TXT_NO_AGENTS);
                    ui.end_row();
                }
                for agent in &self.agents {
                    let is_selected = self.selected_agent_id == Some(agent.id());
                    clicked_agent_id = show_agent_row(ui, agent, is_selected, row_left, row_right);

                }
            });
        clicked_agent_id
    }
    fn show_agents_and_actions(&mut self,ui: &mut egui::Ui) -> (Option<i64>, DashboardAction){
        let mut clicked_agent_id : Option<i64> = None;
        let mut quick_action = DashboardAction::None;
        ui.horizontal_top(|ui| {
            let available = ui.available_width();
            let right_width = DASHBOARD_RIGHT_WIDTH;
            let left_width = available - right_width - DASHBOARD_LAYOUT_GAP;
            ui.vertical(|ui| {
                ui.set_width(left_width);
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    clicked_agent_id = self.show_agents_table(ui,left_width);

                });
            });
            ui.vertical(|ui| {
                ui.set_width(right_width);
                quick_action = self.add_quick_action(ui);
            });
        });
        (clicked_agent_id, quick_action)

    }
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        workflows: &[WorkflowResponse],
        executions: &[WorkflowExecutionResponse],
    ) -> DashboardAction {
        let mut quick_action = DashboardAction::None;
        let mut action = DashboardAction::None;
        let mut clicked_agent_id : Option<i64> = None;
        let console_reserved_height = CONSOLE_MIN_HEIGHT.max(160.0);
        let top_max_height = (ui.available_height() - console_reserved_height).max(0.0);
        egui::ScrollArea::vertical()
            .id_salt("dashboard_top_scroll")
            .max_height(top_max_height)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.heading(LBL_DASHBOARD_TITLE);
                ui.add_space(SPACE_REGULAR);
                action = self.add_title_botton_manager(ui);
                let (total,ran_ever,completed_today,avg_repeats) = compute_metrics(workflows,executions);
                show_metrics(ui,&total,&ran_ever,&completed_today,&avg_repeats);
                ui.add_space(SPACE_XXLARGE);
                ui.separator();
                ui.heading(LBL_AGENTS_STATUS);
                ui.add_space(SPACE_LARGE);
                 (clicked_agent_id, quick_action) = self.show_agents_and_actions(ui);
                ui.add_space(SPACE_XLARGE);
                self.show_controls(ui);
            });
        if let Some(id) = clicked_agent_id{
            self.selected_agent_id = Some(id);
        }
        let log_action = self.show_console_log(ui);
        Self::resolve_action(action, quick_action, log_action)
    }

    pub fn show_console_log(&mut self, ui: &mut egui::Ui) -> DashboardAction {
        let mut result = DashboardAction::None;

        ui.add_space(SPACE_XLARGE);
        ui.horizontal(|ui| {
            ui.heading(
                egui::RichText::new(LBL_CONSOLE_LOG)
                    .strong()
                    .size(CONSOLE_TITLE_SIZE),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("🗑  Clear").clicked() {
                    self.logs_visibles.clear();
                    result = DashboardAction::ClearLogs;
                }
            });
        });
        ui.add_space(SPACE_SMALL);
        let console_height = ui.available_height().max(CONSOLE_MIN_HEIGHT);
        let area = egui::ScrollArea::vertical()
            .id_salt(SALT_CONSOLE_LOG)
            .max_height(console_height)
            .auto_shrink([false, false])
            .stick_to_bottom(true);

        area.show(ui, |ui| {
            egui::Frame::NONE
                .fill(egui::Color32::BLACK)
                .inner_margin(egui::Margin::same(CONSOLE_MARGIN))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    if self.logs_visibles.is_empty() {
                        ui.label(
                            egui::RichText::new(TXT_NO_LOGS)
                                .color(egui::Color32::DARK_GRAY)
                                .monospace()
                                .size(CONSOLE_TEXT_SIZE),
                        );
                    }
                    for log in &self.logs_visibles {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(log)
                                    .color(egui::Color32::from_rgb(0, 255, 0))
                                    .monospace()
                                    .size(CONSOLE_TEXT_SIZE),
                            )
                            .wrap(),
                        );
                    }
                })
        });
        result
    }
}