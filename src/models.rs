use chrono::DateTime;
use colored::Colorize;
use rusqlite::Row;
use tabled::{Table, Tabled};
use tabled::settings::Style;

#[derive(Debug, Clone)]
pub struct Session {
    pub id: String,
    pub project_id: String,
    pub parent_id: Option<String>,
    pub slug: String,
    pub directory: String,
    pub title: String,
    pub version: String,
    pub share_url: Option<String>,
    pub summary_additions: Option<i64>,
    pub summary_deletions: Option<i64>,
    pub summary_files: Option<i64>,
    pub summary_diffs: Option<String>,
    pub revert: Option<String>,
    pub permission: Option<String>,
    pub time_created: i64,
    pub time_updated: i64,
    pub time_compacting: Option<i64>,
    pub time_archived: Option<i64>,
    pub workspace_id: Option<String>,
    pub path: Option<String>,
    pub agent: Option<String>,
    pub model: Option<String>,
    pub cost: f64,
    pub tokens_input: i64,
    pub tokens_output: i64,
    pub tokens_reasoning: i64,
    pub tokens_cache_read: i64,
    pub tokens_cache_write: i64,
    pub metadata: Option<String>,
}

#[derive(Tabled)]
pub struct SessionRow {
    #[tabled(rename = " ID")]
    pub id: String,
    #[tabled(rename = " Title")]
    pub title: String,
    #[tabled(rename = " Model")]
    pub model: String,
    #[tabled(rename = " Cost ")]
    pub cost: String,
    #[tabled(rename = " Created")]
    pub created: String,
}

impl Session {
    pub fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            project_id: row.get(1)?,
            parent_id: row.get(2)?,
            slug: row.get(3)?,
            directory: row.get(4)?,
            title: row.get(5)?,
            version: row.get(6)?,
            share_url: row.get(7)?,
            summary_additions: row.get(8)?,
            summary_deletions: row.get(9)?,
            summary_files: row.get(10)?,
            summary_diffs: row.get(11)?,
            revert: row.get(12)?,
            permission: row.get(13)?,
            time_created: row.get(14)?,
            time_updated: row.get(15)?,
            time_compacting: row.get(16)?,
            time_archived: row.get(17)?,
            workspace_id: row.get(18)?,
            path: row.get(19)?,
            agent: row.get(20)?,
            model: row.get(21)?,
            cost: row.get(22)?,
            tokens_input: row.get(23)?,
            tokens_output: row.get(24)?,
            tokens_reasoning: row.get(25)?,
            tokens_cache_read: row.get(26)?,
            tokens_cache_write: row.get(27)?,
            metadata: row.get(28)?,
        })
    }

    pub fn to_row(&self) -> SessionRow {
        SessionRow {
            id: short_id(&self.id),
            title: truncate(&self.title, 44),
            model: clean_model(self.model.as_deref().unwrap_or("")),
            cost: format_cost(self.cost),
            created: format_time_short(self.time_updated),
        }
    }

    pub fn print_detail(&self) {
        print_header("SESSION");
        let agent = self.agent.clone().unwrap_or_else(|| "-".into());
        let model = self.model.clone().unwrap_or_else(|| "-".into());
        let kv = [
            ("ID", &self.id),
            ("Title", &self.title),
            ("Slug", &self.slug),
            ("Directory", &self.directory),
            ("Agent", &agent),
            ("Model", &model),
            ("Version", &self.version),
        ];
        for (k, v) in &kv {
            print_kv(k, v);
        }
        println!();
        print_kv("Cost", &format!("${:.4}", self.cost));
        print_kv("Tokens In", &format_tokens(self.tokens_input));
        print_kv("Tokens Out", &format_tokens(self.tokens_output));
        print_kv("Reasoning", &format_tokens(self.tokens_reasoning));
        print_kv("Cache Read", &format_tokens(self.tokens_cache_read));
        println!();
        print_kv("Created", &format_timestamp(self.time_created));
        print_kv("Updated", &format_timestamp(self.time_updated));
        if let Some(a) = self.time_archived {
            print_kv("Archived", &format_timestamp(a));
        }
        print_footer();
    }
}

#[derive(Debug, Clone)]
pub struct Message {
    pub id: String,
    pub session_id: String,
    pub time_created: i64,
    pub time_updated: i64,
    pub data: String,
}

#[derive(Tabled)]
pub struct MessageRow {
    #[tabled(rename = " ID")]
    pub id: String,
    #[tabled(rename = " Session")]
    pub session_id: String,
    #[tabled(rename = " Preview")]
    pub preview: String,
    #[tabled(rename = " Created")]
    pub created: String,
}

impl Message {
    pub const SELECT: &'static str =
        "SELECT id, session_id, time_created, time_updated, data FROM message";

    pub fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            session_id: row.get(1)?,
            time_created: row.get(2)?,
            time_updated: row.get(3)?,
            data: row.get(4)?,
        })
    }

    pub fn to_row(&self) -> MessageRow {
        MessageRow {
            id: short_id(&self.id),
            session_id: short_id(&self.session_id),
            preview: extract_text_preview(&self.data, 50),
            created: format_time_short(self.time_created),
        }
    }

    pub fn print_detail(&self) {
        print_header("MESSAGE");
        print_kv("ID", &self.id);
        print_kv("Session", &self.session_id);
        print_kv("Created", &format_timestamp(self.time_created));
        print_kv("Updated", &format_timestamp(self.time_updated));
        println!();
        println!("  {}", "Data:".bold());
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&self.data) {
            let pretty = serde_json::to_string_pretty(&val).unwrap_or(self.data.clone());
            for line in pretty.lines().take(50) {
                println!("    {}", line);
            }
        } else {
            println!("    {}", self.data);
        }
        print_footer();
    }
}

#[derive(Debug, Clone)]
pub struct Part {
    pub id: String,
    pub message_id: String,
    pub session_id: String,
    pub time_created: i64,
    pub time_updated: i64,
    pub data: String,
}

#[derive(Tabled)]
pub struct PartRow {
    #[tabled(rename = " ID")]
    pub id: String,
    #[tabled(rename = " Message")]
    pub message_id: String,
    #[tabled(rename = " Preview")]
    pub preview: String,
    #[tabled(rename = " Created")]
    pub created: String,
}

impl Part {
    pub const SELECT: &'static str =
        "SELECT id, message_id, session_id, time_created, time_updated, data FROM part";

    pub fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            message_id: row.get(1)?,
            session_id: row.get(2)?,
            time_created: row.get(3)?,
            time_updated: row.get(4)?,
            data: row.get(5)?,
        })
    }

    pub fn to_row(&self) -> PartRow {
        PartRow {
            id: short_id(&self.id),
            message_id: short_id(&self.message_id),
            preview: extract_text_preview(&self.data, 50),
            created: format_time_short(self.time_created),
        }
    }

    pub fn print_detail(&self) {
        print_header("PART");
        print_kv("ID", &self.id);
        print_kv("Message", &self.message_id);
        print_kv("Session", &self.session_id);
        print_kv("Created", &format_timestamp(self.time_created));
        print_kv("Updated", &format_timestamp(self.time_updated));
        println!();
        println!("  {}", "Data:".bold());
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&self.data) {
            let pretty = serde_json::to_string_pretty(&val).unwrap_or(self.data.clone());
            for line in pretty.lines().take(50) {
                println!("    {}", line);
            }
        } else {
            println!("    {}", self.data);
        }
        print_footer();
    }
}

#[derive(Debug, Clone)]
pub struct Event {
    pub id: String,
    pub aggregate_id: String,
    pub seq: i64,
    pub event_type: String,
    pub data: String,
}

#[derive(Tabled)]
pub struct EventRow {
    #[tabled(rename = " ID")]
    pub id: String,
    #[tabled(rename = " Aggregate")]
    pub aggregate_id: String,
    #[tabled(rename = " Seq")]
    pub seq: String,
    #[tabled(rename = " Type")]
    pub event_type: String,
}

impl Event {
    pub const SELECT: &'static str =
        "SELECT id, aggregate_id, seq, type, data FROM event";

    pub fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            aggregate_id: row.get(1)?,
            seq: row.get(2)?,
            event_type: row.get(3)?,
            data: row.get(4)?,
        })
    }

    pub fn to_row(&self) -> EventRow {
        EventRow {
            id: short_id(&self.id),
            aggregate_id: short_id(&self.aggregate_id),
            seq: self.seq.to_string(),
            event_type: self.event_type.clone(),
        }
    }

    pub fn print_detail(&self) {
        print_header("EVENT");
        print_kv("ID", &self.id);
        print_kv("Aggregate", &self.aggregate_id);
        print_kv("Sequence", &self.seq.to_string());
        print_kv("Type", &self.event_type);
        println!();
        println!("  {}", "Data:".bold());
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&self.data) {
            let pretty = serde_json::to_string_pretty(&val).unwrap_or(self.data.clone());
            for line in pretty.lines().take(50) {
                println!("    {}", line);
            }
        } else {
            println!("    {}", self.data);
        }
        print_footer();
    }
}

#[derive(Debug, Clone)]
pub struct Todo {
    pub session_id: String,
    pub content: String,
    pub status: String,
    pub priority: String,
    pub position: i64,
    pub time_created: i64,
    pub time_updated: i64,
}

#[derive(Tabled)]
pub struct TodoRow {
    #[tabled(rename = " #")]
    pub position: String,
    #[tabled(rename = " Status")]
    pub status: String,
    #[tabled(rename = " Content")]
    pub content: String,
    #[tabled(rename = " Priority")]
    pub priority: String,
    #[tabled(rename = " Session")]
    pub session_id: String,
}

impl Todo {
    pub const SELECT: &'static str =
        "SELECT session_id, content, status, priority, position, time_created, time_updated FROM todo";

    pub fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(Self {
            session_id: row.get(0)?,
            content: row.get(1)?,
            status: row.get(2)?,
            priority: row.get(3)?,
            position: row.get(4)?,
            time_created: row.get(5)?,
            time_updated: row.get(6)?,
        })
    }

    pub fn to_row(&self) -> TodoRow {
        TodoRow {
            position: self.position.to_string(),
            status: self.status.clone(),
            content: truncate(&self.content, 50),
            priority: self.priority.clone(),
            session_id: short_id(&self.session_id),
        }
    }

    pub fn print_detail(&self) {
        print_header("TODO");
        print_kv("Session", &self.session_id);
        print_kv("Position", &self.position.to_string());
        print_kv("Content", &self.content);
        print_kv("Status", &self.status);
        print_kv("Priority", &self.priority);
        print_kv("Created", &format_timestamp(self.time_created));
        print_kv("Updated", &format_timestamp(self.time_updated));
        print_footer();
    }
}

#[derive(Debug, Clone)]
pub struct Permission {
    pub id: String,
    pub project_id: String,
    pub action: String,
    pub resource: String,
    pub time_created: i64,
    pub time_updated: i64,
}

#[derive(Tabled)]
pub struct PermissionRow {
    #[tabled(rename = " ID")]
    pub id: String,
    #[tabled(rename = " Project")]
    pub project_id: String,
    #[tabled(rename = " Action")]
    pub action: String,
    #[tabled(rename = " Resource")]
    pub resource: String,
    #[tabled(rename = " Created")]
    pub created: String,
}

impl Permission {
    pub const SELECT: &'static str =
        "SELECT id, project_id, action, resource, time_created, time_updated FROM permission";

    pub fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            project_id: row.get(1)?,
            action: row.get(2)?,
            resource: row.get(3)?,
            time_created: row.get(4)?,
            time_updated: row.get(5)?,
        })
    }

    pub fn to_row(&self) -> PermissionRow {
        PermissionRow {
            id: short_id(&self.id),
            project_id: short_id(&self.project_id),
            action: self.action.clone(),
            resource: truncate(&self.resource, 40),
            created: format_time_short(self.time_created),
        }
    }

    pub fn print_detail(&self) {
        print_header("PERMISSION");
        print_kv("ID", &self.id);
        print_kv("Project", &self.project_id);
        print_kv("Action", &self.action);
        print_kv("Resource", &self.resource);
        print_kv("Created", &format_timestamp(self.time_created));
        print_kv("Updated", &format_timestamp(self.time_updated));
        print_footer();
    }
}

#[derive(Debug, Clone)]
pub struct Project {
    pub id: String,
    pub worktree: String,
    pub vcs: Option<String>,
    pub name: Option<String>,
    pub icon_url: Option<String>,
    pub icon_color: Option<String>,
    pub time_created: i64,
    pub time_updated: i64,
    pub time_initialized: Option<i64>,
    pub sandboxes: String,
    pub commands: Option<String>,
    pub icon_url_override: Option<String>,
}

#[derive(Tabled)]
pub struct ProjectRow {
    #[tabled(rename = " ID")]
    pub id: String,
    #[tabled(rename = " Name")]
    pub name: String,
    #[tabled(rename = " Worktree")]
    pub worktree: String,
    #[tabled(rename = " VCS")]
    pub vcs: String,
    #[tabled(rename = " Created")]
    pub created: String,
}

impl Project {
    pub const SELECT: &'static str =
        "SELECT id, worktree, vcs, name, icon_url, icon_color, time_created, time_updated, time_initialized, sandboxes, commands, icon_url_override FROM project";

    pub fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            worktree: row.get(1)?,
            vcs: row.get(2)?,
            name: row.get(3)?,
            icon_url: row.get(4)?,
            icon_color: row.get(5)?,
            time_created: row.get(6)?,
            time_updated: row.get(7)?,
            time_initialized: row.get(8)?,
            sandboxes: row.get(9)?,
            commands: row.get(10)?,
            icon_url_override: row.get(11)?,
        })
    }

    pub fn to_row(&self) -> ProjectRow {
        ProjectRow {
            id: short_id(&self.id),
            name: self.name.clone().unwrap_or_else(|| "-".into()),
            worktree: truncate(&self.worktree, 40),
            vcs: self.vcs.clone().unwrap_or_else(|| "-".into()),
            created: format_time_short(self.time_created),
        }
    }

    pub fn print_detail(&self) {
        print_header("PROJECT");
        print_kv("ID", &self.id);
        print_kv("Name", self.name.as_deref().unwrap_or("-"));
        print_kv("Worktree", &self.worktree);
        print_kv("VCS", self.vcs.as_deref().unwrap_or("-"));
        print_kv("Created", &format_timestamp(self.time_created));
        print_kv("Updated", &format_timestamp(self.time_updated));
        if let Some(init) = self.time_initialized {
            print_kv("Initialized", &format_timestamp(init));
        }
        print_footer();
    }
}

// ── Display helpers ──

pub fn print_header(title: &str) {
    let line = "─".repeat(52);
    println!();
    println!("  {}{}{}", "┌".dimmed(), line.dimmed(), "┐".dimmed());
    let pad = 26 - title.len() / 2;
    println!("  {}{}{}{}", "│".dimmed(), " ".repeat(pad), title.bold().cyan(), " ".repeat(52 - pad - title.len() + title.len()).dimmed());
    println!("  {}{}{}", "└".dimmed(), line.dimmed(), "┘".dimmed());
    println!();
}

pub fn print_footer() {
    let line = "─".repeat(52);
    println!();
    println!("  {}{}{}", "─".dimmed(), line.dimmed(), "".dimmed());
}

pub fn print_kv(key: &str, value: &str) {
    let colored_key = format!("{:>16}", format!("{}:", key)).bold();
    println!("  {}  {}", colored_key, value);
}

pub fn print_table<T: Tabled>(rows: &[T]) {
    if rows.is_empty() {
        println!();
        println!("  {}", "(empty)".dimmed());
        println!();
        return;
    }
    let table = Table::new(rows)
        .with(Style::rounded())
        .to_string();
    for line in table.lines() {
        println!("  {}", line);
    }
    println!();
    println!("  {} {}", rows.len().to_string().bold(), format!("record(s)").dimmed());
    println!();
}

pub fn short_id(id: &str) -> String {
    if id.len() > 12 {
        format!("{}…", &id[..12])
    } else {
        id.to_string()
    }
}

pub fn clean_model(raw: &str) -> String {
    if let Ok(val) = serde_json::from_str::<serde_json::Value>(raw) {
        let id = val.get("id").and_then(|v| v.as_str()).unwrap_or("?");
        let provider = val.get("providerID").and_then(|v| v.as_str()).unwrap_or("");
        let variant = val.get("variant").and_then(|v| v.as_str());
        match variant {
            Some(v) if v != "default" => format!("{}/{} ({})", provider, id, v),
            _ => format!("{}/{}", provider, id),
        }
    } else {
        truncate(raw, 30)
    }
}

pub fn format_cost(cost: f64) -> String {
    if cost == 0.0 {
        "free".dimmed().to_string()
    } else {
        format!("${:.4}", cost)
    }
}

pub fn format_tokens(n: i64) -> String {
    if n == 0 {
        return "0".to_string();
    }
    let s = n.to_string();
    let mut result = String::new();
    for (i, c) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            result.push(',');
        }
        result.push(c);
    }
    result.chars().rev().collect()
}

pub fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        let idx = s.floor_char_boundary(max.saturating_sub(1));
        format!("{}…", &s[..idx])
    }
}

pub fn format_timestamp(ts: i64) -> String {
    if ts == 0 {
        return "-".to_string();
    }
    let dt = DateTime::from_timestamp(ts / 1000, ((ts % 1000) * 1_000_000) as u32)
        .or_else(|| {
            use chrono::TimeZone;
            chrono::Utc.timestamp_opt(ts / 1000, 0).single()
        });
    dt.map(|d| d.format("%Y-%m-%d %H:%M:%S").to_string())
        .unwrap_or_else(|| format!("ts:{}", ts))
}

pub fn format_time_short(ts: i64) -> String {
    if ts == 0 {
        return "-".to_string();
    }
    let dt = DateTime::from_timestamp(ts / 1000, ((ts % 1000) * 1_000_000) as u32)
        .or_else(|| {
            use chrono::TimeZone;
            chrono::Utc.timestamp_opt(ts / 1000, 0).single()
        });
    dt.map(|d| d.format("%m/%d %H:%M").to_string())
        .unwrap_or_else(|| format!("ts:{}", ts))
}

pub fn extract_text_preview(data: &str, max_len: usize) -> String {
    if let Ok(val) = serde_json::from_str::<serde_json::Value>(data) {
        if let Some(text) = val.get("text").and_then(|v| v.as_str()) {
            return truncate(text, max_len);
        }
        if let Some(parts) = val.get("parts").and_then(|v| v.as_array()) {
            for part in parts {
                if let Some(text) = part.get("text").and_then(|v| v.as_str()) {
                    return truncate(text, max_len);
                }
            }
        }
    }
    truncate(data, max_len)
}
