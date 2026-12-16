use crate::client;
use crate::definition::*;
use eframe::egui;
use egui_extras::{Column, TableBuilder};
use serde::Deserialize;

const ROOT_USER_ID: i64 = 0;
const USERS_PER_PAGE: usize = 10;

enum FormMode {
    Create,
    Edit { user_id: i64 },
}

struct UserForm {
    name: String,
    username: String,
    password: String,
    is_admin: bool,
}

impl UserForm {
    fn new() -> Self {
        Self {
            name: String::new(),
            username: String::new(),
            password: String::new(),
            is_admin: false,
        }
    }
}

#[derive(Deserialize, Clone)]
pub struct UserResponse {
    pub id: i64,
    pub name: Option<String>,
    pub username: Option<String>,
    pub last_login: Option<String>,
    pub is_admin: Option<bool>,
}

pub struct UsersPanel {
    users: Vec<UserResponse>,
    form: Option<UserForm>,
    form_mode: FormMode,
    status_msg: Option<String>,
    search_query: String,
    current_page: usize,
    pending_delete: Option<(i64, String)>,
}

impl UsersPanel {
    pub fn new() -> Self {
        Self {
            users: Vec::new(),
            form: None,
            form_mode: FormMode::Create,
            status_msg: None,
            search_query: String::new(),
            current_page: 0,
            pending_delete: None,
        }
    }

    pub fn fetch_users(&mut self) {
        if let Ok(json) = client::get_all_users() {
            if let Ok(data) = serde_json::from_str::<Vec<UserResponse>>(&json) {
                self.users = data;
                self.current_page = 0;
            } else {
                self.status_msg = Some("No se pudo leer la lista de usuarios.".to_string());
            }
        }
    }

    fn visible_users(&self) -> Vec<&UserResponse> {
        let query = self.search_query.trim().to_lowercase();
        self.users
            .iter()
            .filter(|u| u.id != ROOT_USER_ID)
            .filter(|u| {
                if query.is_empty() {
                    return true;
                }
                let name_match = u.name.as_deref().unwrap_or("").to_lowercase().contains(&query);
                let username_match = u.username.as_deref().unwrap_or("").to_lowercase().contains(&query);
                name_match || username_match
            })
            .collect()
    }

    fn confirm_create_user(&mut self) {
        let (name, username, password, is_admin) = match &self.form {
            Some(f) => {
                let name = f.name.trim().to_string();
                let username = f.username.trim().to_string();
                if name.is_empty() || username.is_empty() || f.password.is_empty() {
                    return;
                }
                (name, username, f.password.clone(), f.is_admin)
            }
            None => return,
        };

        match client::register_user(&name, &username, &password, is_admin) {
            Ok(_) => {
                self.status_msg = Some(format!("Usuario '{}' creado.", username));
                self.form = None;
                self.fetch_users();
            }
            Err(e) => self.status_msg = Some(format!("Error: {}", e)),
        }
    }

    fn confirm_edit_user(&mut self, user_id: i64) {
        if user_id == ROOT_USER_ID {
            self.status_msg = Some("El usuario root no puede modificarse.".to_string());
            self.form = None;
            return;
        }

        let (name, password, is_admin) = match &self.form {
            Some(f) => {
                let name = f.name.trim().to_string();
                if name.is_empty() {
                    return;
                }
                let password = if f.password.trim().is_empty() {
                    None
                } else {
                    Some(f.password.trim().to_string())
                };
                (name, password, f.is_admin)
            }
            None => return,
        };

        match client::edit_user(user_id, &name, password.as_deref(), is_admin) {
            Ok(_) => {
                self.status_msg = Some(format!("Usuario '{}' editado.", name));
                self.form = None;
                self.fetch_users();
            }
            Err(e) => self.status_msg = Some(format!("Error: {}", e)),
        }
    }
     fn confirm_delete_user(&mut self, user_id: i64) {
         if user_id == ROOT_USER_ID {
             self.status_msg = Some("El usuario root no puede eliminarse.".to_string());
             return;
         }
         match client::delete_user(user_id) {
             Ok(_) => {
                 self.status_msg = Some("Usuario eliminado.".to_string());
                 self.fetch_users();
             }
             Err(e) => self.status_msg = Some(format!("Error: {}", e)),
         }
     }

    fn show_header(&mut self, ui: &mut egui::Ui) {
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.strong(egui::RichText::new("Usuarios").size(FONT_SIZE_BUTTON + 2.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Nuevo usuario").clicked() {
                        self.form = Some(UserForm::new());
                        self.form_mode = FormMode::Create;
                    }
                });
            });
        });
    }

    fn show_search_bar(&mut self, ui: &mut egui::Ui) {
        ui.add_space(SPACE_MEDIUM);
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Buscar:");
                let changed = ui
                    .add(
                        egui::TextEdit::singleline(&mut self.search_query)
                            .hint_text("Nombre o usuario...")
                            .desired_width(240.0),
                    )
                    .changed();
                if changed {
                    self.current_page = 0;
                }
                if !self.search_query.is_empty() && ui.button("Limpiar").clicked() {
                    self.search_query.clear();
                    self.current_page = 0;
                }
            });
        });
    }

    fn show_users_table(&mut self, ui: &mut egui::Ui) {
        let filtered: Vec<UserResponse> = self.visible_users().into_iter().cloned().collect();
        let total = filtered.len();
        let total_pages = total.div_ceil(USERS_PER_PAGE).max(1);
        if self.current_page >= total_pages {
            self.current_page = total_pages - 1;
        }

        let start = self.current_page * USERS_PER_PAGE;
        let end = (start + USERS_PER_PAGE).min(total);
        let page_rows: Vec<UserResponse> = filtered[start..end].to_vec();

        let mut open_edit_for: Option<(i64, String, bool)> = None;

        TableBuilder::new(ui)
            .striped(true)
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .column(Column::remainder().at_least(COL_MIN_NAME))
            .column(Column::remainder().at_least(COL_MIN_NAME))
            .column(Column::remainder().at_least(COL_MIN_STATE))
            .column(Column::remainder().at_least(COL_MIN_START))
            .column(Column::remainder().at_least(COL_MIN_ACTIONS))
            .header(HEADER_HEIGHT_TASK, |mut header| {
                header.col(|ui| { ui.strong("Nombre"); });
                header.col(|ui| { ui.strong("Usuario"); });
                header.col(|ui| { ui.strong("Rol"); });
                header.col(|ui| { ui.strong("Último login"); });
                header.col(|ui| { ui.strong(HDR_ACTIONS); });
            })
            .body(|mut body| {
                for u in &page_rows {
                    body.row(ROW_HEIGHT_TASK, |mut row| {
                        row.col(|ui| { ui.label(u.name.as_deref().unwrap_or(TXT_FALLBACK_DASH)); });
                        row.col(|ui| { ui.label(u.username.as_deref().unwrap_or(TXT_FALLBACK_DASH)); });
                        row.col(|ui| {
                            let is_admin = u.is_admin.unwrap_or(false);
                            ui.label(if is_admin { "Admin" } else { "Usuario" });
                        });
                        row.col(|ui| { ui.label(u.last_login.as_deref().unwrap_or(TXT_FALLBACK_DASH)); });
                        row.col(|ui| {
                            let btn_size = egui::vec2(ROW_ACTION_BTN_WIDTH, ROW_ACTION_BTN_HEIGHT);
                            ui.horizontal(|ui| {
                                let edit = egui::Button::new(egui::RichText::new("Edit")).min_size(btn_size);
                                if ui.add(edit).clicked() {
                                    open_edit_for = Some((
                                        u.id,
                                        u.name.clone().unwrap_or_default(),
                                        u.is_admin.unwrap_or(false),
                                    ));
                                }
                                let delete = egui::Button::new(egui::RichText::new("Delete")).min_size(btn_size);
                                if ui.add(delete).clicked() {
                                    self.pending_delete = Some((u.id, u.username.clone().unwrap_or_default()));
                                }
                            });
                        });
                    });
                }
            });

        ui.add_space(SPACE_SMALL);
        ui.horizontal(|ui| {
            ui.add_enabled_ui(self.current_page > 0, |ui| {
                if ui.button("« Anterior").clicked() {
                    self.current_page -= 1;
                }
            });
            ui.label(format!("Página {} de {}", self.current_page + 1, total_pages));
            ui.add_enabled_ui(self.current_page + 1 < total_pages, |ui| {
                if ui.button("Siguiente »").clicked() {
                    self.current_page += 1;
                }
            });
            ui.weak(format!("({} usuarios)", total));
        });

        if let Some((id, name, is_admin)) = open_edit_for {
            self.form_mode = FormMode::Edit { user_id: id };
            let mut form = UserForm::new();
            form.name = name;
            form.is_admin = is_admin;
            self.form = Some(form);
        }
    }

    fn show_modal_form(&mut self, ctx: &egui::Context) {
        let is_edit = matches!(self.form_mode, FormMode::Edit { .. });
        let title = if is_edit { "Editar usuario" } else { "Nuevo usuario" };
        let mut open = true;
        let mut confirmed = false;
        let mut cancelled = false;

        egui::Window::new(title)
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .fixed_size([NEW_TASK_MODAL_WIDTH, NEW_TASK_MODAL_HEIGHT])
            .show(ctx, |ui| {
                let form = match self.form.as_mut() {
                    Some(f) => f,
                    None => return,
                };

                ui.strong("Nombre");
                ui.add(egui::TextEdit::singleline(&mut form.name).desired_width(f32::INFINITY));

                ui.add_space(SPACE_SMALL);
                ui.strong("Usuario");
                ui.add_enabled(
                    !is_edit,
                    egui::TextEdit::singleline(&mut form.username).desired_width(f32::INFINITY),
                );

                ui.add_space(SPACE_SMALL);
                ui.strong(if is_edit { "Nueva contraseña (opcional)" } else { "Contraseña" });
                ui.add(
                    egui::TextEdit::singleline(&mut form.password)
                        .password(true)
                        .desired_width(f32::INFINITY),
                );

                ui.add_space(SPACE_SMALL);
                ui.checkbox(&mut form.is_admin, "Es administrador");

                ui.add_space(SPACE_REGULAR);
                ui.columns(2, |cols| {
                    if cols[0]
                        .add_sized([cols[0].available_width(), MODAL_BTN_HEIGHT], egui::Button::new(LBL_ACCEPT))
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
            match self.form_mode {
                FormMode::Create => self.confirm_create_user(),
                FormMode::Edit { user_id } => self.confirm_edit_user(user_id),
            }
        } else if cancelled || !open {
            self.form = None;
        }
    }

    fn show_delete_confirm_modal(&mut self, ctx: &egui::Context) {
        let (user_id, username) = match &self.pending_delete {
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
                ui.label(format!("¿Eliminar al usuario '{}'? Esta acción no se puede deshacer.", username));
                ui.add_space(SPACE_REGULAR);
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
                });
            });

        if confirmed {
            self.confirm_delete_user(user_id);
            self.pending_delete = None;
        } else if cancelled || !open {
            self.pending_delete = None;
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();

        self.show_header(ui);
        self.show_search_bar(ui);
        ui.add_space(SPACE_MEDIUM);
        self.show_users_table(ui);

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
    }
}