use anyhow::Result;
use clap::Subcommand;
use colored::Colorize;
use rusqlite::Connection;

use crate::models::{print_table, Todo};

#[derive(Subcommand)]
pub enum TodoCmd {
    /// List all todos
    List {
        /// Filter by session ID (prefix)
        #[arg(short, long)]
        session: Option<String>,
        /// Filter by status
        #[arg(short, long)]
        status: Option<String>,
        /// Limit number of results
        #[arg(short, long, default_value = "20")]
        limit: usize,
    },
    /// Show todo detail
    Show {
        /// Session ID (prefix)
        session: String,
        /// Position index
        position: i64,
    },
    /// Update todo status
    Update {
        /// Session ID (prefix)
        session: String,
        /// Position index
        position: i64,
        /// New status (pending/in_progress/completed/cancelled)
        #[arg(short, long)]
        status: Option<String>,
        /// New priority (high/medium/low)
        #[arg(short, long)]
        priority: Option<String>,
    },
    /// Delete a todo
    Delete {
        /// Session ID (prefix)
        session: String,
        /// Position index
        position: i64,
    },
}

pub fn run(conn: &Connection, cmd: TodoCmd) -> Result<()> {
    match cmd {
        TodoCmd::List { session, status, limit } => list_todos(conn, session, status, limit),
        TodoCmd::Show { session, position } => show_todo(conn, &session, position),
        TodoCmd::Update {
            session,
            position,
            status,
            priority,
        } => update_todo(conn, &session, position, status, priority),
        TodoCmd::Delete { session, position } => delete_todo(conn, &session, position),
    }
}

fn list_todos(conn: &Connection, session: Option<String>, status: Option<String>, limit: usize) -> Result<()> {
    let mut conditions = Vec::new();
    let mut params: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();

    if let Some(s) = &session {
        conditions.push("session_id LIKE ?".to_string());
        params.push(Box::new(format!("{}%", s)));
    }
    if let Some(st) = &status {
        conditions.push("status = ?".to_string());
        params.push(Box::new(st.clone()));
    }

    let where_clause = if conditions.is_empty() {
        String::new()
    } else {
        format!(" WHERE {}", conditions.join(" AND "))
    };

    let sql = format!(
        "{}{} ORDER BY position ASC LIMIT {}",
        Todo::SELECT,
        where_clause,
        limit
    );

    let mut stmt = conn.prepare(&sql)?;
    let param_refs: Vec<&dyn rusqlite::types::ToSql> = params.iter().map(|p| p.as_ref()).collect();
    let rows: Vec<Todo> = stmt
        .query_map(param_refs.as_slice(), Todo::from_row)?
        .collect::<Result<Vec<_>, _>>()?;

    let display: Vec<_> = rows.iter().map(|t| t.to_row()).collect();
    print_table(&display);
    Ok(())
}

fn find_todo(conn: &Connection, session_prefix: &str, position: i64) -> Result<Todo> {
    let mut stmt = conn.prepare("SELECT id FROM session WHERE id LIKE ?1 OR id = ?1")?;
    let pattern = format!("{}%", session_prefix);
    let session_ids: Vec<String> = stmt
        .query_map(rusqlite::params![pattern, session_prefix], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?;

    if session_ids.is_empty() {
        anyhow::bail!("Session not found: {}", session_prefix);
    }
    let session_id = &session_ids[0];

    let mut stmt = conn.prepare(&format!(
        "{} WHERE session_id = ?1 AND position = ?2",
        Todo::SELECT
    ))?;
    let todo = stmt.query_row(rusqlite::params![session_id, position], Todo::from_row)?;
    Ok(todo)
}

fn show_todo(conn: &Connection, session: &str, position: i64) -> Result<()> {
    let todo = find_todo(conn, session, position)?;
    todo.print_detail();
    Ok(())
}

fn update_todo(
    conn: &Connection,
    session: &str,
    position: i64,
    status: Option<String>,
    priority: Option<String>,
) -> Result<()> {
    let todo = find_todo(conn, session, position)?;

    if let Some(s) = status {
        conn.execute(
            "UPDATE todo SET status = ?1, time_updated = ?2 WHERE session_id = ?3 AND position = ?4",
            rusqlite::params![s, chrono::Utc::now().timestamp_millis(), todo.session_id, position],
        )?;
        println!("{} Status updated to: {}", "✓".green(), s);
    }
    if let Some(p) = priority {
        conn.execute(
            "UPDATE todo SET priority = ?1, time_updated = ?2 WHERE session_id = ?3 AND position = ?4",
            rusqlite::params![p, chrono::Utc::now().timestamp_millis(), todo.session_id, position],
        )?;
        println!("{} Priority updated to: {}", "✓".green(), p);
    }

    let todo = find_todo(conn, &todo.session_id, position)?;
    todo.print_detail();
    Ok(())
}

fn delete_todo(conn: &Connection, session: &str, position: i64) -> Result<()> {
    let todo = find_todo(conn, session, position)?;

    conn.execute(
        "DELETE FROM todo WHERE session_id = ?1 AND position = ?2",
        rusqlite::params![todo.session_id, position],
    )?;
    println!("{}", "Todo deleted.".green());
    Ok(())
}
