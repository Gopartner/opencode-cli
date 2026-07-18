use anyhow::Result;
use clap::Subcommand;
use colored::Colorize;
use rusqlite::Connection;

use crate::models::{print_table, Message};

#[derive(Subcommand)]
pub enum MessageCmd {
    /// List all messages
    List {
        /// Filter by session ID (prefix)
        #[arg(short, long)]
        session: Option<String>,
        /// Limit number of results
        #[arg(short, long, default_value = "20")]
        limit: usize,
    },
    /// Show message detail by ID
    Show {
        /// Message ID (prefix match)
        id: String,
    },
    /// Delete a message by ID
    Delete {
        /// Message ID (prefix match)
        id: String,
        /// Skip confirmation
        #[arg(short, long)]
        yes: bool,
    },
}

pub fn run(conn: &Connection, cmd: MessageCmd) -> Result<()> {
    match cmd {
        MessageCmd::List { session, limit } => list_messages(conn, session, limit),
        MessageCmd::Show { id } => show_message(conn, &id),
        MessageCmd::Delete { id, yes } => delete_message(conn, &id, yes),
    }
}

fn find_message_id(conn: &Connection, prefix: &str) -> Result<String> {
    let mut stmt = conn.prepare("SELECT id FROM message WHERE id LIKE ?1 OR id = ?1")?;
    let pattern = format!("{}%", prefix);
    let ids: Vec<String> = stmt
        .query_map(rusqlite::params![pattern, prefix], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?;

    if ids.is_empty() {
        anyhow::bail!("Message not found: {}", prefix);
    }
    if ids.len() > 1 {
        println!("{}", format!("Multiple matches for '{}':", prefix).yellow());
        for id in &ids {
            println!("  {}", id);
        }
        anyhow::bail!("Please provide a more specific ID");
    }
    Ok(ids.into_iter().next().unwrap())
}

fn list_messages(conn: &Connection, session: Option<String>, limit: usize) -> Result<()> {
    let (sql, params): (String, Vec<Box<dyn rusqlite::types::ToSql>>) = if let Some(s) = &session {
        let s_id = find_session_prefix(conn, s)?;
        (
            format!("{} WHERE session_id = ?1 ORDER BY time_created DESC LIMIT {}", Message::SELECT, limit),
            vec![Box::new(s_id)],
        )
    } else {
        (
            format!("{} ORDER BY time_created DESC LIMIT {}", Message::SELECT, limit),
            vec![],
        )
    };

    let mut stmt = conn.prepare(&sql)?;
    let param_refs: Vec<&dyn rusqlite::types::ToSql> = params.iter().map(|p| p.as_ref()).collect();
    let rows: Vec<Message> = stmt
        .query_map(param_refs.as_slice(), Message::from_row)?
        .collect::<Result<Vec<_>, _>>()?;

    let display: Vec<_> = rows.iter().map(|m| m.to_row()).collect();
    print_table(&display);
    Ok(())
}

fn find_session_prefix(conn: &Connection, prefix: &str) -> Result<String> {
    let mut stmt = conn.prepare("SELECT id FROM session WHERE id LIKE ?1 OR id = ?1")?;
    let pattern = format!("{}%", prefix);
    let ids: Vec<String> = stmt
        .query_map(rusqlite::params![pattern, prefix], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?;

    if ids.is_empty() {
        anyhow::bail!("Session not found: {}", prefix);
    }
    Ok(ids.into_iter().next().unwrap())
}

fn show_message(conn: &Connection, id: &str) -> Result<()> {
    let full_id = find_message_id(conn, id)?;
    let mut stmt = conn.prepare(&format!("{} WHERE id = ?1", Message::SELECT))?;
    let msg = stmt.query_row(rusqlite::params![full_id], Message::from_row)?;
    msg.print_detail();
    Ok(())
}

fn delete_message(conn: &Connection, id: &str, yes: bool) -> Result<()> {
    let full_id = find_message_id(conn, id)?;
    let mut stmt = conn.prepare(&format!("{} WHERE id = ?1", Message::SELECT))?;
    let msg = stmt.query_row(rusqlite::params![full_id], Message::from_row)?;

    println!("{}", "Message to delete:".yellow().bold());
    println!("  ID:      {}", msg.id);
    println!("  Session: {}", msg.session_id);

    if !yes {
        print!("{} ", "Confirm? (y/N)".red());
        use std::io::{self, Write};
        io::stdout().flush()?;
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        if !input.trim().eq_ignore_ascii_case("y") {
            println!("{}", "Cancelled.".yellow());
            return Ok(());
        }
    }

    conn.execute("DELETE FROM part WHERE message_id = ?1", rusqlite::params![full_id])?;
    conn.execute("DELETE FROM message WHERE id = ?1", rusqlite::params![full_id])?;
    println!("{}", "Message (and parts) deleted.".green());
    Ok(())
}
