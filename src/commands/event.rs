use anyhow::Result;
use clap::Subcommand;
use colored::Colorize;
use rusqlite::Connection;

use crate::models::{print_table, Event};

#[derive(Subcommand)]
pub enum EventCmd {
    /// List all events
    List {
        /// Filter by type
        #[arg(short, long)]
        r#type: Option<String>,
        /// Filter by aggregate ID (prefix)
        #[arg(short, long)]
        aggregate: Option<String>,
        /// Limit number of results
        #[arg(short, long, default_value = "20")]
        limit: usize,
    },
    /// Show event detail by ID
    Show {
        /// Event ID (prefix match)
        id: String,
    },
}

pub fn run(conn: &Connection, cmd: EventCmd) -> Result<()> {
    match cmd {
        EventCmd::List { r#type, aggregate, limit } => list_events(conn, r#type, aggregate, limit),
        EventCmd::Show { id } => show_event(conn, &id),
    }
}

fn find_event_id(conn: &Connection, prefix: &str) -> Result<String> {
    let mut stmt = conn.prepare("SELECT id FROM event WHERE id LIKE ?1 OR id = ?1")?;
    let pattern = format!("{}%", prefix);
    let ids: Vec<String> = stmt
        .query_map(rusqlite::params![pattern, prefix], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?;

    if ids.is_empty() {
        anyhow::bail!("Event not found: {}", prefix);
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

fn list_events(
    conn: &Connection,
    r#type: Option<String>,
    aggregate: Option<String>,
    limit: usize,
) -> Result<()> {
    let mut conditions = Vec::new();
    let mut params: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();

    if let Some(t) = &r#type {
        conditions.push("type LIKE ?".to_string());
        params.push(Box::new(format!("%{}%", t)));
    }
    if let Some(a) = &aggregate {
        conditions.push("aggregate_id LIKE ?".to_string());
        params.push(Box::new(format!("{}%", a)));
    }

    let where_clause = if conditions.is_empty() {
        String::new()
    } else {
        format!(" WHERE {}", conditions.join(" AND "))
    };

    let sql = format!(
        "{}{} ORDER BY seq DESC LIMIT {}",
        Event::SELECT,
        where_clause,
        limit
    );

    let mut stmt = conn.prepare(&sql)?;
    let param_refs: Vec<&dyn rusqlite::types::ToSql> = params.iter().map(|p| p.as_ref()).collect();
    let rows: Vec<Event> = stmt
        .query_map(param_refs.as_slice(), Event::from_row)?
        .collect::<Result<Vec<_>, _>>()?;

    let display: Vec<_> = rows.iter().map(|e| e.to_row()).collect();
    print_table(&display);
    Ok(())
}

fn show_event(conn: &Connection, id: &str) -> Result<()> {
    let full_id = find_event_id(conn, id)?;
    let mut stmt = conn.prepare(&format!("{} WHERE id = ?1", Event::SELECT))?;
    let event = stmt.query_row(rusqlite::params![full_id], Event::from_row)?;
    event.print_detail();
    Ok(())
}
