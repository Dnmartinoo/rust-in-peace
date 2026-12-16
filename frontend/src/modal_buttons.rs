use eframe::egui;
use crate::definition::{LBL_CANCEL, MODAL_BTN_HEIGHT, SPACE_REGULAR};

fn sized_button_clicked(ui: &mut egui::Ui, label:&str) -> bool{

    ui.add_sized(
        [ui.available_width(), MODAL_BTN_HEIGHT],
        egui::Button::new(label),
    )
    .clicked()
}

pub(crate) fn show_cancel_and_acept_buttons(ui: &mut egui::Ui, accept_label: &str, can_confirm:bool) -> (bool, bool) {
    let mut cancel = false;
    let mut confirm = false;
    ui.add_space(SPACE_REGULAR);
    ui.columns(2, |cols| {
        cols[0].add_enabled_ui(can_confirm, |ui| {
            if sized_button_clicked(ui,accept_label)
            {
                confirm = true;
            }
        });
        if sized_button_clicked(&mut cols[1],LBL_CANCEL)
        {
            cancel = true;
        }
    });
    (confirm, cancel)
}