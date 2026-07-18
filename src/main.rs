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
        Commands::Query { sql } => run_query(&conn, &sql)?,
    }

    Ok(())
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
