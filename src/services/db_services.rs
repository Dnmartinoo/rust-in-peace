use chrono::{DateTime, Utc, Local, TimeZone, Timelike};
use rusqlite::{Connection, Result, params};
use std::path::Path;

use crate::defines::*;
use crate::models::agent::Agent;
use crate::models::definitions::{
    AgentState, FINISHED_SUCCESSFULLY, IDLE, STATE_RUNNING, TASK_EXECUTING, TASK_FINISH_SUCCESSFULLY,
    TASK_FINISHED_ERROR, WORKFLOW_FAILED
};
use crate::models::task::Task;
use crate::models::user::User;
use crate::models::workflow::Workflow;
use crate::models::workflow_execution::WorkflowExecution;
use crate::services::repository::Repository;
use crate::{NotPersisted, Persisted};

#[derive(Clone)]
pub struct DBServices {
    db_name: String,
}

impl DBServices {
    pub fn new(db_name: Option<&str>) -> Self {
        DBServices {
            db_name: db_name.unwrap_or("workflow2.db").to_string(),
        }
    }

    pub fn log(input: String) {
        println!("{}", input);
    }

    pub fn check_db_existence(&self) -> bool {
        Path::new(&self.db_name).exists()
    }

    pub fn init_db(&self) -> Result<()> {
        let bootstrap_password = std::env::var("BOOTSTRAP_ADMIN_PASSWORD")
            .map_err(|_| rusqlite::Error::InvalidParameterName("BOOTSTRAP_ADMIN_PASSWORD is required to initialize a new database".into()))?;
        if bootstrap_password.trim().is_empty() {
            return Err(rusqlite::Error::InvalidParameterName("BOOTSTRAP_ADMIN_PASSWORD must not be empty".into()));
        }
        let conn = Connection::open(&self.db_name)?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS workflow_execution (
                 id               INTEGER PRIMARY KEY,
                 id_workflow      INTEGER,
                 state            INTEGER,
                 time_start       INTEGER,
                 time_stop        INTEGER,
                 execution_result TEXT,
                 create_date      DATE
             )",
            (),
        )?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS task_execution (
                 id               INTEGER PRIMARY KEY,
                 id_task          INTEGER,
                 state            INTEGER,
                 time_start       INTEGER,
                 time_stop        INTEGER,
                 create_date      DATE,
                 parent_task      INTEGER
             )",
            (),
        )?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS workflows (
                 id               INTEGER PRIMARY KEY,
                 state            INTEGER,
                 name             TEXT,
                 execution_time   DATE,
                 last_execution   DATE,
                 repeats_every    DATE,
                 creation_date    DATE,
                 task_root_id     INTEGER,
                 creator_id       INTEGER
             )",
            (),
        )?;

        // Migración best-effort para bases de datos creadas antes de agregar creator_id.
        let _ = conn.execute("ALTER TABLE workflows ADD COLUMN creator_id INTEGER", ());

        conn.execute(
            "CREATE TABLE IF NOT EXISTS tasks (
                 id               INTEGER PRIMARY KEY,
                 id_workflow      INTEGER,
                 name             TEXT,
                 task_filename    TEXT,
                 parent_task      INTEGER,
                 last_execution_state INTEGER
             )",
            (),
        )?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS agents (
                 id                  INTEGER PRIMARY KEY,
                 name                TEXT,
                 state               INTEGER,
                 current_workflow_id INTEGER,
                 current_task_id     INTEGER,
                 task_filename       TEXT,
                 IP                  TEXT,
                 PORT                TEXT
             )",
            (),
        )?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS users (
                    id          INTEGER PRIMARY KEY AUTOINCREMENT,
                    name        TEXT NOT NULL,
                    username    TEXT NOT NULL UNIQUE,
                    password    TEXT NOT NULL,
                    last_login  TEXT,
                    is_admin    INTEGER NOT NULL DEFAULT 0
                    )",
            (),
        )?;

        conn.execute(
            "INSERT INTO users (id, name, username, password, is_admin)
                VALUES (?1, ?2, ?3, ?4, ?5)",
            (0, "root", "root", bootstrap_password, true),

        )?;

        Ok(())
    }
}

impl Repository for DBServices {
    fn create_workflow(&self, w: Workflow<NotPersisted>) -> Result<Workflow<Persisted>> {
        let conn = Connection::open(&self.db_name)?;
        conn.execute(
            "INSERT INTO workflows (name, execution_time, repeats_every, creation_date, task_root_id, creator_id) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![w.name(), w.execution_time(), w.repeats_every(), w.creation_date(), w.task_root_id(), w.creator_id()],
        )?;
        Ok(w.persist(conn.last_insert_rowid()))
    }

    fn get_workflows(&self, creator_id: Option<i64>) -> Result<Vec<Workflow<Persisted>>> {
        let conn = Connection::open(&self.db_name)?;
        let base_query = "SELECT id, state, name, execution_time, repeats_every,
                    creation_date, task_root_id, last_execution, creator_id
             FROM workflows";

        let row_to_workflow = |row: &rusqlite::Row| {
            let id: i64 = row.get(WF_COL_ID)?;
            let name: Option<String> = row.get(WF_COL_NAME)?;
            let execution_time: Option<i64> = row.get(WF_COL_EXEC_TIME)?;
            let repeats_every: Option<i64> = row.get(WF_COL_REPEATS)?;
            let creation_date: Option<i64> = row.get(WF_COL_CREATION_DATE)?;
            let task_root_id: Option<i64> = row.get(WF_COL_ROOT_TASK)?;
            let last_execution: Option<i64> = row.get(WF_COL_LAST_EXEC)?;
            let creator_id: Option<i64> = row.get(WF_COL_CREATOR_ID)?;

            Ok(Workflow::new(
                name,
                execution_time,
                repeats_every,
                creation_date,
                task_root_id,
                last_execution,
                creator_id,
            )
            .persist(id))
        };

        let workflows = match creator_id {
            Some(creator_id) => {
                let mut query =
                    conn.prepare(&format!("{} WHERE creator_id = ?1", base_query))?;
                query
                    .query_map(params![creator_id], row_to_workflow)?
                    .collect::<Result<Vec<_>>>()?
            }
            None => {
                let mut query = conn.prepare(base_query)?;
                query
                    .query_map([], row_to_workflow)?
                    .collect::<Result<Vec<_>>>()?
            }
        };
        Ok(workflows)
    }

    fn get_one_workflow(&self, id: i64) -> Result<Workflow<Persisted>> {
        let conn = Connection::open(&self.db_name)?;
        let mut query = conn.prepare(
            "SELECT id, state, name, execution_time, repeats_every, creation_date, task_root_id, last_execution, creator_id
             FROM workflows WHERE id = ?1",
        )?;
        let workflow = query.query_row(params![id], |row| {
            let id: i64 = row.get(WF_COL_ID)?;
            let name: Option<String> = row.get(WF_COL_NAME)?;
            let execution_time: Option<i64> = row.get(WF_COL_EXEC_TIME)?;
            let repeats_every: Option<i64> = row.get(WF_COL_REPEATS)?;
            let creation_date: Option<i64> = row.get(WF_COL_CREATION_DATE)?;
            let task_root_id: Option<i64> = row.get(WF_COL_ROOT_TASK)?;
            let last_execution: Option<i64> = row.get(WF_COL_LAST_EXEC)?;
            let creator_id: Option<i64> = row.get(WF_COL_CREATOR_ID)?;
            Ok(Workflow::new(
                name,
                execution_time,
                repeats_every,
                creation_date,
                task_root_id,
                last_execution,
                creator_id,
            )
            .persist(id))
        })?;
        Ok(workflow)
    }

    fn update_workflow_state(&self, w: Workflow<Persisted>, new_state: i32) -> Result<()> {
        let conn = Connection::open(&self.db_name)?;
        let rows = conn.execute(
            "UPDATE workflows SET state = ?1 WHERE id = ?2",
            params![new_state, w.id()],
        )?;
        if rows == 0 {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        Ok(())
    }

    fn delete_workflow(&self, workflow_id: i64) -> Result<()> {
        let mut conn = Connection::open(&self.db_name)?;
        let tx = conn.transaction()?;

        tx.execute(
            "DELETE FROM tasks WHERE id_workflow = ?1",   // <-- acá, explícito
            params![workflow_id],
        )?;

        let rows = tx.execute(
            "DELETE FROM workflows WHERE id = ?1",
        params![workflow_id],
        )?;

        if rows == 0 {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }

        tx.commit()?;
        Ok(())
}
    fn create_task(&self, t: Task<NotPersisted>) -> Result<Task<Persisted>> {
        let conn = Connection::open(&self.db_name)?;
        conn.execute(
            "INSERT INTO tasks (id_workflow, name, task_filename, parent_task) VALUES (?1, ?2, ?3, ?4)",
            params![t.id_workflow(), t.name(), t.task_filename(), t.parent_task()],
        )?;
        Ok(t.persist(conn.last_insert_rowid()))
    }

fn get_all_tasks(&self, id_workflow: i64) -> Result<Vec<Task<Persisted>>> {
        let conn = Connection::open(&self.db_name)?;
        let mut query = conn.prepare(
            "SELECT id, id_workflow, name, task_filename, parent_task, last_execution_state
             FROM tasks
             WHERE id_workflow = ?1",
        )?;

        let tasks = query
            .query_map(params![id_workflow], |row| {
                let id: i64 = row.get(TASK_COL_ID)?;
                let id_workflow: Option<i64> = row.get(TASK_COL_ID_WORKFLOW)?;
                let name: Option<String> = row.get(TASK_COL_NAME)?;
                let task_filename: Option<String> = row.get(TASK_COL_FILENAME)?;
                let parent_task: Option<i64> = row.get(TASK_COL_PARENT_TASK)?;
                let last_execution_state: Option<i64> = row.get(TASK_COL_EXECUTION_STATE)?;

                Ok(Task::new(id_workflow, name, task_filename, parent_task)
                    .persist(id)
                    .with_execution_state(last_execution_state))
            })?
            .collect::<Result<Vec<_>>>()?;
            
        Ok(tasks)
    }

    fn get_next_workflows(&self) -> Result<Vec<Workflow<Persisted>>> {
        let conn = Connection::open(&self.db_name)?;

        let now = Local::now();
        let current_seconds = (now.hour() * 3600) + (now.minute() * 60) + now.second();

        let mut min_window = current_seconds as i64 - 300;
        if min_window < 0 {
            min_window = 0;
        }

        let start_of_day = chrono::Local
            .from_local_datetime(&now.naive_local().date().and_hms_opt(0, 0, 0).unwrap())
            .unwrap()
            .timestamp();
        
        let mut stmt = conn.prepare(
            "SELECT w.id, w.name, w.execution_time, w.repeats_every, w.creation_date, w.task_root_id, w.last_execution, w.creator_id
             FROM workflows w
             WHERE (
                 (w.execution_time BETWEEN ?1 AND ?2
                  AND (w.last_execution IS NULL OR w.last_execution < ?3))
                 
                 OR
                 
                 (w.last_execution IS NOT NULL
                  AND w.repeats_every IS NOT NULL
                  AND (w.last_execution + w.repeats_every) BETWEEN (unixepoch('now') - 300) AND unixepoch('now'))
             )
             AND w.id NOT IN (SELECT id_workflow FROM workflow_execution)
             ORDER BY w.creation_date DESC;"
        )?;

        let workflows = stmt
            .query_map(params![min_window, current_seconds as i64, start_of_day], |row| {
                let id: i64 = row.get(WF_NEXT_COL_ID)?;
                let name: Option<String> = row.get(WF_NEXT_COL_NAME)?;
                let execution_time: Option<i64> = row.get(WF_NEXT_COL_EXEC_TIME)?;
                let repeats_every: Option<i64> = row.get(WF_NEXT_COL_REPEATS)?;
                let creation_date: Option<i64> = row.get(WF_NEXT_COL_CREATION_DATE)?;
                let task_root_id: Option<i64> = row.get(WF_NEXT_COL_ROOT_TASK)?;
                let last_execution: Option<i64> = row.get(WF_NEXT_COL_LAST_EXEC)?;
                let creator_id: Option<i64> = row.get(WF_NEXT_COL_CREATOR_ID)?;
                Ok(Workflow::new(
                    name,
                    execution_time,
                    repeats_every,
                    creation_date,
                    task_root_id,
                    last_execution,
                    creator_id,
                )
                .persist(id))
            })?
            .collect::<Result<Vec<_>>>()?;
        Ok(workflows)
    }

    fn set_task_as_finished_succesfully(&self, task_id: i64) -> Result<()> {
        let conn = Connection::open(&self.db_name)?;
        let rows = conn.execute(
            "UPDATE task_execution SET state = ?1 WHERE id_task = ?2",
            params![TASK_FINISH_SUCCESSFULLY, task_id],
        )?;
        if rows == 0 {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        conn.execute(
            "UPDATE tasks SET last_execution_state = ?1 WHERE id = ?2",
            params![TASK_FINISH_SUCCESSFULLY, task_id],
        )?;
        Ok(())
    }

    fn set_task_as_error(&self, task_id: i64) -> Result<()> {
        let conn = Connection::open(&self.db_name)?;
        let rows = conn.execute(
            "UPDATE task_execution SET state = ?1 WHERE id_task = ?2",
            params![TASK_FINISHED_ERROR, task_id],
        )?;
        if rows == 0 {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        conn.execute(
            "UPDATE tasks SET last_execution_state = ?1 WHERE id = ?2",
            params![TASK_FINISHED_ERROR, task_id],
        )?;
        Ok(())
    }

    fn set_workflow_execution_as_failed(&self, id_workflow: i64, execution_result: Option<String>) -> Result<()> {
        let conn = Connection::open(&self.db_name)?;
        let rows = conn.execute(
            "UPDATE workflow_execution SET state = ?1, time_stop = ?2, execution_result = ?3 WHERE id_workflow = ?4",
            params![WORKFLOW_FAILED, Utc::now().timestamp(), execution_result, id_workflow],
        )?;
        if rows == 0 {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        Ok(())
    }

    fn get_all_finished_tasks(&self) -> Result<Vec<Task<Persisted>>> {
        let conn = Connection::open(&self.db_name)?;
        let mut query = conn.prepare(
            "SELECT t.id, t.id_workflow, t.name, t.task_filename, t.parent_task
             FROM tasks t
             INNER JOIN task_execution te ON te.id_task = t.id
             WHERE te.state = ?1",
        )?;
        let tasks = query
            .query_map(params![TASK_FINISH_SUCCESSFULLY], |row| {
                let id: i64 = row.get(TASK_COL_ID)?;
                let id_workflow: Option<i64> = row.get(TASK_COL_ID_WORKFLOW)?;
                let name: Option<String> = row.get(TASK_COL_NAME)?;
                let task_filename: Option<String> = row.get(TASK_COL_FILENAME)?;
                let parent_task: Option<i64> = row.get(TASK_COL_PARENT_TASK)?;
                Ok(Task::new(id_workflow, name, task_filename, parent_task).persist(id))
            })?
            .collect::<Result<Vec<_>>>()?;
        Ok(tasks)
    }

    fn get_all_pointing_tasks(&self, task: &Task<Persisted>) -> Result<Vec<Task<Persisted>>> {
        let conn = Connection::open(&self.db_name)?;
        let mut query = conn.prepare(
            "SELECT id, id_workflow, name, task_filename, parent_task
             FROM tasks
             WHERE parent_task = ?1
             AND id NOT IN (SELECT id_task FROM task_execution)",
        )?;
        let tasks = query
            .query_map(params![task.id()], |row| {
                let id: i64 = row.get(TASK_COL_ID)?;
                let id_workflow: Option<i64> = row.get(TASK_COL_ID_WORKFLOW)?;
                let name: Option<String> = row.get(TASK_COL_NAME)?;
                let task_filename: Option<String> = row.get(TASK_COL_FILENAME)?;
                let parent_task: Option<i64> = row.get(TASK_COL_PARENT_TASK)?;
                Ok(Task::new(id_workflow, name, task_filename, parent_task).persist(id))
            })?
            .collect::<Result<Vec<_>>>()?;
        Ok(tasks)
    }

    fn get_all_available_agents(&self) -> Result<Vec<i64>> {
        let conn = Connection::open(&self.db_name)?;
        let mut query = conn.prepare("SELECT id FROM agents WHERE state = ?1 OR state = ?2")?;
        let agents = query
            .query_map(params![IDLE, FINISHED_SUCCESSFULLY], |row| {
                let id: i64 = row.get(AGENT_COL_ID)?;
                Ok(id)
            })?
            .collect::<Result<Vec<_>>>()?;
        Ok(agents)
    }

    fn get_all_agents(&self) -> Result<Vec<i64>> {
        let conn = Connection::open(&self.db_name)?;
        let mut query = conn.prepare("SELECT id FROM agents")?;
        let agents = query
            .query_map(params![], |row| {
                let id: i64 = row.get(AGENT_COL_ID)?;
                Ok(id)
            })?
            .collect::<Result<Vec<_>>>()?;
        Ok(agents)
    }

    fn get_task(&self, id: i64) -> Result<Task<Persisted>> {
        let conn = Connection::open(&self.db_name)?;
        let mut query = conn.prepare(
            "SELECT id, id_workflow, name, task_filename, parent_task
            FROM tasks WHERE id = ?1",
        )?;
        let task = query.query_row(params![id], |row| {
            let id: i64 = row.get(TASK_COL_ID)?;
            let id_workflow: Option<i64> = row.get(TASK_COL_ID_WORKFLOW)?;
            let name: Option<String> = row.get(TASK_COL_NAME)?;
            let task_filename: Option<String> = row.get(TASK_COL_FILENAME)?;
            let parent_task: Option<i64> = row.get(TASK_COL_PARENT_TASK)?;
            Ok(Task::new(id_workflow, name, task_filename, parent_task).persist(id))
        })?;
        Ok(task)
    }

    fn get_workflow_root_tasks(&self, workflow_id: i64) -> Result<Vec<Task<Persisted>>> {
        let conn = Connection::open(&self.db_name)?;
        let mut stmt = conn.prepare(
            "SELECT id, id_workflow, name, task_filename, parent_task
            FROM tasks 
            WHERE id_workflow = ?1 AND parent_task IS NULL"
        )?;

        let task_iter = stmt.query_map(params![workflow_id], |row| {
            let id: i64 = row.get(TASK_COL_ID)?;
            let id_workflow: Option<i64> = row.get(TASK_COL_ID_WORKFLOW)?;
            let name: Option<String> = row.get(TASK_COL_NAME)?;
            let task_filename: Option<String> = row.get(TASK_COL_FILENAME)?;
            let parent_task: Option<i64> = row.get(TASK_COL_PARENT_TASK)?;
            Ok(Task::new(id_workflow, name, task_filename, parent_task).persist(id))
        })?;

        let mut tasks = Vec::new();
        for task in task_iter {
            tasks.push(task?);
        }

        Ok(tasks)
    }

    fn is_workflow_completed(&self, workflow_id: i64) -> Result<bool> {
        let conn = Connection::open(&self.db_name)?; 
        
        let mut stmt = conn.prepare(
            "SELECT COUNT(*) FROM tasks 
            INNER JOIN task_execution ON tasks.id = task_execution.id_task 
            WHERE tasks.id_workflow = ?1"
        )?;

        let count: i64 = stmt.query_row(params![workflow_id], |row| row.get(0))?;

        Ok(count <= 1) 
    }

    fn set_task_as_running(&self, id: i64) -> Result<()> {
        let conn = Connection::open(&self.db_name)?;
        conn.execute(
            "INSERT INTO task_execution (id_task, state, time_start, create_date, parent_task) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, TASK_EXECUTING, Utc::now().timestamp(), Utc::now().timestamp(), NO_PARENT_TASK_ID],
        )?;
        conn.execute(
            "UPDATE tasks SET last_execution_state = ?1 WHERE id = ?2",
            params![TASK_EXECUTING, id],
        )?;
        Ok(())
    }

    fn set_agent_as_running(&self, agent_id: i64, task_id: i64, id_workflow: Option<i64>) -> Result<()> {
        let conn = Connection::open(&self.db_name)?;
        conn.execute(
            "UPDATE agents SET state = ?1, current_task_id = ?2, current_workflow_id = ?3 WHERE id = ?4",
            params![AgentState::RunningATask as i64, task_id, id_workflow, agent_id],
        )?;
        Ok(())
    }

    fn set_agent_as_idle(&self, agent_id: i64) -> Result<()> {
        let conn = Connection::open(&self.db_name)?;
        conn.execute(
            "UPDATE agents 
             SET state = ?1, current_task_id = NULL, current_workflow_id = NULL 
             WHERE id = ?2",
            params![AgentState::Idle as i64, agent_id],
        )?;
        Ok(())
    }

    fn set_workflow_status_as_running(&self, w: Workflow<Persisted>) -> Result<WorkflowExecution> {
        let conn = Connection::open(&self.db_name)?;
        let now = Utc::now();
        conn.execute(
            "INSERT INTO workflow_execution (id_workflow, state, time_start, create_date) VALUES (?1, ?2, ?3, ?4)",
            params![w.id(), STATE_RUNNING, now.timestamp(), now.timestamp()],
        )?;
        Ok(WorkflowExecution::new(
            conn.last_insert_rowid(),
            w.id(),
            STATE_RUNNING,
            now,
            None,
            None,
            now,
            w.task_root_id(),
        ))
    }

    fn update_workflow_execution_time(&self, id_workflow: i64) -> Result<()> {
        let conn = Connection::open(&self.db_name)?;
        conn.execute(
            "UPDATE workflows SET last_execution = ?1 WHERE id = ?2",
            params![Utc::now().timestamp(), id_workflow],
        )?;
        Ok(())
    }

    fn delete_task_execution(&self, task_id: i64) -> Result<()> {
        let conn = Connection::open(&self.db_name)?;
        let rows = conn.execute(
            "DELETE FROM task_execution WHERE id_task = ?1",
            params![task_id],
        )?;
        if rows == 0 {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        Ok(())
    }

    fn delete_workflow_execution(&self, workflow_id: i64) -> Result<()> {
        let conn = Connection::open(&self.db_name)?;
        conn.execute(
            "DELETE FROM workflow_execution WHERE id_workflow = ?1",
            params![workflow_id],
        )?;
        Ok(())
    }

    fn get_agent(&self, id: i64) -> Result<Agent<Persisted>> {
        let conn = Connection::open(&self.db_name)?;
        let mut query = conn.prepare("SELECT * FROM agents WHERE id = ?1")?;
        let agent = query.query_row(params![id], |row| {
            let id: i64 = row.get(AGENT_COL_ID)?;
            let name: Option<String> = row.get(AGENT_COL_NAME)?;
            let state: i64 = row.get(AGENT_COL_STATE)?;
            let current_workflow_id: Option<i64> = row.get(AGENT_COL_CURRENT_WORKFLOW_ID)?;
            let current_task_id: Option<i64> = row.get(AGENT_COL_CURRENT_TASK_ID)?;
            let ip: Option<String> = row.get(AGENT_COL_IP)?;
            let port: Option<String> = row.get(AGENT_COL_PORT)?;
            let agent_state = AgentState::try_from(state).unwrap_or(AgentState::Idle);
            Ok(Agent::new(name, agent_state, current_workflow_id, current_task_id, None, ip, port).persist(id))
        })?;
        Ok(agent)
    }

    fn get_agent_by_task(&self, task_id: i64) -> Result<Agent<Persisted>> {
        let conn = Connection::open(&self.db_name)?;
        let mut query = conn.prepare("SELECT id, name, IP, PORT FROM agents WHERE current_task_id = ?1")?;
        let agent = query.query_row(params![task_id], |row| {
            let id: i64 = row.get(AGENT_COL_ID)?;
            let name: Option<String> = row.get(AGENT_COL_NAME)?;
            let ip: Option<String> = row.get(AGENT_COL_IP)?;
            let port: Option<String> = row.get(AGENT_COL_PORT)?;
            Ok(Agent::new(name, AgentState::Idle, None, None, None, ip, port).persist(id))
        })?;
        Ok(agent)
    }

    fn update_agent_state(&self, agent_id: i64, state: i32) -> Result<()> {
        let conn = Connection::open(&self.db_name)?;
        conn.execute(
            "UPDATE agents SET state = ?1 WHERE id = ?2",
            params![state, agent_id],
        )?;
        Ok(())
    }

    fn create_agent(&self, agt: Agent<NotPersisted>) -> Result<Agent<Persisted>> {
        let conn = Connection::open(&self.db_name)?;
        conn.execute(
            "INSERT INTO agents (name, state, IP, PORT) VALUES (?1, ?2, ?3, ?4)",
            params![agt.name(), agt.agent_state() as i64, agt.ip(), agt.port()],
        )?;
        Ok(agt.persist(conn.last_insert_rowid()))
    }

    fn delete_all_agents(&self) -> Result<()> {
        let conn = Connection::open(&self.db_name)?;
        conn.execute("DELETE FROM agents", ())?;
        Ok(())
    }

    fn get_all_workflow_executions(&self) -> Result<Vec<WorkflowExecution>> {
        let conn = Connection::open(&self.db_name)?;
        let mut query = conn.prepare(
            "SELECT id, id_workflow, state, time_start, time_stop, execution_result, create_date
             FROM workflow_execution",
        )?;
        let executions = query
            .query_map([], |row| {
                let id: i64 = row.get(COL_EXEC_ID)?;
                let id_workflow: i64 = row.get(COL_EXEC_WORKFLOW_ID)?;
                let state: i64 = row.get(COL_EXEC_STATE)?;
                let time_start: i64 = row.get(COL_EXEC_TIME_START)?;
                let time_stop: Option<i64> = row.get(COL_EXEC_TIME_STOP)?;
                let execution_result: Option<String> = row.get(COL_EXEC_RESULT)?;
                let create_date: i64 = row.get(COL_EXEC_CREATE_DATE)?;
                let time_start = DateTime::from_timestamp(time_start, 0).unwrap_or_else(Utc::now);
                let time_stop = time_stop.and_then(|t| DateTime::from_timestamp(t, 0));
                let create_date = DateTime::from_timestamp(create_date, 0).unwrap_or_else(Utc::now);
                Ok(WorkflowExecution::new(
                    id, id_workflow, state, time_start, time_stop,
                    execution_result, create_date, None,
                ))
            })?
            .collect::<Result<Vec<_>>>()?;
        Ok(executions)
    }

    fn set_workflow_root_task(&self, workflow_id: i64, task_id: i64) -> Result<()> {
        let conn = Connection::open(&self.db_name)?;
        let rows = conn.execute(
            "UPDATE workflows SET task_root_id = ?1 WHERE id = ?2",
            params![task_id, workflow_id],
        )?;
        if rows == 0 {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        Ok(())
    }

    fn set_register_user(&self, name: Option<String>, username: Option<String>, password: Option<String>, is_admin: bool) -> Result<()> {
        let conn = Connection::open(&self.db_name)?;
        conn.execute(
            "INSERT INTO users (name, username, password, is_admin) VALUES (?1, ?2, ?3, ?4)",
            params![name, username, password, is_admin as i64],
        )?;
        Ok(())
    }

    fn get_user_login(&self, username: Option<String>, password: Option<String>) -> Result<User> {
        let conn = Connection::open(&self.db_name)?;
        let mut query = conn.prepare(
            "SELECT id, name, username, password, last_login, is_admin
             FROM users WHERE username = ?1 AND password = ?2",
        )?;
        let user = query.query_row(params![username, password], |row| {
            let id: i64 = row.get(USERS_COL_ID)?;
            let name: Option<String> = row.get(USERS_COL_NAME)?;
            let username: Option<String> = row.get(USERS_COL_USERNAME)?;
            let password: Option<String> = row.get(USERS_COL_PASSWORD)?;
            let last_login: Option<String> = row.get(USERS_COL_LAST_LOGIN)?;
            let is_admin: Option<bool> = row.get(USERS_COL_ADMIN)?;
            Ok(User::new(id, name, username, password, last_login, is_admin))
        })?;

        conn.execute(
            "UPDATE users SET last_login = ?1 WHERE id = ?2",
            params![Utc::now().to_rfc3339(), user.id()],
        )?;

        Ok(user)
    }


    fn get_all_users(&self) -> Result<Vec<User>> {
        let conn = Connection::open(&self.db_name)?;
        let mut query = conn.prepare(
            "SELECT id, name, username, password, last_login, is_admin
             FROM users",
        )?;
        let users = query
            .query_map([], |row| {
                let id: i64 = row.get(USERS_COL_ID)?;
                let name: Option<String> = row.get(USERS_COL_NAME)?;
                let username: Option<String> = row.get(USERS_COL_USERNAME)?;
                let password: Option<String> = row.get(USERS_COL_PASSWORD)?;
                let last_login: Option<String> = row.get(USERS_COL_LAST_LOGIN)?;
                let is_admin: Option<bool> = row.get(USERS_COL_ADMIN)?;
                Ok(User::new(id, name, username, password, last_login, is_admin))
            })?
            .collect::<Result<Vec<_>>>()?;
        Ok(users)
    }

fn edit_user(&self, user_id: i64, name: Option<String>, password: Option<String>, is_admin: bool) -> Result<()> {
    let conn = Connection::open(&self.db_name)?;
    let rows = match password {
        Some(pw) => conn.execute(
            "UPDATE users SET name = ?1, password = ?2, is_admin = ?3 WHERE id = ?4",
            params![name, pw, is_admin as i64, user_id],
        )?,
        None => conn.execute(
            "UPDATE users SET name = ?1, is_admin = ?2 WHERE id = ?3",
            params![name, is_admin as i64, user_id],
        )?,
    };
    if rows == 0 {
        return Err(rusqlite::Error::QueryReturnedNoRows);
    }
    Ok(())
}

    fn edit_task(&self, task_id: i64, id_workflow: Option<i64>, name: Option<String>, task_filename: Option<String>, parent_task: Option<i64>) -> Result<()> {
        let conn = Connection::open(&self.db_name)?;
        let rows = conn.execute(
            "UPDATE tasks SET id_workflow = ?1, name = ?2, task_filename = ?3, parent_task = ?4 WHERE id = ?5",
            params![id_workflow, name, task_filename, parent_task, task_id],
        )?;
        if rows == 0 {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        Ok(())
    }

    fn edit_workflow(&self, workflow_id: i64, name: Option<String>, execution_time: Option<i64>, repeats_every: Option<i64>, task_root_id: Option<i64>) -> Result<()> {
        let conn = Connection::open(&self.db_name)?;
        let rows = conn.execute(
            "UPDATE workflows SET name = ?1, execution_time = ?2, repeats_every = ?3, task_root_id = ?4 WHERE id = ?5",
            params![name, execution_time, repeats_every, task_root_id, workflow_id],
        )?;
        if rows == 0 {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        Ok(())
    }

    fn delete_task(&self, task_id: i64) -> Result<()> {
        let conn = Connection::open(&self.db_name)?;
        let rows = conn.execute("DELETE FROM tasks WHERE id = ?1", params![task_id])?;
        if rows == 0 {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        Ok(())
    }

    fn delete_user(&self, user_id: i64) -> Result<()> {
        let conn = Connection::open(&self.db_name)?;
        let rows = conn.execute("DELETE FROM users WHERE id = ?1", params![user_id])?;
        if rows == 0 {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        Ok(())
    }
}