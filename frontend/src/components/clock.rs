use crate::definition::*;
use crate::egui;

pub struct Clock;

impl Clock {
    pub fn draw(ui: &mut egui::Ui) {
        let now = chrono::Local::now();
        let time_str = now.format(CLOCK_TIME_FORMAT).to_string();

        let led_font = egui::FontId::new(
            CLOCK_FONT_SIZE,
            egui::FontFamily::Name(CLOCK_FONT_FAMILY.into()),
        );

        egui::Frame::canvas(ui.style())
            .fill(egui::Color32::from_rgb(
                CLOCK_BG_RGB.0,
                CLOCK_BG_RGB.1,
                CLOCK_BG_RGB.2,
            ))
            .inner_margin(egui::Margin::symmetric(CLOCK_MARGIN_X, CLOCK_MARGIN_Y))
            .show(ui, |ui| {
                let size = egui::vec2(CLOCK_WIDTH, CLOCK_HEIGHT);
                let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                let painter = ui.painter_at(rect);

                painter.text(
                    rect.center_top(),
                    egui::Align2::CENTER_TOP,
                    CLOCK_SHADOW_TEXT,
                    led_font.clone(),
                    egui::Color32::from_rgba_unmultiplied(
                        CLOCK_SHADOW_RGBA.0,
                        CLOCK_SHADOW_RGBA.1,
                        CLOCK_SHADOW_RGBA.2,
                        CLOCK_SHADOW_RGBA.3,
                    ),
                );

                painter.text(
                    rect.center_top(),
                    egui::Align2::CENTER_TOP,
                    &time_str,
                    led_font,
                    egui::Color32::from_rgba_unmultiplied(
                        CLOCK_ACTIVE_RGBA.0,
                        CLOCK_ACTIVE_RGBA.1,
                        CLOCK_ACTIVE_RGBA.2,
                        CLOCK_ACTIVE_RGBA.3,
                    ),
                );
            });
    }
}
