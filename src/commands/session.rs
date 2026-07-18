use anyhow::Result;
use clap::Subcommand;
use colored::Colorize;
use rusqlite::Connection;

use crate::models::{print_table, Session};

#[derive(Subcommand)]
pub enum SessionCmd {
    /// List all sessions
    List {
        /// Limit number of results
        #[arg(short, long, default_value = "20")]
        limit: usize,
        /// Filter by title (contains)
        #[arg(short, long)]
        filter: Option<String>,
    },
    /// Show session detail by ID
    Show {
        /// Session ID (prefix match)
        id: String,
    },
    /// Delete a session by ID
    Delete {
        /// Session ID (prefix match)
        id: String,
        /// Skip confirmation
        #[arg(short, long)]
        yes: bool,
    },
    /// Update session title
    Update {
        /// Session ID (prefix match)
        id: String,
        /// New title
        #[arg(short, long)]
        title: Option<String>,
    },
    /// Show token usage statistics
    Stats,
}

pub fn run(conn: &Connection, cmd: SessionCmd) -> Result<()> {
    match cmd {
        SessionCmd::List { limit, filter } => list_sessions(conn, limit, filter),
        SessionCmd::Show { id } => show_session(conn, &id),
        SessionCmd::Delete { id, yes } => delete_session(conn, &id, yes),
        SessionCmd::Update { id, title } => update_session(conn, &id, title),
        SessionCmd::Stats => stats_sessions(conn),
    }
}

fn find_session_id(conn: &Connection, prefix: &str) -> Result<String> {
    let mut stmt = conn.prepare(
        "SELECT id FROM session WHERE id LIKE ?1 OR id LIKE ?2"
    )?;
    let starts = format!("{}%", prefix);
    let contains = format!("%{}%", prefix);
    let ids: Vec<String> = stmt
        .query_map(rusqlite::params![starts, contains], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?;

    if ids.is_empty() {
        anyhow::bail!("Session not found: {}", prefix);
    }
    if ids.len() > 1 {
        println!("{}", format!("Multiple matches found for '{}':", prefix).yellow());
        for id in &ids {
            println!("  {}", id);
        }
        anyhow::bail!("Please provide a more specific ID");
    }
    Ok(ids.into_iter().next().unwrap())
}

fn list_sessions(conn: &Connection, limit: usize, filter: Option<String>) -> Result<()> {
    let (sql, params): (String, Vec<Box<dyn rusqlite::types::ToSql>>) = if let Some(f) = &filter {
        (
            format!(
                "{} WHERE title LIKE ?1 OR slug LIKE ?1 OR model LIKE ?1 ORDER BY time_created DESC LIMIT {}",
                base_select(), limit
            ),
            vec![Box::new(format!("%{}%", f))],
        )
    } else {
        (
            format!("{} ORDER BY time_created DESC LIMIT {}", base_select(), limit),
            vec![],
        )
    };

    let mut stmt = conn.prepare(&sql)?;
    let param_refs: Vec<&dyn rusqlite::types::ToSql> = params.iter().map(|p| p.as_ref()).collect();
    let rows: Vec<Session> = stmt
        .query_map(param_refs.as_slice(), Session::from_row)?
        .collect::<Result<Vec<_>, _>>()?;

    let display: Vec<_> = rows.iter().map(|s| s.to_row()).collect();
    print_table(&display);
    Ok(())
}

fn show_session(conn: &Connection, id: &str) -> Result<()> {
    let full_id = find_session_id(conn, id)?;
    let mut stmt = conn.prepare(&format!("{} WHERE id = ?1", base_select()))?;
    let session = stmt.query_row(rusqlite::params![full_id], Session::from_row)?;
    session.print_detail();
    Ok(())
}

fn delete_session(conn: &Connection, id: &str, yes: bool) -> Result<()> {
    let full_id = find_session_id(conn, id)?;
    let mut stmt = conn.prepare(&format!("{} WHERE id = ?1", base_select()))?;
    let session = stmt.query_row(rusqlite::params![full_id], Session::from_row)?;

    println!("{}", "Session to delete:".yellow().bold());
    println!("  ID:    {}", session.id);
    println!("  Title: {}", session.title);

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

    conn.execute("DELETE FROM part WHERE session_id = ?1", rusqlite::params![full_id])?;
    conn.execute("DELETE FROM message WHERE session_id = ?1", rusqlite::params![full_id])?;
    conn.execute("DELETE FROM todo WHERE session_id = ?1", rusqlite::params![full_id])?;
    conn.execute("DELETE FROM session WHERE id = ?1", rusqlite::params![full_id])?;

    println!("{}", "Session deleted.".green());
    Ok(())
}

fn update_session(conn: &Connection, id: &str, title: Option<String>) -> Result<()> {
    let full_id = find_session_id(conn, id)?;

    if let Some(new_title) = title {
        conn.execute(
            "UPDATE session SET title = ?1, time_updated = ?2 WHERE id = ?3",
            rusqlite::params![new_title, chrono::Utc::now().timestamp_millis(), full_id],
        )?;
        println!("{} Title updated to: {}", "✓".green(), new_title);
    }

    let mut stmt = conn.prepare(&format!("{} WHERE id = ?1", base_select()))?;
    let session = stmt.query_row(rusqlite::params![full_id], Session::from_row)?;
    session.print_detail();
    Ok(())
}

fn stats_sessions(conn: &Connection) -> Result<()> {
    use crate::models::{print_header, print_kv, print_footer, format_tokens, clean_model};

    let mut stmt = conn.prepare(
        "SELECT
            COUNT(*) as total,
            COALESCE(SUM(cost), 0) as total_cost,
            COALESCE(SUM(tokens_input), 0) as total_input,
            COALESCE(SUM(tokens_output), 0) as total_output,
            COALESCE(SUM(tokens_reasoning), 0) as total_reasoning,
            COALESCE(SUM(tokens_cache_read), 0) as total_cache_read,
            COALESCE(SUM(tokens_cache_write), 0) as total_cache_write
         FROM session"
    )?;

    let (total, cost, input, output, reasoning, cache_read, cache_write): (i64, f64, i64, i64, i64, i64, i64) =
        stmt.query_row([], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get(5)?,
                row.get(6)?,
            ))
        })?;

    print_header("SESSION STATS");
    print_kv("Sessions", &total.to_string());
    print_kv("Total Cost", &format!("${:.4}", cost));
    println!();
    print_kv("Tokens In", &format_tokens(input));
    print_kv("Tokens Out", &format_tokens(output));
    print_kv("Reasoning", &format_tokens(reasoning));
    println!();
    print_kv("Cache Read", &format_tokens(cache_read));
    print_kv("Cache Write", &format_tokens(cache_write));

    let mut stmt = conn.prepare(
        "SELECT model, COUNT(*) as cnt, COALESCE(SUM(cost), 0) as cost FROM session WHERE model IS NOT NULL GROUP BY model ORDER BY cnt DESC"
    )?;
    let models: Vec<(String, i64, f64)> = stmt
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
        .collect::<Result<Vec<_>, _>>()?;

    if !models.is_empty() {
        println!();
        println!("  {}", "By Model:".bold());
        for (model, cnt, cost) in &models {
            let label = clean_model(model);
            let cost_str = if *cost == 0.0 { "free".to_string() } else { format!("${:.4}", cost) };
            println!("    {:<35} {:>4} sessions  {}", label.bold(), cnt.to_string().bold(), cost_str);
        }
    }
    print_footer();

    Ok(())
}

fn base_select() -> &'static str {
    "SELECT id, project_id, parent_id, slug, directory, title, version, share_url,
            summary_additions, summary_deletions, summary_files, summary_diffs,
            revert, permission, time_created, time_updated, time_compacting,
            time_archived, workspace_id, path, agent, model, cost,
            tokens_input, tokens_output, tokens_reasoning,
            tokens_cache_read, tokens_cache_write, metadata
     FROM session"
}
