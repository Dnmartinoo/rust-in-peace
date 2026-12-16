use eframe::egui;
use crate::definition::*;
use crate::client;

pub struct LoginPanel{
    username: String,
    password: String,
    attempts: u8,
    error_msg: Option<String>,
    pub authenticated: bool,
    pub is_admin: bool,
}
fn validate_login(attempts:u8, result: Result<bool,String>) -> (u8, Option<String>, bool, bool){
    match result {
        Ok(is_admin) => (attempts, None, true, is_admin),
        Err(_) => {
            let new_attempts = attempts.saturating_sub(1);
            let error_msg = if new_attempts == 0 {
                Some("Maximum login attempts exceeded.".to_string())
            } else {
                Some(format!("Invalid credentials. {} attempts remaining.", new_attempts))
            };
            (new_attempts, error_msg, false, false)
        }
    }
}
impl LoginPanel{
    pub fn new() -> Self{
        Self{
            username: String::new(),
            password : String::new(),
            attempts : MAX_ATTEMPTS,
            error_msg : None,
            authenticated : false,
            is_admin: false,
        }
    }

fn try_to_login(&mut self) {
    let res_log = client::login(&self.username, &self.password);
    let (current_attempts, msg, auth, is_admin) = validate_login(self.attempts, res_log);
    self.attempts = current_attempts;
    self.error_msg = msg;
    self.authenticated = auth;
    self.is_admin = is_admin;
    if !auth {
        self.password.clear();
    }
}

    pub fn show_login(&mut self, ui: &mut egui::Ui) -> bool{
        let mut closed = false;
        egui::CentralPanel::default().show_inside(ui, |ui| {
            let panel_rect = ui.max_rect();
            let available_width = (panel_rect.width() - WINDOW_MARGIN * 2.0).max(0.0);
            let available_height = (panel_rect.height() - WINDOW_MARGIN * 2.0).max(0.0);
            let card_width = CARD_WIDTH.min(available_width);
            let card_height = CARD_HEIGHT.min(available_height);
            let card_rect = egui::Rect::from_center_size(
                panel_rect.center(),
                egui::vec2(card_width, card_height),
            );
            ui.scope_builder(
                egui::UiBuilder::new().max_rect(card_rect),|ui|{
                egui::Frame::group(ui.style())
                    .inner_margin(egui::Margin::same(CARD_INNER_MARGIN as i8))
                    .show(ui, |ui|{
                            ui.set_width((card_width - CARD_INNER_MARGIN * 2.0).max(150.0));
                        ui.vertical_centered(|ui|{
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
                            });
                        });
                        ui.add_space(SPACE_XLARGE);
                        ui.label("User:");
                        ui.add(
                          egui::TextEdit::singleline(&mut self.username)
                              .desired_width(f32::INFINITY),
                        );
                        ui.label("Password:");
                        let password_response = ui.add(
                            egui::TextEdit::singleline(&mut self.password)
                                .password(true)
                                .desired_width(f32::INFINITY),
                        );
                        let enter_pressed = password_response.lost_focus()
                            && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        ui.add_space(SPACE_MEDIUM);
                        let login_clicked = ui

                            .add_sized([ui.available_width(),32.0],egui::Button::new(   "Sign In"))

                            .clicked();
                        if login_clicked || enter_pressed{
                            self.try_to_login();
                        }
                        if let Some(msg) = &self.error_msg{
                            ui.add_space(SPACE_REGULAR);
                            ui.colored_label(egui::Color32::LIGHT_RED, msg);

                        }
                    });
            });
        });
        if self.attempts == 0 &&  !self.authenticated{
            closed = true;
        }
        closed
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn test_login_succesful(){
        let (attempts, msg, auth, is_admin) = validate_login(3, Ok(true));
        assert_eq!(attempts, 3);
        assert_eq!(msg, None);
        assert!(auth);
        assert!(is_admin);
    }
    #[test]
    fn test_login_failed_with_remaining(){
        let (attempts, msg, auth, is_admin) = validate_login(3, Err("Invalid credentials".to_string()));
        assert_eq!(attempts, 2);
        assert_eq!(msg, Some("Invalid credentials. 2 attempts remaining.".to_string()));
        assert!(!auth);
        assert!(!is_admin);
    }
    #[test]
    fn test_login_failed(){
        let (attempts, msg, auth, is_admin) = validate_login(1, Err("Invalid credentials".to_string()));
        assert_eq!(attempts, 0);
        assert_eq!(msg, Some("Maximum login attempts exceeded.".to_string()));
        assert!(!auth);
        assert!(!is_admin);
    }
}