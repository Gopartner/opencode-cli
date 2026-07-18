mod commands;
mod db;
mod models;

use anyhow::Result;
use clap::{Parser, Subcommand};
use colored::Colorize;

#[derive(Parser)]
#[command(
    name = "opencode-cli",
    about = "CRUD manager for opencode database",
    version,
    after_help = "Examples:\n  opencode-cli session list\n  opencode-cli session show abc123\n  opencode-cli message list -s abc123\n  opencode-cli stats"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Manage sessions
    #[command(alias = "s")]
    Session {
        #[command(subcommand)]
        command: commands::session::SessionCmd,
    },
    /// Manage messages
    #[command(alias = "m")]
    Message {
        #[command(subcommand)]
        command: commands::message::MessageCmd,
    },
    /// Manage parts
    #[command(alias = "p")]
    Part {
        #[command(subcommand)]
        command: commands::part::PartCmd,
    },
    /// Manage events
    #[command(alias = "e")]
    Event {
        #[command(subcommand)]
        command: commands::event::EventCmd,
    },
    /// Manage todos
    #[command(alias = "t")]
    Todo {
        #[command(subcommand)]
        command: commands::todo::TodoCmd,
    },
    /// Manage permissions
    #[command(alias = "perm")]
    Permission {
        #[command(subcommand)]
        command: commands::permission::PermissionCmd,
    },
    /// Manage projects
    #[command(alias = "proj")]
    Project {
        #[command(subcommand)]
        command: commands::project::ProjectCmd,
    },
    /// Show database info (tables, schema)
    Info {
        /// Show schema for specific table
        table: Option<String>,
    },
    /// Show database size breakdown
    Size,
    /// Run raw SQL query
    Query {
        /// SQL query to execute
        sql: String,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let conn = db::connect()?;

    match cli.command {
        Commands::Session { command } => commands::session::run(&conn, command)?,
        Commands::Message { command } => commands::message::run(&conn, command)?,
        Commands::Part { command } => commands::part::run(&conn, command)?,
        Commands::Event { command } => commands::event::run(&conn, command)?,
        Commands::Todo { command } => commands::todo::run(&conn, command)?,
        Commands::Permission { command } => commands::permission::run(&conn, command)?,
        Commands::Project { command } => commands::project::run(&conn, command)?,
        Commands::Info { table } => show_info(&conn, table)?,
        Commands::Size => show_size(&conn)?,
        Commands::Query { sql } => run_query(&conn, &sql)?,
    }

    Ok(())
}

fn show_size(conn: &rusqlite::Connection) -> Result<()> {
    use crate::models::{print_header, print_kv, print_footer};
    use std::fs;

    let path = db::get_db_path()?;

    // Database file sizes
    let db_size = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
    let wal_path = path.with_file_name(format!("{}.wal", path.file_stem().unwrap().to_string_lossy()));
    let shm_path = path.with_file_name(format!("{}.shm", path.file_stem().unwrap().to_string_lossy()));
    let wal_size = fs::metadata(&wal_path).map(|m| m.len()).unwrap_or(0);
    let shm_size = fs::metadata(&shm_path).map(|m| m.len()).unwrap_or(0);
    let total = db_size + wal_size + shm_size;

    print_header("DATABASE SIZE");
    print_kv("Database", &format_bytes(db_size));
    print_kv("WAL", &format_bytes(wal_size));
    print_kv("SHM", &format_bytes(shm_size));
    println!();
    print_kv("Total", &format_bytes(total));

    // Per-table row count + estimated size
    let tables = db::list_tables(conn)?;
    println!();
    println!("  {}", "Per Table:".bold());

    let mut table_sizes: Vec<(String, i64, u64)> = Vec::new();

    for t in &tables {
        let count: i64 = conn.query_row(&format!("SELECT COUNT(*) FROM \"{}\"", t), [], |r| r.get(0))?;

        // Estimate: page_count * page_size for this table
        let estimated: u64 = conn.query_row(
            &format!("SELECT COALESCE(SUM(pgsize), 0) FROM dbstat WHERE name = \"{}\"", t),
            [],
            |r| r.get(0),
        ).unwrap_or(0);

        table_sizes.push((t.clone(), count, estimated));
    }

    // Sort by estimated size descending
    table_sizes.sort_by(|a, b| b.2.cmp(&a.2));

    let max_name = table_sizes.iter().map(|(n, _, _)| n.len()).max().unwrap_or(20);

    for (name, count, est_size) in &table_sizes {
        let size_str = if *est_size > 0 {
            format_bytes(*est_size)
        } else if *count > 0 {
            "~".to_string()
        } else {
            "-".to_string()
        };
        let count_str = if *count == 0 { "-".dimmed().to_string() } else { count.to_string() };
        println!(
            "    {:<width$}  {:>10}  {:>10}",
            name.bold(),
            format!("{} rows", count_str),
            size_str,
            width = max_name
        );
    }

    print_footer();
    Ok(())
}

fn format_bytes(bytes: u64) -> String {
    if bytes == 0 {
        return "0 B".to_string();
    }
    const KB: u64 = 1024;
    const MB: u64 = 1024 * KB;
    const GB: u64 = 1024 * MB;

    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.1} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}

fn show_info(conn: &rusqlite::Connection, table: Option<String>) -> Result<()> {
    use crate::models::{print_header, print_kv, print_footer};

    let path = db::get_db_path()?;
    let tables = db::list_tables(conn)?;

    print_header("DATABASE");
    print_kv("Path", &path.display().to_string());
    print_kv("Tables", &tables.len().to_string());
    println!();

    for t in &tables {
        let count: i64 = conn.query_row(&format!("SELECT COUNT(*) FROM \"{}\"", t), [], |r| r.get(0))?;
        let count_str = if count == 0 { "(empty)".to_string() } else { count.to_string() };
        println!("    {:<30} {} records", t.bold(), count_str);
    }

    if let Some(table_name) = table {
        if tables.contains(&table_name) {
            println!();
            println!("  {}", format!("Schema: {}", table_name).bold());
            let cols = db::table_info(conn, &table_name)?;
            for (name, dtype, notnull) in &cols {
                let nullable = if *notnull { "" } else { "?" };
                println!("    {:<24} {:<12} {}", name, dtype.dimmed(), nullable.dimmed());
            }
        } else {
            println!();
            println!("  {} {}", "Table not found:".red(), table_name);
        }
    }
    print_footer();

    Ok(())
}

fn run_query(conn: &rusqlite::Connection, sql: &str) -> Result<()> {
    let mut stmt = conn.prepare(sql)?;
    let columns: Vec<String> = stmt.column_names().iter().map(|s| s.to_string()).collect();

    let mut rows = stmt.query([])?;
    let mut count = 0;
    let mut all_rows: Vec<Vec<String>> = Vec::new();

    while let Some(row) = rows.next()? {
        let values: Vec<String> = (0..columns.len())
            .map(|i| {
                use rusqlite::types::Value;
                let val: Result<Value, _> = row.get(i);
                match val {
                    Ok(Value::Null) => "NULL".dimmed().to_string(),
                    Ok(Value::Integer(n)) => n.to_string(),
                    Ok(Value::Real(f)) => format!("{:.2}", f),
                    Ok(Value::Text(s)) => s,
                    Ok(Value::Blob(b)) => format!("<{} bytes>", b.len()),
                    Err(_) => "ERR".red().to_string(),
                }
            })
            .collect();
        all_rows.push(values);
        count += 1;
    }

    if all_rows.is_empty() {
        println!();
        println!("  {}", "(empty)".dimmed());
        println!();
        return Ok(());
    }

    // Calculate column widths
    let mut widths: Vec<usize> = columns.iter().map(|c| c.len()).collect();
    for row in &all_rows {
        for (i, cell) in row.iter().enumerate() {
            widths[i] = widths[i].max(cell.len());
        }
    }

    // Print header
    let header: Vec<String> = columns.iter().enumerate()
        .map(|(i, c)| format!("{:<width$}", c.bold(), width = widths[i]))
        .collect();
    let header_line = header.join("  ");
    let sep_line: Vec<String> = widths.iter().map(|w| "─".repeat(*w)).collect();
    let sep_line = sep_line.join("  ");

    println!();
    println!("    {}", header_line);
    println!("    {}", sep_line.dimmed());

    for row in &all_rows {
        let cells: Vec<String> = row.iter().enumerate()
            .map(|(i, c)| format!("{:<width$}", c, width = widths[i]))
            .collect();
        println!("    {}", cells.join("  "));
    }

    println!();
    println!("    {} {}", count.to_string().bold(), "row(s)".dimmed());
    println!();
    Ok(())
}
