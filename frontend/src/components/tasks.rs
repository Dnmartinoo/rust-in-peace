use crate::{client, table_utils};
use crate::modal_buttons;
use crate::components::workflows::WorkflowResponse;
use crate::definition::*;
use crate::states::{draw_status_dot, States};
use eframe::egui;
use serde::Deserialize;
use petgraph::graph::{DiGraph, NodeIndex};
use petgraph::Direction;
use std::collections::HashMap;

enum FormMode{
    Create,
    Edit{task_id: i64},
}
struct TaskForm {
    name: String,
    url: String,
    selected_parent_idx: usize,
    id_workflow: Option<i64>,
}
impl TaskForm {
    fn new() -> Self {
        Self {
            name: String::new(),
            url: String::new(),
            selected_parent_idx: 0,
            id_workflow: None,
        }
    }
}
#[derive(Deserialize, Clone)]
pub struct TaskState {
    pub id: i64,
}

#[derive(Deserialize)]
pub struct TaskResponse {
    pub state: TaskState,
    pub id_workflow: Option<i64>,
    pub name: Option<String>,
    pub task_filename: Option<String>,
    pub parent_task: Option<i64>,
    pub task_execution_state: Option<i64>,
}
struct NodeLayout {
    idx: usize,
    x: f32,
    y: f32,
    children: Vec<NodeLayout>,
}
fn draw_task_cell(row: &mut egui_extras::TableRow<'_, '_>, task_name: Option<&str>, state: &States) -> (Option<egui::Rect>, bool, bool){
    let name = task_name.unwrap_or(TXT_FALLBACK_DASH);
    let mut edit_clicked = false;
    let mut delete_clicked = false;
    let  total_row_rect: Option<egui::Rect> = None;

    row.col(|ui| {
        ui.label(name);
    });
    row.col(|ui| {
        draw_status_dot(ui,state.assign_color(),state.assign_labels())
    });
    row.col(|ui| {
        ui.label(state.start_time());
    });
    row.col(|ui| {
        ui.label(state.elapsed_time());
    });
    row.col(|ui| {
        let available = ui.available_size();
        ui.allocate_ui_with_layout(available, egui::Layout::left_to_right(egui::Align::Center), |ui| {
            let btn_size = egui::vec2(ROW_ACTION_BTN_WIDTH, ROW_ACTION_BTN_HEIGHT);
            let edit = egui::Button::new(egui::RichText::new("Edit")).min_size(btn_size);
            if ui.add(edit).on_hover_text(HOVER_EDIT_TASK).clicked() {
                edit_clicked = true;
            }
            let delete = egui::Button::new(egui::RichText::new("Delete")).min_size(btn_size);
            if ui.add(delete).on_hover_text("Delete task").clicked() {
                delete_clicked = true;
            }
        });
    });
    (total_row_rect, edit_clicked, delete_clicked)
}
fn get_task_row(body: &mut egui_extras::TableBody, ctx: &egui::Context, task:&TaskResponse, state: &States, i: usize,new_selected: &mut Option<usize>, edit_task_id:&mut Option<i64>, open_delete_for:&mut Option<(i64, String)>) {
    let is_selected = *new_selected == Some(i);
    body.row(ROW_HEIGHT_TASK, |mut row| {
        let (rect, edit_click, delete_click) = draw_task_cell(&mut row,task.name.as_deref(),state);
        if edit_click{
            *edit_task_id = Some(task.state.id);
        }
        if delete_click{
            let task_name = task.name.as_deref().unwrap_or(TXT_EMPTY_NAME);
            *open_delete_for = Some((task.state.id, task_name.to_string()));
        }
        let row_response = row.response().interact(egui::Sense::click());
        if row_response.clicked() {
            if *new_selected == Some(i) {
                *new_selected = None;
            } else {
                *new_selected = Some(i);
            }
        }
        if is_selected {
            if let Some(selection_rect) = rect {
                let bg_color = ctx.global_style().visuals.selection.bg_fill.linear_multiply(0.3);
                ctx.layer_painter(row_response.layer_id)
                    .rect_filled(selection_rect, 0.0, bg_color);
            }
        }
    });
}
pub struct TasksPanel {
    tasks: Vec<TaskResponse>,
    task_states: Vec<States>,
    form: Option<TaskForm>,
    form_mode: FormMode,
    workflows: Vec<WorkflowResponse>,
    selected_workflow_idx: usize,
    status_msg: Option<String>,
    show_graph: bool,
    selected_task_id: Option<usize>,
    agents: Vec<tp3::models::agent::Agent<tp3::Persisted>>,
    pending_delete: Option<(i64, String)>,
}

impl TasksPanel {
    pub fn new() -> Self {
        Self {
            tasks: Vec::new(),
            task_states: Vec::new(),
            form: None,
            workflows: Vec::new(),
            selected_workflow_idx: 0,
            status_msg: None,
            show_graph: false,
            form_mode: FormMode::Create,
            selected_task_id: None,
            agents: Vec::new(),
            pending_delete: None,
        }
    }
    pub fn sync_workflows(&mut self, workflows: &[WorkflowResponse]) {
        self.workflows = workflows.iter().cloned().collect();
    }
    pub fn sync_agents(&mut self, agents: &[tp3::models::agent::Agent<tp3::Persisted>]) {
        self.agents = agents.to_vec();
    }
    pub fn fetch_tasks_for_selected(&mut self) {
        let id = match self.workflows.get(self.selected_workflow_idx).map(|w| w.state.id) {
            Some(id) => id,
            None => return,
        };
        if let Ok(json) = client::get_all_tasks(id) {
            if let Ok(data) = serde_json::from_str::<Vec<TaskResponse>>(&json) {
                self.tasks = data;
            }
        }
    }
    pub fn sync_memory(&mut self) {
        self.task_states = self.tasks.iter().map(|t| {
            let is_running = self.agents.iter().any(|a| a.current_task_id() == Some(t.state.id));
            if is_running {
                States::Running { start: String::new(), elapsed: String::new() }
            } else {
                let db_state = t.task_execution_state.unwrap_or(0);
                States::from_task_execution_state(db_state)
            }
        }).collect();
    }
    fn resolve_parent_task(&self, selected_task_parent_id:usize) -> Option<i64>{
         if selected_task_parent_id == 0 {
            None
        } else {
            self.tasks
                .get(selected_task_parent_id - 1)
                .map(|t| t.state.id)
        }
    }
    fn confirm_create_task(&mut self) {
        let (name, url, parent_task) = match &self.form {
            Some(t) => {
                let name = t.name.trim().to_string();
                if name.is_empty() {
                    return;
                }
                let url = t.url.trim().to_string();
                let parent = self.resolve_parent_task(t.selected_parent_idx);
                (name, url, parent)
            }
            None => return,
        };
        let wf_id = match self
            .workflows
            .get(self.selected_workflow_idx)
            .map(|w| w.state.id)
        {
            Some(id) => id,
            None => {
                self.status_msg = Some(TXT_NO_WF_SELECTED.to_string());
                return;
            }
        };
        match client::create_task(wf_id, &name, &url, parent_task) {
            Ok(json) => {
                if parent_task.is_none() {
                    if let Ok(v) = serde_json::from_str::<serde_json::Value>(&json) {
                        if let Some(task_id) = v["state"]["id"].as_i64() {
                            let _ = client::set_workflow_root_task(wf_id, task_id);
                        }
                    }
                }
                self.status_msg = Some(format!("Task '{}' created.", name));
                self.form = None;
                self.fetch_tasks_for_selected();
            }
            Err(e) => self.status_msg = Some(format!("Error: {}", e)),
        }
    }
    fn show_workflow_selector(&mut self, ui: &mut egui::Ui) {
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(LBL_SELECT_WF);
                let prev = self.selected_workflow_idx;
                let name_workflow = self
                    .workflows
                    .get(self.selected_workflow_idx)
                    .and_then(|w| w.name.as_deref())
                    .unwrap_or(TXT_FALLBACK_DASH);
                egui::ComboBox::from_id_salt(SALT_WF_SELECTOR)
                    .selected_text(name_workflow)
                    .show_ui(ui, |ui| {
                        for i in 0..self.workflows.len() {
                            let name = self.workflows[i]
                                .name
                                .as_deref()
                                .unwrap_or(TXT_FALLBACK_DASH);
                            ui.selectable_value(&mut self.selected_workflow_idx, i, name);
                        }
                    });
                if self.selected_workflow_idx != prev {
                    self.fetch_tasks_for_selected();
                }
            });
        });
    }
    fn show_header(&mut self, ui: &mut egui::Ui) {
        let name_workflow = self
            .workflows
            .get(self.selected_workflow_idx)
            .and_then(|w| w.name.as_deref())
            .unwrap_or(TXT_FALLBACK_DASH);
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.strong(
                    egui::RichText::new(name_workflow).size(FONT_SIZE_BUTTON + 2.0),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(LBL_NEW_TASK).clicked() {
                        self.form = Some(TaskForm::new());
                        self.form_mode = FormMode::Create;
                        self.selected_task_id = None;
                    }
                });
            });
        });
    }

    fn apply_open_edit(&mut self, task_id: i64) {
        let Some(task) = self.tasks.iter().find(|t| t.state.id == task_id) else {
            return;
        };
        self.form_mode = FormMode::Edit { task_id };
        let mut form = TaskForm::new();
        form.name = task.name.clone().unwrap_or_default();
        form.url = task.task_filename.clone().unwrap_or_default();
        form.id_workflow = task.id_workflow;
        if let Some(parent_id) = task.parent_task {
            if let Some(id) = self.tasks.iter().position(|t| t.state.id == parent_id) {
                form.selected_parent_idx = id + 1;
            }
        }
        self.form = Some(form);
    }

    fn confirm_delete_task(&mut self, task_id: i64) {
        match client::delete_task(task_id) {
            Ok(()) => {
                self.status_msg = Some("Task deleted".to_string());
                self.selected_task_id = None;
                self.fetch_tasks_for_selected();
            }
            Err(e) => self.status_msg = Some(format!("Error: {}", e)),
        }
    }

    fn show_delete_confirm_modal(&mut self, ctx: &egui::Context) {
        let (task_id, name) = match &self.pending_delete {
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
                ui.label(format!("Delete Task?'{}'? This action cannot be undone", name));
                ui.add_space(SPACE_REGULAR);
                ui.columns(2, |cols| {
                    if cols[0]
                        .add_sized([cols[0].available_width(), MODAL_BTN_HEIGHT], egui::Button::new("Delete"))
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
                });
            });

        if confirmed {
            self.confirm_delete_task(task_id);
            self.pending_delete = None;
        } else if cancelled || !open {
            self.pending_delete = None;
        }
    }

    fn show_task_table(&mut self, ui: &mut egui::Ui) {
        let local_status: Option<String> = None;
        let tasks = &self.tasks;
        let mut edit_task_id: Option<i64> = None;
        let mut open_delete_for: Option<(i64, String)> = None;
        let mut new_selected: Option<usize> = self.selected_task_id;
        let ctx = ui.ctx().clone();
        let columns = [
            (COL_MIN_NAME, HDR_NAME),
            (COL_MIN_STATE, HDR_STATE),
            (COL_MIN_START, HDR_START_TIME),
            (COL_MIN_ELAPSED,HDR_ELAPSED),
            (COL_MIN_ACTIONS, HDR_ACTIONS),
        ];
        table_utils::build_table(ui, &columns).header(HEADER_HEIGHT_TASK, |mut header| {
            table_utils::draw_table_header(&mut header, &columns);
        }).body(|mut body| {
            for (i, t) in tasks.iter().enumerate() {
                let state = &self.task_states.get(i).cloned().unwrap_or(States::Failed);
                get_task_row(&mut body, &ctx, t, state, i, &mut new_selected, &mut edit_task_id, &mut open_delete_for);
            }
        });
        self.selected_task_id = new_selected;
        if let Some(msg) = local_status {
            self.status_msg = Some(msg);
        }
        if let Some(task_id) = edit_task_id {
            self.apply_open_edit(task_id);
        }
        if let Some(pair) = open_delete_for {
            self.pending_delete = Some(pair);
        }
    }

    fn show_footer(&mut self, ui: &mut egui::Ui) {
        ui.add_space(SPACE_MEDIUM);
        ui.add_space(SPACE_MEDIUM);
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.horizontal(|ui| {

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(LBL_SHOW_GRAPH).clicked() {
                        self.show_graph = true;
                    }
                });
            });
        });
    }
    fn create_box_to_enter_task_name(ui: &mut egui::Ui, form: &mut TaskForm) {
        ui.add_space(SPACE_REGULAR);
        egui::Frame::group(ui.style())
            .fill(ui.visuals().faint_bg_color)
            .show(ui, |ui| {
                ui.strong(LBL_NAME);
                ui.add_space(SPACE_SMALL);
                ui.add(
                    egui::TextEdit::singleline(&mut form.name)
                        .hint_text(HINT_TASK_NAME)
                        .desired_width(f32::INFINITY),
                );
            });
        ui.add_space(SPACE_REGULAR);
    }
    fn copy_script_to_scripts_dir(source_path: &str) -> Result<String, String> {
        let source = std::path::Path::new(source_path);
        let file_name = source
            .file_name()
            .ok_or_else(|| "Selected file has no valid name.".to_string())?
            .to_string_lossy()
            .to_string();

        std::fs::create_dir_all(PATH_SCRIPTS_DIR)
            .map_err(|e| format!("Could not create scripts folder: {}", e))?;

        let dest = std::path::Path::new(PATH_SCRIPTS_DIR).join(&file_name);
        if !dest.exists() {
            std::fs::copy(source, &dest)
                .map_err(|e| format!("Could not copy script to scripts folder: {}", e))?;
        }
        Ok(file_name)
    }
    fn create_box_to_enter_task_location(ui: &mut egui::Ui, form: &mut TaskForm) -> Option<String> {
        let mut picked_path: Option<String> = None;
        egui::Frame::group(ui.style())
            .fill(ui.visuals().faint_bg_color)
            .show(ui, |ui| {
                ui.strong(LBL_LOCATION);
                ui.add_space(SPACE_SMALL);
                ui.horizontal(|ui| {
                    let browse_btn_width = 32.0;
                    let spacing = ui.spacing().item_spacing.x;
                    let text_width =
                        ui.available_width() - browse_btn_width - spacing;
                    ui.add(
                        egui::TextEdit::singleline(&mut form.url)
                            .hint_text(HINT_LOCATION)
                            .desired_width(text_width),
                    );
                    if ui
                        .button("📂")
                        .on_hover_text("Select  file.sh")
                        .clicked()
                    {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Shell scripts", &["sh"])
                            .set_title("Select script (.sh)")
                            .pick_file()
                        {
                            picked_path = Some(path.to_string_lossy().to_string());
                        }
                    }
                });
            });
        picked_path
    }
    fn create_a_task_parent_selection(ui: &mut egui::Ui, form: &mut TaskForm, task_names: Vec<String>, tasks:
    &[TaskResponse], current_editing_id: Option<i64>) {
        ui.add_space(SPACE_REGULAR);
        egui::Frame::group(ui.style())
            .fill(ui.visuals().faint_bg_color)
            .show(ui, |ui| {
                ui.strong("Parent Task:");
                ui.add_space(SPACE_SMALL);
                let select_label = if form.selected_parent_idx == 0 {
                    TXT_NONE_PARENT.to_string()
                } else {
                    task_names
                        .get(form.selected_parent_idx - 1)
                        .map(|s| s.as_str())
                        .unwrap_or(TXT_FALLBACK_DASH)
                        .to_string()
                };
                egui::ComboBox::from_id_salt(SALT_PARENT_SELECTOR)
                    .selected_text(select_label)
                    .width(ui.available_width())
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut form.selected_parent_idx,
                            0,
                            TXT_NONE_PARENT,
                        );
                        for (i, task_item) in tasks.iter().enumerate() {
                            if let Some(editing_id) = current_editing_id {
                                if task_item.state.id == editing_id {
                                    continue;
                                }
                            }
                            let name = task_item.name.as_deref().unwrap_or(TXT_FALLBACK_DASH);
                            ui.selectable_value(
                                &mut form.selected_parent_idx,
                                i + 1,
                                name,
                            );
                        }
                    });
            });
    }

    fn draw_task_window(&mut self, ctx: &egui::Context) -> (bool, bool, bool, Option<String>) {
        let task_names: Vec<String> = self
            .tasks
            .iter()
            .map(|t| t.name.as_deref().unwrap_or(TXT_FALLBACK_DASH).to_string())
            .collect();
        let current_editing_id = match self.form_mode {
            FormMode::Edit { task_id } => Some(task_id),
            FormMode::Create => None,
        };
        let is_edit = current_editing_id.is_some();
        let modal_title = if is_edit { "Edit task" } else { LBL_NEW_TASK };
        let mut open = true;
        let mut confirmed = false;
        let mut cancelled = false;
        let mut picked_path: Option<String> = None;
        egui::Window::new(modal_title)
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_pos(egui::pos2(
                ctx.content_rect().center().x - NEW_TASK_MODAL_WIDTH / 2.0,
                ctx.content_rect().center().y - NEW_TASK_MODAL_HEIGHT / 2.0,
            ))
            .fixed_size([NEW_TASK_MODAL_WIDTH, NEW_TASK_MODAL_HEIGHT])
            .show(ctx, |ui| {
                let form = match self.form.as_mut() {
                    Some(f) => f,
                    None => return,
                };
                Self::create_box_to_enter_task_name(ui, form);
                if let Some(path) = Self::create_box_to_enter_task_location(ui, form) {
                    picked_path = Some(path);
                }
                Self::create_a_task_parent_selection(ui, form, task_names, &self.tasks, current_editing_id);
                let can_confim = !form.name.trim().is_empty();
                let (conf, can) = modal_buttons::show_cancel_and_acept_buttons(ui, LBL_ACCEPT, can_confim);
                cancelled = can;
                confirmed = conf;
            });
        (open, confirmed, cancelled, picked_path)
    }
    fn show_modal_form(&mut self, ctx: &egui::Context) {
        let (open, confirmed, cancelled, picked_path) = self.draw_task_window(ctx);
        if let Some(path) = picked_path {
            match Self::copy_script_to_scripts_dir(&path) {
                Ok(file_name) => {
                    if let Some(form) = self.form.as_mut() {
                        form.url = file_name;
                    }
                }
                Err(e) => {
                    self.status_msg = Some(e);
                }
            }
        }
        if confirmed {
            match self.form_mode {
                FormMode::Create => self.confirm_create_task(),
                FormMode::Edit { task_id } => self.confirm_edit_task(task_id),
            }
        } else if cancelled || !open {
            self.form = None;
        }
    }

    fn confirm_edit_task(&mut self, task_id: i64) {
        let (name, location, parent_task, id_workflow) = match &self.form {
            Some(t) => {
                let name = t.name.trim().to_string();
                if name.is_empty() {
                    return;
                }
                let location = t.url.trim().to_string();
                let parent =self.resolve_parent_task(t.selected_parent_idx);
                (name, location, parent, t.id_workflow)
            }
            None => return,
        };
        match client::edit_task(task_id, id_workflow, &name, &location, parent_task) {
            Ok(()) => {
                self.status_msg = Some(format!("Tarea '{}' editada.", name));
                self.form = None;
                self.selected_task_id = None;
                self.fetch_tasks_for_selected();
            }
            Err(e) => self.status_msg = Some(format!("Error: {}", e)),
        }
    }
    fn show_graph_modal(&mut self, ctx: &egui::Context) {
        let mut open = true;
        egui::Window::new(LBL_TASK_GRAPH_TITLE)
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_pos(egui::pos2(ctx.content_rect().center().x - GRAPH_MODAL_MIN_WIDTH / 2.0,
                                    ctx.content_rect().center().y - GRAPH_MODAL_MIN_HEIGHT / 2.0))
            .default_size([GRAPH_MODAL_MIN_WIDTH, GRAPH_MODAL_MIN_HEIGHT])
            .min_size([GRAPH_MODAL_MIN_WIDTH, GRAPH_MODAL_MIN_HEIGHT])
            .show(ctx, |ui| {
                if self.tasks.is_empty() {
                    ui.centered_and_justified(|ui| {
                        ui.label(TXT_NO_TASKS_GRAPH_WARN);
                    });
                    return;
                }
                self.draw_task_tree(ui);
            });
        if !open {
            self.show_graph = false;
        }
    }
    fn build_task_graph(&self) -> (DiGraph<usize, ()>, Vec<NodeIndex>) {
        let mut graph = DiGraph::<usize, ()>::new();
        let node_indexs: Vec<NodeIndex> = (0..self.tasks.len())
            .map(|i| graph.add_node(i))
            .collect();
        let id_to_idx: HashMap<i64, usize> = self
            .tasks
            .iter()
            .enumerate()
            .map(|(i, t)| (t.state.id, i))
            .collect();
        for (i, task) in self.tasks.iter().enumerate() {
            if let Some(parent_id) = task.parent_task {
                if let Some(&parent_idx) = id_to_idx.get(&parent_id) {
                    graph.add_edge(node_indexs[parent_idx], node_indexs[i], ());
                }
            }
        }
        let roots: Vec<NodeIndex> = node_indexs
            .iter()
            .filter(|&&n| graph.neighbors_directed(n, Direction::Incoming).count() == 0)
            .copied()
            .collect();
        (graph, roots)
    }
    fn draw_task_tree(&self, ui: &mut egui::Ui) {
        if self.tasks.is_empty() {
            ui.centered_and_justified(|ui| {
                ui.label(TXT_NO_TASKS_GRAPH_WARN);
            });
            return
        }
        let (graph, roots) = self.build_task_graph();
        if roots.is_empty() {
            ui.centered_and_justified(|ui| {
                ui.label(TXT_NO_TASKS_GRAPH_WARN);
            });
            return;
        }
        if petgraph::algo::is_cyclic_directed(&graph) {
            ui.centered_and_justified(|ui| {
                ui.colored_label(egui::Color32::RED, "Task graph contains a cycle");
            });
            return;
        }
        egui::ScrollArea::both().show(ui, |ui| {
            let mut x_cursor = 0.0f32;
            let layouts: Vec<NodeLayout> = roots
                .iter()
                .map(|&r| self.compute_layout(&graph, r, 0, &mut x_cursor))
                .collect();
            let total_width = (x_cursor - GRAPH_SIBLING_GAP).max(GRAPH_NODE_WIDTH);
            let max_y = layouts
                .iter()
                .map(|l| self.subtree_max_y(l))
                .fold(0.0f32, f32::max);

            let (response, painter) = ui.allocate_painter(
                egui::vec2(
                    total_width + GRAPH_PADDING * 2.0,
                    max_y + GRAPH_NODE_HEIGHT + GRAPH_PADDING * 2.0,
                ),
                egui::Sense::hover(),
            );
            let origin = response.rect.min + egui::vec2(GRAPH_PADDING, GRAPH_PADDING);
            for layout in &layouts {
                self.draw_node_boxes(&painter, layout, origin);
            }
        });
    }
    fn subtree_max_y(&self, node: &NodeLayout) -> f32 {
        node.children
            .iter()
            .map(|n| self.subtree_max_y(n))
            .fold(node.y, f32::max)
    }

    fn compute_layout(&self, graph: &DiGraph<usize, ()>, node: NodeIndex, depth: usize, x_cursor: &mut f32) -> NodeLayout {
        let task_id = graph[node];
        let mut children: Vec<NodeIndex> = graph
            .neighbors_directed(node, Direction::Outgoing)
            .collect();
        children.reverse();
        if children.is_empty() {
            let center_x = *x_cursor + GRAPH_NODE_WIDTH / 2.0;
            *x_cursor += GRAPH_NODE_WIDTH + GRAPH_SIBLING_GAP;
            return NodeLayout {
                idx: task_id,
                x: center_x,
                y: depth as f32 * (GRAPH_NODE_HEIGHT + GRAPH_LEVEL_GAP),
                children: Vec::new(),
            };
        }
        let child_layouts: Vec<NodeLayout> = children
            .into_iter()
            .map(|c| self.compute_layout(graph, c, depth + 1, x_cursor))
            .collect();
        let first_x = child_layouts.first().unwrap().x;
        let last_x = child_layouts.last().unwrap().x;
        NodeLayout {
            idx: task_id,
            x: (first_x + last_x) / 2.0,
            y: depth as f32 * (GRAPH_NODE_HEIGHT + GRAPH_LEVEL_GAP),
            children: child_layouts,
        }
    }
    fn draw_node_boxes(&self, painter: &egui::Painter, layout: &NodeLayout, origin: egui::Pos2) {
        let task = match self.tasks.get(layout.idx) {
            Some(t) => t,
            None => return,
        };
        let state = self
            .task_states
            .get(layout.idx)
            .cloned()
            .unwrap_or(States::Failed);
        let name = task.name.as_deref().unwrap_or(TXT_FALLBACK_DASH);
        let box_rect = egui::Rect::from_min_size(
            origin + egui::vec2(layout.x - GRAPH_NODE_WIDTH / 2.0, layout.y),
            egui::vec2(GRAPH_NODE_WIDTH, GRAPH_NODE_HEIGHT),
        );
        for child in &layout.children {
            let child_top_center = origin + egui::vec2(child.x, child.y);
            painter.line_segment(
                [box_rect.center_bottom(), child_top_center],
                egui::Stroke::new(1.5_f32, painter.ctx().global_style().visuals.weak_text_color()),
            );
        }
        let fill = state.assign_color();
        painter.rect_filled(box_rect, 6.0, fill);
        painter.rect_stroke(
            box_rect,
            6.0,
            egui::Stroke::new(1.0_f32, egui::Color32::from_black_alpha(90)),
            egui::StrokeKind::Outside,
        );
        painter.text(
            box_rect.center() - egui::vec2(0.0, 2.0),
            egui::Align2::CENTER_CENTER,
            name,
            egui::FontId::proportional(14.0),
            egui::Color32::BLACK,
        );
        for child in &layout.children {
            self.draw_node_boxes(painter, child, origin);
        }
    }
    pub fn show(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.show_workflow_selector(ui);
        ui.add_space(SPACE_REGULAR);
        self.show_header(ui);
        ui.add_space(SPACE_MEDIUM);
        let footer_height = ROW_ACTION_BTN_HEIGHT + SPACE_MEDIUM * 4.0;
        let available_height = ui.available_height();
        let table_max_height = (available_height - footer_height).max(0.0);
        egui::ScrollArea::vertical()
            .max_height(table_max_height)
            .id_salt("tasks_table_scroll")
            .show(ui, |ui| {
                self.show_task_table(ui);
            });
        self.show_footer(ui);
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.selected_task_id = None;
        }
        if let Some(msg) = &self.status_msg {
            ui.add_space(SPACE_MEDIUM);
            ui.colored_label(egui::Color32::YELLOW, msg);
        }
        if self.form.is_some() {
            self.show_modal_form(&ctx);
        }
        if self.pending_delete.is_some() {
            self.show_delete_confirm_modal(&ctx);
        }
        if self.show_graph {
            self.show_graph_modal(&ctx);
        }
    }
    pub fn select_workflow_by_id(&mut self, workflow_id: i64) {
        if let Some(id) = self.workflows.iter().position(|w| w.state.id == workflow_id) {
            self.selected_workflow_idx = id;
            self.fetch_tasks_for_selected();
        }
    }
}