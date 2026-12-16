use std::collections::{HashMap};
use crate::{client, table_utils};
use crate::modal_buttons;
use crate::egui::Ui;
use eframe::egui;
use serde::{Deserialize, Deserializer};
use crate::definition::*;
use crate::states::{draw_status_dot, States};
use chrono::TimeZone;

#[derive(Deserialize, Clone)]
pub struct WorkflowState {
    pub id: i64,
}

#[derive(Deserialize, Clone)]
pub struct WorkflowResponse {
    pub state: WorkflowState,
    pub name: Option<String>,
    pub execution_time: Option<i64>,
    pub repeats_every: Option<i64>,
    pub creation_date: Option<i64>,
}

#[derive(Deserialize, Clone, Debug)] 
pub struct WorkflowExecutionResponse {
    pub id: i64,
    pub id_workflow: i64,
    pub state: i64,
    #[serde(deserialize_with = "parse_iso_to_i64")]
    pub time_start: i64,
    #[serde(default, deserialize_with = "parse_option_iso_to_i64")]
    pub time_stop: Option<i64>,
}
#[derive(Clone, Copy, PartialEq)]
pub enum FormMode {
    Create,
    Edit { workflow_id: i64 },
}

pub enum WorkflowAction {
    OpenTasks(i64),
}
fn parse_iso_to_i64<'de, D>(deserializer: D) -> Result<i64, D::Error>
where
    D: Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;
    chrono::DateTime::parse_from_rfc3339(&s)
        .map(|dt| dt.timestamp())
        .map_err(serde::de::Error::custom)
}

fn parse_option_iso_to_i64<'de, D>(deserializer: D) -> Result<Option<i64>, D::Error>
where
    D: Deserializer<'de>,
{
    let opt: Option<String> = Option::deserialize(deserializer)?;
    match opt {
        Some(s) => chrono::DateTime::parse_from_rfc3339(&s)
            .map(|dt| Some(dt.timestamp()))
            .map_err(serde::de::Error::custom),
        None => Ok(None),
    }
}
fn timestamp_to_time_string(ts: i64) -> String {
    chrono::Utc
        .timestamp_opt(ts, 0)
        .single()
        .map(|dt| dt.format("%H:%M").to_string())
        .unwrap_or_else(|| String::from(DEFAULT_EXEC_TIME))
}

fn parse_time_to_timestamp(input: &str) -> Option<i64> {
    let parts: Vec<&str> = input.trim().split(':').collect();
    if parts.len() != 2 {
        return None;
    }
    let hour: i64 = parts[0].trim().parse().ok()?;
    let minute: i64 = parts[1].trim().parse().ok()?;
    
    if hour > 23 || minute > 59 {
        return None;
    }
    Some((hour * 3600) + (minute * 60))
}

fn repeat_option_to_seconds(option: &str) -> Option<i64> {
    if option == REPEAT_HOURLY {
        Some(3600)
    } else if option == REPEAT_DAILY {
        Some(86400)
    } else if option == REPEAT_WEEKLY {
        Some(604800)
    } else {
        None
    }
}
fn seconds_to_repeat_option(secs: i64) -> String {
    if secs == 3600{
        REPEAT_HOURLY.to_string()
    }else if secs == 86400{
        REPEAT_DAILY.to_string()
    }else if secs == 604800 {
        REPEAT_WEEKLY.to_string()
    }else{
        REPEAT_DAILY.to_string()
    }

}
fn timestamp_to_full_time(ts: i64) -> String {
    chrono::DateTime::from_timestamp(ts, 0)
        .map(|dt| dt.format("%H:%M:%S").to_string())
        .unwrap_or_else(|| "-".to_string())
}
fn elapsed_time_format(total_sec: i64) -> String{
    let sec = total_sec.max(0);
    let h = sec/3600;
    let m = (sec % 3600) /60;
    let s = sec % 60;

    format!("{:02}:{:02}:{:02}",h,m,s)

}
fn completed_state_from_exec(latest_exec:Option<&WorkflowExecutionResponse>) -> States{
    let (start_str, elapsed_str) = exec_start_and_elapsed(latest_exec);
    States::Completed { start: start_str, elapsed: elapsed_str }

}
fn running_state_from_exec(latest_exec: Option<&WorkflowExecutionResponse>) -> States {
    let (start_str, elapsed_str) = exec_start_and_elapsed(latest_exec);
    States::Running { start: start_str, elapsed: elapsed_str }
}

fn waiting_state_from_exec(wf: &WorkflowResponse)->States{
    let start = timestamp_to_time_string(wf.execution_time.unwrap_or(0));
     States::Waiting {
         start
    }

}


fn draw_rows(row: &mut egui_extras::TableRow<'_, '_>, name: &str, wf_state: &States, wf_id: i64) -> ( Option<i64>, Option<i64>,Option<(i64,String)>) {
    let mut edit_clicked: Option<i64> = None;
    let mut tasks_clicked: Option<i64> = None;
    let mut delete_clicked: Option<(i64,String)> = None;
    row.col(|ui| {
        ui.label(name);
    });
    row.col(|ui| {
         draw_status_dot(ui, wf_state.assign_color(), wf_state.assign_labels());
    });
    row.col(|ui| {
        ui.label(wf_state.start_time()); });
    row.col(|ui| {
        ui.label(wf_state.elapsed_time()); });
    row.col(|ui| {
        ui.horizontal(|ui| {
            if ui.button("Edit").clicked() {
                edit_clicked = Some(wf_id);
            }
            if ui.button("Tasks").clicked() {
                tasks_clicked = Some(wf_id);
            }
            if ui.button("Delete").clicked() {
                delete_clicked = Some((wf_id, name.to_string()));
            }
        });
    });
    (edit_clicked, tasks_clicked, delete_clicked)
}

fn exec_start_and_elapsed(latest_exec: Option<&WorkflowExecutionResponse>) -> (String, String) {
    let start_str = latest_exec
        .map(|e| timestamp_to_full_time(e.time_start))
        .unwrap_or_else(|| "-".to_string());

    let elapsed_str = latest_exec
        .map(|e| {
            let secs = if let Some(stop) = e.time_stop {
                stop - e.time_start
            } else {
                chrono::Utc::now().timestamp() - e.time_start
            };
            elapsed_time_format(secs)
        })
        .unwrap_or_else(|| "-".to_string());

    (start_str, elapsed_str)
}


fn format_time_input(raw: &str) -> String {
    let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).take(4).collect();
    if digits.len() > 2 {
        format!("{}:{}", &digits[..2], &digits[2..])
    } else {
        digits
    }
}

pub struct WorkflowsPanel {
    workflows: Vec<WorkflowResponse>,
    executions: Vec<WorkflowExecutionResponse>,
    execution_cache: HashMap<i64, WorkflowExecutionResponse>,
    show_form_new: bool,
    name_form: String,
    execution_time_form: String,
    repeats_type_form: String,
    status_msg: Option<String>,
    pub enable_repeats: bool,
    form_mode: FormMode,
    agents: Vec<tp3::models::agent::Agent<tp3::Persisted>>,
    pending_delete: Option<(i64, String)>,

}

impl WorkflowsPanel {
    fn new_workflow_panel() -> Self {
        Self {
            workflows: Vec::new(),
            executions: Vec::new(),
            execution_cache: HashMap::new(),
            show_form_new: false,
            name_form: String::new(),
            execution_time_form: String::from(DEFAULT_EXEC_TIME),
            repeats_type_form: String::from(REPEAT_DAILY),
            status_msg: None,
            enable_repeats: false,
            form_mode: FormMode::Create,
            //selected_id: None,
            agents: Vec::new(),
            pending_delete: None,
        }
    }

    pub fn new() -> Self {
        let mut panel = Self::new_workflow_panel();
        panel.fetch_workflows();
        panel
    }
    pub fn sync_memory(&mut self, cache: &HashMap<i64, WorkflowExecutionResponse>) {
        self.execution_cache = cache.clone();
        self.executions = cache.values().cloned().collect();
    }

    pub fn fetch_workflows(&mut self) {
        if let Ok(resp) = client::get_all_workflows() {
            if let Ok(data) = serde_json::from_str::<Vec<WorkflowResponse>>(&resp) {
                self.workflows = data;
            }
        }

    }

    pub fn get_names_workflows(&self) -> Vec<Option<String>> {
        self.workflows
            .iter()
            .map(|wf| wf.name.clone().map(|s| s.to_string()))
            .collect()
    }
    pub fn get_workflows(&self) -> &Vec<WorkflowResponse> {
        &self.workflows
    }
    pub fn get_executions(&self) -> &Vec<WorkflowExecutionResponse> {
        &self.executions
    }
    pub fn get_len(&self) -> usize {
        self.workflows.len()
    }
    pub fn sync_agents(&mut self, agents: &[tp3::models::agent::Agent<tp3::Persisted>]) {
        self.agents = agents.to_vec();
    }
    fn estimate_state(&self, wf:& WorkflowResponse) -> States {
        let wf_id = wf.state.id;
        let latest_exec = self.execution_cache.get(&wf_id);
        let exec_state_code = latest_exec.map(|e| e.state).unwrap_or(0);
        let is_running = self.agents.iter().any(|a| {
            a.current_workflow_id() == Some(wf_id) && a.current_task_id().is_some()
        });
        let final_state_code = if is_running { 1 } else { exec_state_code };
        let wf_state = States::from_execution_state(final_state_code);
        if let States::Completed { .. } = wf_state {
            completed_state_from_exec(latest_exec)
        } else if let States::Waiting { .. } = wf_state {
            waiting_state_from_exec(wf)
        } else if let States::Running{..} = wf_state {
            running_state_from_exec(latest_exec)
        } else {
            wf_state
        }
    }

    pub fn show_workflows(&mut self, body: &mut egui_extras::TableBody) -> Option<WorkflowAction> {
        let mut open_edit_for: Option<i64> = None;
        let mut open_tasks_for: Option<i64> = None;
        let mut open_delete_for: Option<(i64, String)> = None;
        for  wf in self.workflows.iter() {
            let name = match &wf.name {
                Some(name) => name.to_string(),
                None => TXT_EMPTY_NAME.to_string(),
            };
            let wf_id = wf.state.id;
            let wf_state = self.estimate_state(wf);
            body.row(ROW_HEIGHT, |mut row| {
                let (edit_clicked,tasks_clicked, delete_clicked) = draw_rows(&mut row, &name, &wf_state,wf_id);
                if let Some(id) = edit_clicked {
                    open_edit_for = Some(id);
                }
                if let Some(id) = tasks_clicked {
                    open_tasks_for = Some(id);
                }
                if let Some(pair) = delete_clicked {
                    open_delete_for = Some(pair);
                }

            });
        }
        if let Some(id) = open_edit_for {
            self.open_edit_form(id);
        }

        if let Some(pair) = open_delete_for {
            self.pending_delete = Some(pair);
        }
        open_tasks_for.map(WorkflowAction::OpenTasks)
    }

    fn confirm_delete_workflow(&mut self, id: i64) {
        match client::delete_workflow(id) {
            Ok(()) => {
                self.status_msg = Some("Workflow eliminated.".to_string());
                self.fetch_workflows();
            }
            Err(e) => self.status_msg = Some(format!("Error: {}", e)),
        }
    }

    fn show_delete_confirm_modal(&mut self, ctx: &egui::Context) {
        let (id, name) = match &self.pending_delete {
            Some(v) => v.clone(),
            None => return,
        };
        let mut open = true;
        let mut confirmed = false;
        let mut cancelled = false;
        egui::Window::new("Confirmar eliminación")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label(format!("Delete Workflow? '{}'? This Action cannot be undone.", name));
                (confirmed, cancelled) = modal_buttons::show_cancel_and_acept_buttons(ui,"Eliminar",true)
                /*ui.add_space(SPACE_REGULAR);
                ui.columns(2, |cols| {
                    if cols[0]
                        .add_sized([cols[0].available_width(), MODAL_BTN_HEIGHT], egui::Button::new("Eliminar"))
                        .clicked()
                    {
                        confirmed = true;
                    }
                    if cols[1]
                        .add_sized([cols[1].available_width(), MODAL_BTN_HEIGHT], egui::Button::new(LBL_CANCEL))
                        .clicked()
                    {
                        cancelled = true;
                    }
                });*/
            });

        if confirmed {
            self.confirm_delete_workflow(id);
            self.pending_delete = None;
        } else if cancelled || !open {
            self.pending_delete = None;
        }
    }

    fn open_edit_form(&mut self, id: i64){
        if let Some(wf) = self.workflows.iter().find(|w| w.state.id == id){
            self.name_form = wf.name.clone().unwrap_or_default();
            self.execution_time_form = wf.execution_time
            .map(timestamp_to_time_string)
            .unwrap_or_else(|| String::from(DEFAULT_EXEC_TIME));
        self.enable_repeats = wf.repeats_every.is_some();
        self.repeats_type_form = wf.repeats_every.map(seconds_to_repeat_option).unwrap_or_else(|| String::from(REPEAT_DAILY));
        self.form_mode = FormMode::Edit{workflow_id:id};
            self.show_form_new = true;
        }
    }
    pub fn open_create_form(&mut self){
        self.form_mode = FormMode::Create;
        self.name_form.clear();
        self.execution_time_form = String::from(DEFAULT_EXEC_TIME);
        self.enable_repeats = false;
        self.repeats_type_form = String::from(REPEAT_DAILY);
        self.show_form_new = true;
    }

    fn resolve_execution_time(&mut self) -> Option<i64> {
        match parse_time_to_timestamp(&self.execution_time_form) {
            Some(ts) => Some(ts),
            None => {
                self.status_msg = Some("Horario inválido. Usá el formato HH:MM (ej: 14:30).".to_string());
                None
            }
        }
    }

    fn resolve_repeats(&mut self) -> Option<i64> {
        if !self.enable_repeats {
            return None;
        }
        repeat_option_to_seconds(&self.repeats_type_form)
    }

    fn edit_workflow(&mut self, id:i64){
        if self.name_form.is_empty(){
            self.status_msg = Some(STATUS_EMPTY_NAME_ERR.to_string());
            return;
        }
        let execution_time = match self.resolve_execution_time() {
            Some(ts) => ts,
            None => return,
        };
        let repeats = if self.enable_repeats {
            match self.resolve_repeats() {
                Some(secs) => Some(secs),
                None => return,
            }
        } else {
            None
        };
        match client::edit_workflow(id, &self.name_form, Some(execution_time), repeats) {
            Ok(_) => {
                self.status_msg = Some(STATUS_WF_EDITED.to_string());
                self.show_form_new = false;
                self.name_form.clear();
                self.execution_time_form = String::from(DEFAULT_EXEC_TIME);
                self.repeats_type_form = String::from(REPEAT_DAILY);
                self.enable_repeats = false;
                self.fetch_workflows();
            }
            Err(e) => self.status_msg = Some(format!("Error editing workflow: {}", e)),
        }
    }

    fn create_workflow(&mut self) {
        if self.name_form.is_empty() {
            self.status_msg = Some(STATUS_EMPTY_NAME_ERR.to_string());
            return;
        }
        let execution_time = match self.resolve_execution_time() {
            Some(ts) => ts,
            None => return,
        };
        let repeats = if self.enable_repeats {
            match self.resolve_repeats() {
                Some(secs) => Some(secs),
                None => return,
            }
        } else {
            None
        };
        match client::create_workflow(&self.name_form, Some(execution_time), repeats) {
            Ok(_) => {
                self.status_msg = Some(STATUS_WF_CREATED.to_string());
                self.show_form_new = false;
                self.name_form.clear();
                self.execution_time_form = String::from(DEFAULT_EXEC_TIME);
                self.repeats_type_form = String::from(REPEAT_DAILY);
                self.fetch_workflows();
            }
            Err(e) => self.status_msg = Some(format!("Error creating workflow: {}", e)),
        }
    }
    fn show_name_form(&mut self,ui:&mut Ui) {
        egui::Frame::group(ui.style())
            .fill(ui.visuals().faint_bg_color)
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.strong(LBL_NAME_PROMPT);
                    ui.add_space(SPACE_SMALL);
                    ui.add(
                        egui::TextEdit::singleline(&mut self.name_form)
                            .hint_text(HINT_NAME_WF)
                            .desired_width(ui.available_width()),
                    );
                });
            });
        ui.add_space(SPACE_LARGE);
    }
    fn show_repeat_options(&mut self,ui:&mut Ui){
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.enable_repeats, LBL_REPEATS_EVERY);
            ui.add_enabled_ui(self.enable_repeats, |ui| {
                egui::ComboBox::from_id_salt(DROPDOWN_ID)
                    .selected_text(&self.repeats_type_form)
                    .width(ui   .available_width())
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut self.repeats_type_form,
                            REPEAT_DAILY.to_string(),
                            REPEAT_DAILY,
                        );
                        ui.selectable_value(
                            &mut self.repeats_type_form,
                            REPEAT_HOURLY.to_string(),
                            REPEAT_HOURLY,
                        );
                        ui.selectable_value(
                            &mut self.repeats_type_form,
                            REPEAT_WEEKLY.to_string(),
                            REPEAT_WEEKLY,
                        );
                    });
            });
        });
    }
    fn show_execution_time_and_repetition(&mut self,ui:&mut Ui){
        egui::Frame::group(ui.style())
            .fill(ui.visuals().faint_bg_color)
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.strong(LBL_EXEC_TYPE);
                    ui.add_space(SPACE_MEDIUM);
                    ui.horizontal(|ui| {
                        ui.label(LBL_RUN_TIME);
                        ui.with_layout(
                            egui::Layout::right_to_left(egui::Align::Center),
                            |ui| {
                                let id = egui::Id::new("execution_time_input");
                                let response = ui.add(
                                    egui::TextEdit::singleline(
                                        &mut self.execution_time_form,
                                    )
                                        .id(id)
                                        .hint_text("HH:MM")
                                        .desired_width(TIME_INPUT_WIDTH),
                                );
                                if response.changed() {
                                    self.execution_time_form = format_time_input(&self.execution_time_form);

                                    let new_len = self.execution_time_form.chars().count();
                                    let mut state = egui::TextEdit::load_state(ui.ctx(), id)
                                        .unwrap_or_else(|| egui::text_edit::TextEditState::default());
                                    state.cursor.set_char_range(Some(egui::text::CCursorRange::one(
                                        egui::text::CCursor::new(new_len),
                                    )));
                                    egui::TextEdit::store_state(ui.ctx(), id, state);
                                }
                            },
                        );
                    });
                    ui.add_space(SPACE_REGULAR);
                    self.show_repeat_options(ui);
                });
            });
    }
    /*fn show_cancel_and_acept_buttons(ui:&mut egui::Ui,accept_label:&str) -> (bool,bool){
        let mut confirmed = false;
        let mut cancelled = false;
        ui.columns(2, |columns| {
            columns[0].vertical_centered_justified(|ui| {
                if ui.add_sized(
                    [ui.available_width(), MODAL_BTN_HEIGHT],
                    egui::Button::new(accept_label),
                )
                    .clicked()
                {
                    confirmed = true;
                }
            });
            columns[1].vertical_centered_justified(|ui| {
                if ui
                    .add_sized(
                        [ui.available_width(), MODAL_BTN_HEIGHT],
                        egui::Button::new(LBL_CANCEL),
                    )
                    .clicked()
                {
                    cancelled = true;
                }
            });
        });
        (confirmed,cancelled)

    }*/
    fn reset_form(&mut self) {
        self.name_form.clear();
        self.execution_time_form = String::from(DEFAULT_EXEC_TIME);
        self.repeats_type_form = String::from(REPEAT_DAILY);
        self.enable_repeats = false;
    }
    fn draw_workflow_widow(&mut self, ctx:&egui::Context) -> (bool, bool, bool){
        let mut open = self.show_form_new;
        let mut cancel = false;
        let mut confirm = false;
        let mode = self.form_mode;
        let title = match mode{
            FormMode::Create => MODAL_TITLE,
            FormMode::Edit {..} => "Edit Workflow",
        };
        let accept_label = match mode{
            FormMode::Create => LBL_ACCEPT,
            FormMode::Edit {..} => "Save Changes",
        };
        egui::Window::new(title)
            .open(&mut open)
            .id(egui::Id::new(MODAL_ID))
            .resizable(false)
            .collapsible(false)
            .default_pos(egui::pos2(
                ctx.content_rect().center().x - NEW_TASK_MODAL_WIDTH / 2.0,
                ctx.content_rect().center().y - NEW_TASK_MODAL_HEIGHT / 2.0,
            ))
            .default_width(MODAL_WIDTH)
            .show(ctx, |ui| {
                self.show_name_form(ui);
                self.show_execution_time_and_repetition(ui);
                ui.add_space(SPACE_LARGE);
                ui.add_space(SPACE_XLARGE);
                (confirm,cancel)= modal_buttons::show_cancel_and_acept_buttons(ui,accept_label,true);
            });
        (open, confirm, cancel)
    }
    pub fn show_form_new_workflow(&mut self, ctx: &egui::Context) {
        let (open, confirm,cancel ) = self.draw_workflow_widow(ctx);
        if confirm{
            match self.form_mode {
                FormMode::Create => self.create_workflow(),
                FormMode::Edit {workflow_id} => self.edit_workflow(workflow_id),
            }
        }
        let closed_confirm = confirm && !self.show_form_new;
        if closed_confirm || !open || cancel{
            self.reset_form();
            if !closed_confirm{
                self.show_form_new = false;
            }
        } else {
            self.show_form_new = open;
        }
    }
    
    /*fn show_controls(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui|{
            ui.label("Workflow:");
            let wf_name = self
                .selected_id
                .and_then(|id| self.workflows.iter().find(|w| w.state.id == id))
                .and_then(|w| w.name.as_deref())
                .unwrap_or("None");
            ui.strong(wf_name);
        });
        ui.add_space(SPACE_SMALL);
        
    }*/

    pub fn show_table_with_action(&mut self, ui: &mut Ui, action: &mut Option<WorkflowAction>) {
            let columns = [
                (COL_MIN_NAME,HDR_NAME),
                (COL_MIN_STATE,HDR_STATE),
                (COL_MIN_START,HDR_START),
                (COL_MIN_ELAPSED,HDR_ELAPSED),
                (COL_MIN_ACTIONS,HDR_ACTIONS),
            ];
            table_utils::build_table(ui, &columns)
            .header(HEADER_HEIGHT, |mut header| {
                table_utils::draw_table_header(&mut header, &columns);
            })
            .body(|mut body| {
                *action = self.show_workflows(&mut body);
            });
    }

    pub fn show(&mut self, ui: &mut Ui) -> Option<WorkflowAction> {
        ui.add_space(SPACE_LARGE);
        ui.horizontal(|ui| {
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.heading(
                    egui::RichText::new(LBL_WF_LIST)
                        .strong()
                        .size(FONT_SIZE_TITLE),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(egui::RichText::new(LBL_NEW_WF).size(FONT_SIZE_BUTTON)).clicked() {
                        if self.show_form_new {
                            self.show_form_new = false;
                        } else {
                            self.open_create_form();
                        }
                    }
                });
            });
        });
        if let Some(msg) = &self.status_msg.clone() {
            ui.colored_label(egui::Color32::YELLOW, msg);
        }
        if self.show_form_new {
            ui.add_space(SPACE_MEDIUM);
            self.show_form_new_workflow(ui.ctx());
        }
        ui.add_space(SPACE_LARGE);
        let table_max_height = ui.available_height();
        let mut action = None;
        egui::ScrollArea::vertical()
            .max_height(table_max_height)
            .id_salt("workflows_table_scroll")
            .show(ui, |ui| {
                self.show_table_with_action(ui, &mut action);
            });
        if self.pending_delete.is_some() {
            self.show_delete_confirm_modal(ui.ctx());
        }
        action
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    //contructor si usar new que porque necesita de tcp
    fn build_panel() -> WorkflowsPanel {
        WorkflowsPanel::new_workflow_panel()
    }

    #[test]
    fn test_options_chosen_by_user() {
        let repeat_every_hour = seconds_to_repeat_option(3600);
        let repeat_every_week = seconds_to_repeat_option(604800);
        let repeat_every_day = seconds_to_repeat_option(86400);
        assert_eq!(repeat_every_hour, REPEAT_HOURLY);
        assert_eq!(repeat_every_week, REPEAT_WEEKLY);
        assert_eq!(repeat_every_day, REPEAT_DAILY);
    }
    #[test]
    fn test_user_not_chosen_repeats_every() {
        let mut workflow = build_panel();
        workflow.enable_repeats = false;
        assert_eq!(workflow.resolve_repeats(), None);
        assert_eq!(workflow.status_msg,None);
    }
    #[test]
    fn test_user_chosen_repeats_every_hour(){
        let mut workflow = build_panel();
        workflow.enable_repeats = true;
        workflow.repeats_type_form = REPEAT_HOURLY.to_string();
        assert_eq!(workflow.resolve_repeats(), Some(3600));
    }
    #[test]
    fn test_user_chosen_repeats_every_day(){
        let mut workflow = build_panel();
        workflow.enable_repeats = true;
        workflow.repeats_type_form = REPEAT_DAILY.to_string();
        assert_eq!(workflow.resolve_repeats(), Some(86400));
    }
    #[test]
    fn test_user_edit_form_workflow_loads_repeats_selection(){
        let mut panel_workflows = build_panel();
        panel_workflows.workflows = vec![WorkflowResponse{
            state: WorkflowState{id:1},
            name:Some("wf".to_string()),
            execution_time: Some(3600),
            repeats_every: Some(604800),
            creation_date:None,
        }];
        panel_workflows.open_edit_form(1);
        assert_eq!(panel_workflows.repeats_type_form, REPEAT_WEEKLY.to_string());

    }
    #[test]
    fn test_user_edit_form_workflows_selection_no_repeast(){
        let mut panel_workflows = build_panel();
        panel_workflows.workflows = vec![WorkflowResponse{
            state: WorkflowState{id:2},
            name:Some("wf_2".to_string()),
            execution_time: Some(3600),
            repeats_every: None,
            creation_date:None,
        }];
        panel_workflows.open_edit_form(2);
        assert_eq!(panel_workflows.enable_repeats,false);
    }
}