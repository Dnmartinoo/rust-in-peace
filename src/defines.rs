// Main

// DBServices

pub const NO_PARENT_TASK_ID: i64 = -1;

pub const WF_COL_ID: usize = 0;
pub const WF_COL_NAME: usize = 2;
pub const WF_COL_EXEC_TIME: usize = 3;
pub const WF_COL_REPEATS: usize = 4;
pub const WF_COL_CREATION_DATE: usize = 5;
pub const WF_COL_ROOT_TASK: usize = 6;
pub const WF_COL_LAST_EXEC: usize = 7;
pub const WF_COL_CREATOR_ID: usize = 8;
pub const WF_COL_EXECUTION_STATE: usize = 9;
pub const WF_COL_START_TIME: usize = 10;
pub const WF_COL_ELAPSED_TIME: usize = 11;

pub const WF_NEXT_COL_ID: usize = 0;
pub const WF_NEXT_COL_NAME: usize = 1;
pub const WF_NEXT_COL_EXEC_TIME: usize = 2;
pub const WF_NEXT_COL_REPEATS: usize = 3;
pub const WF_NEXT_COL_CREATION_DATE: usize = 4;
pub const WF_NEXT_COL_ROOT_TASK: usize = 5;
pub const WF_NEXT_COL_LAST_EXEC: usize = 6;
pub const WF_NEXT_COL_CREATOR_ID: usize = 7;

pub const COL_EXEC_ID: usize = 0;
pub const COL_EXEC_WORKFLOW_ID: usize = 1;
pub const COL_EXEC_STATE: usize = 2;
pub const COL_EXEC_TIME_START: usize = 3;
pub const COL_EXEC_TIME_STOP: usize = 4;
pub const COL_EXEC_RESULT: usize = 5;
pub const COL_EXEC_CREATE_DATE: usize = 6;

pub const TASK_COL_ID: usize = 0;
pub const TASK_COL_ID_WORKFLOW: usize = 1;
pub const TASK_COL_NAME: usize = 2;
pub const TASK_COL_FILENAME: usize = 3;
pub const TASK_COL_PARENT_TASK: usize = 4;
pub const TASK_COL_EXECUTION_STATE: usize = 5;

pub const AGENT_COL_ID: usize = 0;
pub const AGENT_COL_NAME: usize = 1;
pub const AGENT_COL_STATE: usize = 2;
pub const AGENT_COL_CURRENT_WORKFLOW_ID: usize = 3;
pub const AGENT_COL_CURRENT_TASK_ID: usize = 4;
pub const AGENT_COL_IP: usize = 6;
pub const AGENT_COL_PORT: usize = 7;

pub const USERS_COL_ID: usize = 0;
pub const USERS_COL_NAME: usize = 1;
pub const USERS_COL_USERNAME: usize = 2;
pub const USERS_COL_PASSWORD: usize = 3;
pub const USERS_COL_LAST_LOGIN: usize = 4;
pub const USERS_COL_ADMIN: usize = 5;

// Handlers

pub const START: i32 = 1;
pub const STOP: i32 = 2;
pub const PAUSE: i32 = 3;

// Agents

pub const RESPONSE_OK: i32 = 0;

pub const REQUEST_TIMEOUT: u64 = 10;
