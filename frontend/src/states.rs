use crate::definition::*;
use eframe::egui;
#[derive(Clone)]
pub enum States {
    Completed { start: String, elapsed: String },
    Running {start:String, elapsed:String},
    Waiting {start: String},
    Failed,
}
pub fn draw_status_dot(ui:&mut egui::Ui, color: egui::Color32, label: &str){
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::hover());
        ui.painter().circle_filled(rect.center(), 5.0, color);
        ui.label(label);
    });
}
impl States {

    pub fn from_execution_state(v: i64) -> Self {
        match v {
            0 => States::Waiting {start:String::new()},
            1 => States::Running {start:String::new(), elapsed:String::new()},
            2 | 3 => States::Completed { start: String::new(), elapsed: String::new() },
            4 => States::Failed,
            _ => States::Waiting {start:String::new()},
        }
    }

    pub fn from_task_execution_state(v: i64) -> Self {
        match v {
            0 => States::Waiting {start:String::new()},
            1 => States::Running {start:String::new(), elapsed:String::new()},
            2 => States::Completed { start: String::new(), elapsed: String::new() },
            3 => States::Failed,
            _ => States::Waiting {start:String::new()},
        }
    }
    pub fn assign_color(&self) -> egui::Color32 {
        match self {
            States::Completed { .. } => egui::Color32::GREEN,
            States::Running { .. } => RUNNING_COLOR,
            States::Waiting {..} => egui::Color32::LIGHT_GRAY,
            States::Failed => egui::Color32::RED,
        }

    }
    pub fn assign_labels(&self) -> &str {
        match self {
            States::Completed { .. } => "Executed",
            States::Running { .. } => "Running",
            States::Waiting{..} => "Waiting",
            States::Failed => "Failed",
        }
    }
    pub fn start_time(&self) -> &str {
        if let States::Completed { start, .. } = self {
            start
        } else if let States::Waiting { start } = self {
            start
        } else if let States::Running{start, ..} = self{
            start
        }else{
            "-"
        }
    }
    pub fn elapsed_time(&self) -> &str {
        if let States::Completed { elapsed, .. } = self {
            elapsed
        } else if let States::Running { elapsed, .. } = self {
            elapsed
        }else {
            "-"
        }
    }
}
