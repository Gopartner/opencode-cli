use anyhow::Result;
use clap::Subcommand;
use colored::Colorize;
use rusqlite::Connection;

use crate::models::{print_table, Permission};

#[derive(Subcommand)]
pub enum PermissionCmd {
    /// List all permissions
    List {
        /// Filter by project ID (prefix)
        #[arg(short, long)]
        project: Option<String>,
        /// Filter by action
        #[arg(short, long)]
        action: Option<String>,
        /// Limit number of results
        #[arg(short, long, default_value = "20")]
        limit: usize,
    },
    /// Show permission detail by ID
    Show {
        /// Permission ID (prefix match)
        id: String,
    },
    /// Delete a permission by ID
    Delete {
        /// Permission ID (prefix match)
        id: String,
        /// Skip confirmation
        #[arg(short, long)]
        yes: bool,
    },
}

pub fn run(conn: &Connection, cmd: PermissionCmd) -> Result<()> {
    match cmd {
        PermissionCmd::List { project, action, limit } => list_permissions(conn, project, action, limit),
        PermissionCmd::Show { id } => show_permission(conn, &id),
        PermissionCmd::Delete { id, yes } => delete_permission(conn, &id, yes),
    }
}

fn find_permission_id(conn: &Connection, prefix: &str) -> Result<String> {
    let mut stmt = conn.prepare("SELECT id FROM permission WHERE id LIKE ?1 OR id = ?1")?;
    let pattern = format!("{}%", prefix);
    let ids: Vec<String> = stmt
        .query_map(rusqlite::params![pattern, prefix], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?;

    if ids.is_empty() {
        anyhow::bail!("Permission not found: {}", prefix);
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

fn list_permissions(
    conn: &Connection,
    project: Option<String>,
    action: Option<String>,
    limit: usize,
) -> Result<()> {
    let mut conditions = Vec::new();
    let mut params: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();

    if let Some(p) = &project {
        conditions.push("project_id LIKE ?".to_string());
        params.push(Box::new(format!("{}%", p)));
    }
    if let Some(a) = &action {
        conditions.push("action = ?".to_string());
        params.push(Box::new(a.clone()));
    }

    let where_clause = if conditions.is_empty() {
        String::new()
    } else {
        format!(" WHERE {}", conditions.join(" AND "))
    };

    let sql = format!(
        "{}{} ORDER BY time_created DESC LIMIT {}",
        Permission::SELECT,
        where_clause,
        limit
    );

    let mut stmt = conn.prepare(&sql)?;
    let param_refs: Vec<&dyn rusqlite::types::ToSql> = params.iter().map(|p| p.as_ref()).collect();
    let rows: Vec<Permission> = stmt
        .query_map(param_refs.as_slice(), Permission::from_row)?
        .collect::<Result<Vec<_>, _>>()?;

    let display: Vec<_> = rows.iter().map(|p| p.to_row()).collect();
    print_table(&display);
    Ok(())
}

fn show_permission(conn: &Connection, id: &str) -> Result<()> {
    let full_id = find_permission_id(conn, id)?;
    let mut stmt = conn.prepare(&format!("{} WHERE id = ?1", Permission::SELECT))?;
    let perm = stmt.query_row(rusqlite::params![full_id], Permission::from_row)?;
    perm.print_detail();
    Ok(())
}

fn delete_permission(conn: &Connection, id: &str, yes: bool) -> Result<()> {
    let full_id = find_permission_id(conn, id)?;
    let mut stmt = conn.prepare(&format!("{} WHERE id = ?1", Permission::SELECT))?;
    let perm = stmt.query_row(rusqlite::params![full_id], Permission::from_row)?;

    println!("{}", "Permission to delete:".yellow().bold());
    println!("  ID:       {}", perm.id);
    println!("  Action:   {}", perm.action);
    println!("  Resource: {}", perm.resource);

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

    conn.execute("DELETE FROM permission WHERE id = ?1", rusqlite::params![full_id])?;
    println!("{}", "Permission deleted.".green());
    Ok(())
}
