use anyhow::Result;
use clap::Subcommand;
use colored::Colorize;
use rusqlite::Connection;

use crate::models::{print_table, Part};

#[derive(Subcommand)]
pub enum PartCmd {
    /// List all parts
    List {
        /// Filter by session ID (prefix)
        #[arg(short, long)]
        session: Option<String>,
        /// Filter by message ID (prefix)
        #[arg(short, long)]
        message: Option<String>,
        /// Limit number of results
        #[arg(short, long, default_value = "20")]
        limit: usize,
    },
    /// Show part detail by ID
    Show {
        /// Part ID (prefix match)
        id: String,
    },
    /// Delete a part by ID
    Delete {
        /// Part ID (prefix match)
        id: String,
        /// Skip confirmation
        #[arg(short, long)]
        yes: bool,
    },
}

pub fn run(conn: &Connection, cmd: PartCmd) -> Result<()> {
    match cmd {
        PartCmd::List { session, message, limit } => list_parts(conn, session, message, limit),
        PartCmd::Show { id } => show_part(conn, &id),
        PartCmd::Delete { id, yes } => delete_part(conn, &id, yes),
    }
}

fn find_part_id(conn: &Connection, prefix: &str) -> Result<String> {
    let mut stmt = conn.prepare("SELECT id FROM part WHERE id LIKE ?1 OR id = ?1")?;
    let pattern = format!("{}%", prefix);
    let ids: Vec<String> = stmt
        .query_map(rusqlite::params![pattern, prefix], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?;

    if ids.is_empty() {
        anyhow::bail!("Part not found: {}", prefix);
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

fn list_parts(
    conn: &Connection,
    session: Option<String>,
    message: Option<String>,
    limit: usize,
) -> Result<()> {
    let mut conditions = Vec::new();
    let mut params: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();

    if let Some(s) = &session {
        conditions.push("session_id = ?".to_string());
        params.push(Box::new(s.clone()));
    }
    if let Some(m) = &message {
        conditions.push("message_id = ?".to_string());
        params.push(Box::new(m.clone()));
    }

    let where_clause = if conditions.is_empty() {
        String::new()
    } else {
        format!(" WHERE {}", conditions.join(" AND "))
    };

    let sql = format!(
        "{}{} ORDER BY time_created DESC LIMIT {}",
        Part::SELECT,
        where_clause,
        limit
    );

    let mut stmt = conn.prepare(&sql)?;
    let param_refs: Vec<&dyn rusqlite::types::ToSql> = params.iter().map(|p| p.as_ref()).collect();
    let rows: Vec<Part> = stmt
        .query_map(param_refs.as_slice(), Part::from_row)?
        .collect::<Result<Vec<_>, _>>()?;

    let display: Vec<_> = rows.iter().map(|p| p.to_row()).collect();
    print_table(&display);
    Ok(())
}

fn show_part(conn: &Connection, id: &str) -> Result<()> {
    let full_id = find_part_id(conn, id)?;
    let mut stmt = conn.prepare(&format!("{} WHERE id = ?1", Part::SELECT))?;
    let part = stmt.query_row(rusqlite::params![full_id], Part::from_row)?;
    part.print_detail();
    Ok(())
}

fn delete_part(conn: &Connection, id: &str, yes: bool) -> Result<()> {
    let full_id = find_part_id(conn, id)?;
    let mut stmt = conn.prepare(&format!("{} WHERE id = ?1", Part::SELECT))?;
    let part = stmt.query_row(rusqlite::params![full_id], Part::from_row)?;

    println!("{}", "Part to delete:".yellow().bold());
    println!("  ID:      {}", part.id);
    println!("  Message: {}", part.message_id);
    println!("  Session: {}", part.session_id);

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

    conn.execute("DELETE FROM part WHERE id = ?1", rusqlite::params![full_id])?;
    println!("{}", "Part deleted.".green());
    Ok(())
}
