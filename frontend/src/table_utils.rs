use egui_extras::{Column, TableBuilder};
use crate::egui;
pub fn draw_table_header(header: &mut egui_extras::TableRow, columns: &[(f32, &str)]){
    for (_, label) in columns{
        header.col(|ui |
            {
            ui.strong(*label);
                    });
    }
}

pub fn build_table<'a>(ui:&'a mut egui::Ui,columns:&[(f32, &str)]) ->  TableBuilder<'a> {
    let mut table = TableBuilder::new(ui)
        .striped(true)
        .cell_layout(egui::Layout::left_to_right(egui::Align::Center));
    for (min_w, _) in columns {
        table = table.column(Column::remainder().at_least(*min_w));
    }
    table
}