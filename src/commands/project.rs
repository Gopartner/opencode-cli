use anyhow::Result;
use clap::Subcommand;
use colored::Colorize;
use rusqlite::Connection;

use crate::models::{print_table, Project};

#[derive(Subcommand)]
pub enum ProjectCmd {
    /// List all projects
    List {
        /// Limit number of results
        #[arg(short, long, default_value = "20")]
        limit: usize,
        /// Filter by name (contains)
        #[arg(short, long)]
        filter: Option<String>,
    },
    /// Show project detail by ID
    Show {
        /// Project ID (prefix match)
        id: String,
    },
    /// Delete a project by ID
    Delete {
        /// Project ID (prefix match)
        id: String,
        /// Skip confirmation
        #[arg(short, long)]
        yes: bool,
    },
}

pub fn run(conn: &Connection, cmd: ProjectCmd) -> Result<()> {
    match cmd {
        ProjectCmd::List { limit, filter } => list_projects(conn, limit, filter),
        ProjectCmd::Show { id } => show_project(conn, &id),
        ProjectCmd::Delete { id, yes } => delete_project(conn, &id, yes),
    }
}

fn find_project_id(conn: &Connection, prefix: &str) -> Result<String> {
    let mut stmt = conn.prepare("SELECT id FROM project WHERE id LIKE ?1 OR id = ?1")?;
    let pattern = format!("{}%", prefix);
    let ids: Vec<String> = stmt
        .query_map(rusqlite::params![pattern, prefix], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?;

    if ids.is_empty() {
        anyhow::bail!("Project not found: {}", prefix);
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

fn list_projects(conn: &Connection, limit: usize, filter: Option<String>) -> Result<()> {
    let (sql, params): (String, Vec<Box<dyn rusqlite::types::ToSql>>) = if let Some(f) = &filter {
        (
            format!(
                "{} WHERE name LIKE ?1 OR worktree LIKE ?1 ORDER BY time_created DESC LIMIT {}",
                Project::SELECT,
                limit
            ),
            vec![Box::new(format!("%{}%", f))],
        )
    } else {
        (
            format!("{} ORDER BY time_created DESC LIMIT {}", Project::SELECT, limit),
            vec![],
        )
    };

    let mut stmt = conn.prepare(&sql)?;
    let param_refs: Vec<&dyn rusqlite::types::ToSql> = params.iter().map(|p| p.as_ref()).collect();
    let rows: Vec<Project> = stmt
        .query_map(param_refs.as_slice(), Project::from_row)?
        .collect::<Result<Vec<_>, _>>()?;

    let display: Vec<_> = rows.iter().map(|p| p.to_row()).collect();
    print_table(&display);
    Ok(())
}

fn show_project(conn: &Connection, id: &str) -> Result<()> {
    let full_id = find_project_id(conn, id)?;
    let mut stmt = conn.prepare(&format!("{} WHERE id = ?1", Project::SELECT))?;
    let proj = stmt.query_row(rusqlite::params![full_id], Project::from_row)?;
    proj.print_detail();
    Ok(())
}

fn delete_project(conn: &Connection, id: &str, yes: bool) -> Result<()> {
    let full_id = find_project_id(conn, id)?;
    let mut stmt = conn.prepare(&format!("{} WHERE id = ?1", Project::SELECT))?;
    let proj = stmt.query_row(rusqlite::params![full_id], Project::from_row)?;

    println!("{}", "Project to delete:".yellow().bold());
    println!("  ID:       {}", proj.id);
    println!("  Name:     {}", proj.name.as_deref().unwrap_or("-"));
    println!("  Worktree: {}", proj.worktree);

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

    conn.execute("DELETE FROM permission WHERE project_id = ?1", rusqlite::params![full_id])?;
    conn.execute("DELETE FROM project WHERE id = ?1", rusqlite::params![full_id])?;
    println!("{}", "Project deleted.".green());
    Ok(())
}
