# opencode-cli

CLI tool untuk mengelola database [opencode](https://opencode.ai) secara langsung — browse, cari, update, dan hapus session, message, event, todo, permission, dan project.

## Fitur

- **Read-only safe** — buka database tanpa lock, aman saat opencode sedang jalan
- **Prefix match** — ID tidak perlu lengkap, cukup beberapa karakter unik
- **Clean output** — tabel unicode rounded borders, auto-width, warna
- **Raw SQL** — jalankan query SQL bebas via `query` command
- **Short alias** — `s` = session, `m` = message, `p` = part, dst.

## Instalasi

### Windows Installer (recommended)

Download `opencode-cli-setup.exe` dari [GitHub Releases](https://github.com/Gopartner/opencode-cli/releases).

Jalankan installer, klik **Next** sampai selesai. Binary otomatis terinstall ke `C:\Program Files\opencode-cli\` dan PATH sudah diatur otomatis.

```
ocli session list
```

### cargo install

```bash
cargo install --git https://github.com/Gopartner/opencode-cli.git
```

Atau jika sudah publish ke crates.io:

```bash
cargo install opencode-cli
```

Binary akan terinstall ke `~/.cargo/bin/ocli` dan bisa langsung dipanggil.

### Download binary (pre-built)

Download binary yang sudah di-build untuk platform kamu dari [GitHub Releases](https://github.com/Gopartner/opencode-cli/releases):

| Platform | File |
|----------|------|
| Windows x64 | `ocli-windows-x64.exe` |
| Linux x64 | `ocli-linux-x64` |
| Linux ARM64 | `ocli-linux-arm64` |
| macOS Intel | `ocli-macos-x64` |
| macOS Apple Silicon | `ocli-macos-arm64` |

**Linux / macOS:**
```bash
chmod +x ocli-linux-x64
mv ocli-linux-x64 ~/.cargo/bin/ocli
```

### Build dari source

```bash
git clone https://github.com/Gopartner/opencode-cli.git
cd opencode-cli
cargo build --release
cp target/release/opencode-cli ~/.cargo/bin/ocli   # Linux/macOS
# cp target/release/opencode-cli.exe ~/.cargo/bin/ocli.exe  # Windows
```

## Penggunaan

```
ocli <command> <subcommand> [options]
```

### Session

```
ocli session list                      # list semua session
ocli session list -l 10                # limit 10
ocli session list -f "android"         # filter by title
ocli session show <id>                 # detail session
ocli session update <id> -t "judul"    # update title
ocli session delete <id>               # hapus session + message + part
ocli session delete <id> -y            # skip konfirmasi
ocli session stats                     # statistik token & cost
```

### Message

```
ocli message list                      # list semua message
ocli message list -s <session_id>      # filter by session
ocli message show <id>                 # detail (tampilkan JSON data)
ocli message delete <id>               # hapus message + part
```

### Part

```
ocli part list                         # list semua part
ocli part list -s <session_id>         # filter by session
ocli part list -m <message_id>         # filter by message
ocli part show <id>                    # detail part
ocli part delete <id>                  # hapus part
```

### Event

```
ocli event list                        # list semua event
ocli event list -t "message"           # filter by type
ocli event list -a <aggregate_id>      # filter by aggregate
ocli event show <id>                   # detail event
```

### Todo

```
ocli todo list                         # list semua todo
ocli todo list -s <session_id>         # filter by session
ocli todo list -S completed            # filter by status
ocli todo show <session_id> <pos>      # detail todo
ocli todo update <session_id> <pos> -S completed -P high
ocli todo delete <session_id> <pos>
```

### Permission

```
ocli permission list                   # list semua permission
ocli permission list -p <project_id>   # filter by project
ocli permission show <id>
ocli permission delete <id>
```

### Project

```
ocli project list                      # list semua project
ocli project list -f "apk"             # filter by name
ocli project show <id>
ocli project delete <id>
```

### Database

```
ocli info                              # info database (tabel + jumlah record)
ocli info session                      # info + schema tabel session
ocli size                              # ukuran database & per-table breakdown
ocli query "SELECT * FROM session"     # jalankan SQL bebas
```

## Opsi Global

| Flag | Keterangan |
|------|-----------|
| `-h, --help` | Tampilkan bantuan |
| `-V, --version` | Tampilkan versi |
| `-l, --limit <N>` | Batasi jumlah hasil (default: 20) |
| `-f, --filter <text>` | Filter by title/name |
| `-s, --session <id>` | Filter by session ID |
| `-y, --yes` | Skip konfirmasi hapus |

## Struktur Database

Database opencode tersimpan di:

```
~/.local/share/opencode/opencode.db    # Linux
%LOCALAPPDATA%\opencode\opencode.db    # Windows (fallback)
```

Tabel utama:

| Tabel | Deskripsi |
|-------|-----------|
| `session` | Semua sesi obrolan |
| `message` | Pesan dalam sesi |
| `part` | Bagian dari pesan (text, tool calls, dll) |
| `event` | Event sourcing log |
| `todo` | Todo list dari sesi |
| `permission` | Permission yang diberikan |
| `project` | Project/worktree |

## Tech Stack

- **Rust** 2021 edition
- **rusqlite** 0.32 (bundled SQLite)
- **clap** 4 (CLI framework)
- **tabled** 0.16 (table rendering)
- **colored** 2 (terminal colors)
- **chrono** 0.4 (timestamp formatting)
- **serde_json** (JSON parsing)
- **anyhow** (error handling)
- **dirs** (home directory detection)

## License

MIT
