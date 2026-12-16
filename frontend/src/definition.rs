use eframe::egui;
pub const CLOCK_FONT_SIZE: f32 = 32.0;
pub const CLOCK_WIDTH: f32 = 175.0;
pub const CLOCK_HEIGHT: f32 = 40.0;
pub const CLOCK_TIME_FORMAT: &str = "%H:%M:%S";
pub const CLOCK_FONT_FAMILY: &str = "LED";
pub const CLOCK_SHADOW_TEXT: &str = "88:88:88";

pub const CLOCK_BG_RGB: (u8, u8, u8) = (10, 10, 10);
pub const CLOCK_MARGIN_X: i8 = 10;
pub const CLOCK_MARGIN_Y: i8 = 6;

pub const CLOCK_SHADOW_RGBA: (u8, u8, u8, u8) = (0, 180, 60, 15);
pub const CLOCK_ACTIVE_RGBA: (u8, u8, u8, u8) = (0, 255, 225, 90);

pub const PORT_FRONTEND: u16 = 9998;

pub const RUNNING_COLOR: egui::Color32 = egui::Color32::from_rgb(255, 215, 0);

pub const ROW_HEIGHT: f32 = 35.0;
pub const HEADER_HEIGHT: f32 = 30.0;
pub const MODAL_WIDTH: f32 = 450.0;
pub const TIME_INPUT_WIDTH: f32 = 60.0;
pub const CONTROL_BTN_WIDTH: f32 = 40.0;
pub const CONTROL_BTN_HEIGHT: f32 = 30.0;

pub const COL_MIN_NAME: f32 = 100.0;
pub const COL_MIN_STATE: f32 = 80.0;
pub const COL_MIN_START: f32 = 90.0;
pub const COL_MIN_ELAPSED: f32 = 90.0;
pub const COL_MIN_ACTIONS: f32 = 120.0;

pub const CONSOLE_MIN_HEIGHT: f32 = 100.0;
pub const SPACE_SMALL: f32 = 4.0;
pub const SPACE_MEDIUM: f32 = 6.0;
pub const SPACE_REGULAR: f32 = 8.0;
pub const SPACE_LARGE: f32 = 10.0;
pub const SPACE_XLARGE: f32 = 15.0;
pub const SPACE_XXLARGE: f32 = 20.0;

pub const FONT_SIZE_TITLE: f32 = 16.0;
pub const FONT_SIZE_BUTTON: f32 = 14.0;
pub const DEFAULT_EXEC_TIME: &str = "10:00";
pub const REPEAT_DAILY: &str = "daily at the current time";
pub const REPEAT_HOURLY: &str = "hourly";
pub const REPEAT_WEEKLY: &str = "weekly";
pub const TXT_EMPTY_NAME: &str = "Still unnamed";
pub const STATUS_EMPTY_NAME_ERR: &str = "The name cannot be empty";
pub const STATUS_WF_CREATED: &str = "Workflow created";
pub const BTN_PLAY: &str = "▶";
pub const BTN_PAUSE: &str = "⏸";
pub const BTN_STOP: &str = "⏹";
pub const LBL_ACCEPT: &str = "Accept";
pub const LBL_CANCEL: &str = "Cancel";
pub const MODAL_TITLE: &str = "New Workflow";
pub const MODAL_ID: &str = "new_workflow_modal";
pub const DROPDOWN_ID: &str = "repeats_dropdown";
pub const LBL_NAME_PROMPT: &str = "Name:";
pub const HINT_NAME_WF: &str = "Workflow";
pub const LBL_EXEC_TYPE: &str = "Execution type:";
pub const LBL_RUN_TIME: &str = "Run time";
pub const LBL_REPEATS_EVERY: &str = "Repeats every";

pub const HDR_NAME: &str = "Name";
pub const HDR_STATE: &str = "State";
pub const HDR_STATUS: &str = "Status";

pub const HDR_START: &str = "Start time";
pub const HDR_ELAPSED: &str = "Elapsed time";
pub const HDR_ACTIONS: &str = "Actions";
pub const LBL_WF_LIST: &str = "Workflow List";
pub const LBL_NEW_WF: &str = "New Workflow";
pub const HEADER_HEIGHT_TASK: f32 = 25.0;
pub const ROW_HEIGHT_TASK: f32 = 30.0;
pub const ROW_ACTION_BTN_WIDTH: f32 = 28.0;
pub const ROW_ACTION_BTN_HEIGHT: f32 = 26.0;
pub const MODAL_BTN_HEIGHT: f32 = 36.0;

pub const NEW_TASK_MODAL_WIDTH: f32 = 460.0;
pub const NEW_TASK_MODAL_HEIGHT: f32 = 360.0;
pub const GRAPH_MODAL_MIN_WIDTH: f32 = 750.0;
pub const GRAPH_MODAL_MIN_HEIGHT: f32 = 600.0;

pub const SALT_WF_SELECTOR: &str = "wf_selector";
pub const SALT_PARENT_SELECTOR: &str = "parent_task_selector";

pub const TXT_FALLBACK_DASH: &str = "—";
pub const TXT_NONE_PARENT: &str = "None (no parent task)";
pub const TXT_NO_WF_SELECTED: &str = "No workflow selected";
pub const TXT_NO_TASKS_GRAPH_WARN: &str = "No tasks to display.";

pub const LBL_SELECT_WF: &str = "Select Workflow:";
pub const LBL_NEW_TASK: &str = "New Task";
pub const LBL_SHOW_GRAPH: &str = "📊 Show Graph";
pub const LBL_TASK_GRAPH_TITLE: &str = "Task Graph";

pub const LBL_NAME: &str = "Name:";
pub const HINT_TASK_NAME: &str = "Task name";
pub const LBL_LOCATION: &str = "Location:";
pub const HINT_LOCATION: &str = "/...";
pub const HOVER_EDIT_TASK: &str = "Edit task";

pub const HDR_START_TIME: &str = "Start Time";

pub const METRIC_CARD_MARGIN: f32 = 15.0;
pub const METRIC_VALUE_SIZE: f32 = 24.0;
pub const QUICK_ACTION_BTN_HEIGHT: f32 = 20.0;
pub const DASHBOARD_TITLE_SIZE: f32 = 18.0;
pub const MGR_BTN_WIDTH: f32 = 100.0;
pub const MGR_BTN_HEIGHT: f32 = 20.0;

pub const DASHBOARD_RIGHT_WIDTH: f32 = 220.0;
pub const DASHBOARD_LAYOUT_GAP: f32 = 8.0;
pub const DASHBOARD_GRID_COLS: usize = 4;
pub const DASHBOARD_GRID_COL_SUB: f32 = 10.0;

pub const CONSOLE_TITLE_SIZE: f32 = 15.0;
pub const CONSOLE_MARGIN: i8 = 8;
pub const CONSOLE_TEXT_SIZE: f32 = 12.0;
pub const SECONDS_IN_MINUTE: i64 = 60;

pub const GRID_ID_RESUMEN: &str = "resumen table";
pub const SALT_CONSOLE_LOG: &str = "console_log";

pub const LBL_QUICK_ACTIONS: &str = "Quick actions";
pub const BTN_CREATE_NEW_WF: &str = "Create New Workflow ";
pub const VIEW_ALL_WORKFLOWS: &str = "View all Workflows";
pub const LBL_DASHBOARD_HEADER: &str = "Workflow Manager - Dashboard";
pub const BTN_MGR_WORKFLOWS: &str = "Manager Workflows";
pub const LBL_DASHBOARD_TITLE: &str = "Dashboard";

pub const METRIC_TOTAL_WFS: &str = "Total Workflows";
pub const METRIC_TOTAL_RUNS: &str = "Total Runs ";
pub const METRIC_COMPLETED_TODAY: &str = "Completed Today";
pub const METRIC_AVG_REPEAT: &str = "Avg. Repeat";

pub const LBL_CONSOLE_LOG: &str = "Console log";
pub const TXT_NO_LOGS: &str = "Sin logs aun";
pub const LBL_AGENTS_STATUS: &str = "Agents Status";

pub const LOGS_MAX_LINES: usize = 200;
pub const SETTINGS_GRID_ID: &str = "settings_grid";
pub const SETTINGS_GRID_COLS: usize = 2;
pub const SETTINGS_GRID_SPACING: [f32; 2] = [16.0, 8.0];
pub const SETTINGS_INPUT_WIDTH: f32 = 220.0;
pub const SETTINGS_SPACE_AFTER_HEADING: f32 = 12.0;
pub const SETTINGS_SPACE_AFTER_GRID: f32 = 16.0;
pub const SETTINGS_SPACE_AFTER_BUTTONS: f32 = 8.0;

pub const LBL_SETTINGS_TITLE: &str = "Settings";
pub const LBL_SETTINGS_LOADING: &str = "Cargando configuración...";

pub const LBL_SETTINGS_ROUND_ROBIN: &str = "Round Robin Time (s)";
pub const LBL_SETTINGS_DB_NAME: &str = "Database Name";
pub const LBL_SETTINGS_IP: &str = "IP Address";
pub const LBL_SETTINGS_PORT_FRONTEND: &str = "Port Frontend";
pub const LBL_SETTINGS_PORT_AGENTS: &str = "Port Agents";
pub const LBL_SETTINGS_PORT_AGENT: &str = "Port Agent";
pub const LBL_SETTINGS_TOLERANCE: &str = "Execution Tolerance (s)";
pub const LBL_SETTINGS_TIMEOUT: &str = "Request Timeout (s)";
pub const HDR_CURRENT_TASK: &str = "Current Task";
pub const HDR_IP_PORT: &str = "IP:Port";
pub const TXT_NO_AGENTS: &str = "No hay agentes registrados";
pub const TXT_NO_TASK: &str = "—";

pub const BTN_SETTINGS_SAVE: &str = "💾  Apply";
pub const BTN_SETTINGS_RESET: &str = "↺  Restore defaults";

pub const MSG_SETTINGS_SAVE_OK: &str = "✔ Configuración guardada correctamente.";
pub const MSG_SETTINGS_INVALID_FIELDS: &str = "Error: verificá que los campos numéricos sean válidos.";
pub const MSG_SETTINGS_LOAD_ERROR: &str = "Error loading config: ";
pub const MSG_SETTINGS_SAVE_ERROR: &str = "Error saving config: ";

pub const PATH_CONFIG: &str = "../src/config.json";
pub const PATH_LOGS: &str = "../backend.log";
pub const PATH_SCRIPTS_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../scripts");

pub const STATUS_WF_EDITED: &str = "Workflow edited successfully.";

pub const IP_ADDRESS: &str = "127.0.0.1";
pub const ROUND_ROBIN_TIME: u64 = 20;

pub const REFRESH_TIME: u64 = 5;

pub const GRAPH_NODE_WIDTH: f32 = 140.0;
pub const GRAPH_NODE_HEIGHT: f32 = 50.0;
pub const GRAPH_SIBLING_GAP: f32 = 24.0;
pub const GRAPH_LEVEL_GAP: f32 = 70.0;
pub const GRAPH_PADDING: f32 = 40.0;

pub const MAX_ATTEMPTS: u8 = 3;
pub const CARD_WIDTH: f32 = 280.0;
pub const CARD_HEIGHT: f32 = 280.0;
pub const WINDOW_MARGIN: f32 = 24.0;
pub const CARD_INNER_MARGIN: f32 = 20.0;


pub const TASKS_POLLING_INTERVAL: u64=2;

