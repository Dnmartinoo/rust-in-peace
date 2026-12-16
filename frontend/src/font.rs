use crate::egui;

pub fn setup_of_fonts(comp: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "dseg7".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/DSEG7Modern-Bold.ttf")).into(),
    );
    fonts.families.insert(
        egui::FontFamily::Name("LED".into()),
        vec!["dseg7".to_owned(), "Hack".to_owned()],
    );
    comp.set_fonts(fonts);
}
