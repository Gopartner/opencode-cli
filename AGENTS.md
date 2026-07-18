# AGENTS.md

Project: `opencode-cli` — Rust CLI tool untuk CRUD management database opencode.

## Build & Run

```bash
cargo build --release          # build optimized binary
cargo run --release            # build + run
cargo run --release -- --help  # lihat semua command
```

Binary output: `target/release/opencode-cli.exe`
Short alias: copy ke `~/.cargo/bin/ocli.exe`

## Structure

```
src/
├── main.rs              # Entry point, CLI arg parsing (clap), dispatch
├── db.rs                # SQLite connection, table discovery
├── models.rs            # Data structs, from_row(), to_row(), print_detail(), print_table()
└── commands/
    ├── mod.rs           # Re-export all command modules
    ├── session.rs       # session list/show/delete/update/stats
    ├── message.rs       # message list/show/delete
    ├── part.rs          # part list/show/delete
    ├── event.rs         # event list/show
    ├── todo.rs          # todo list/show/update/delete
    ├── permission.rs    # permission list/show/delete
    └── project.rs       # project list/show/delete
```

## Conventions

- **ID prefix match**: semua find_*_id() function menerima prefix string, pakai LIKE query dengan starts-with dan contains
- **Display**: pakai `models::print_header()`, `models::print_kv()`, `models::print_footer()` untuk detail view
- **Table**: pakai `models::print_table()` yang menggunakan `tabled::Style::rounded()`
- **Timestamp**: semua timestamp dalam milliseconds (i64), format via `models::format_timestamp()`
- **Model field**: bersihkan JSON via `models::clean_model()` → tampilkan `provider/id` bukan raw JSON

## Database

- Path: `~/.local/share/opencode/opencode.db`
- WAL mode — buka connection read-only, jangan modify WAL
- `list_tables()` filter `__` prefix dan `sqlite` prefix di Rust (bukan SQL LIKE, karena `_` adalah wildcard)
- Semua CRUD pakai parameterized query (rusqlite params)

## Dependencies

| Crate | Version | Purpose |
|-------|---------|---------|
| rusqlite | 0.32 (bundled) | SQLite access |
| clap | 4 (derive) | CLI parsing |
| tabled | 0.16 | Table rendering |
| colored | 2 | Terminal colors |
| chrono | 0.4 | Timestamp formatting |
| serde_json | 1 | JSON parse model/metadata fields |
| anyhow | 1 | Error handling |
| dirs | 5 | Home directory detection |

## Key Patterns

### Adding a new entity CRUD

1. Tambah struct di `models.rs` (mirip Session/Message/Part)
2. Tambah `from_row()`, `to_row()`, `print_detail()`
3. Buat command file di `commands/<entity>.rs` dengan `#[derive(Subcommand)]`
4. Daftarkan di `commands/mod.rs` dan `main.rs`

### Query pattern

```rust
let sql = format!("{} WHERE col = ?1 ORDER BY time DESC LIMIT {}", base_sql, limit);
let mut stmt = conn.prepare(&sql)?;
let rows: Vec<T> = stmt.query_map(params![val], T::from_row)?
    .collect::<Result<Vec<_>, _>>()?;
```

### Short ID display

Pakai `models::short_id()` — potong ke 12 karakter + `…`

## Testing

```bash
cargo test                    # run unit tests
cargo clippy                  # lint check
cargo build --release         # verify compilation
```
