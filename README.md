# Pulse

A real-time system monitor for the terminal, built with Rust and [Ratatui](https://ratatui.rs).

Pulse shows CPU, memory, processes, disks and network activity in a keyboard-driven interface.

## Features

- **Dashboard:** CPU and memory gauges, a CPU history chart (last 60 samples), per-core usage, memory details, and host, OS, kernel and uptime information.
- **Process manager:** Live process list with search by name or PID, sorting by CPU, memory, name or PID, and process termination with a confirmation prompt.
- **Disk monitor:** Mount point, filesystem, used and free space, and removable status for each disk. Usage turns yellow at 75% and red at 90%.
- **Network monitor:** Download and upload speeds, a traffic history chart, and per-interface transfer totals.
- **Configurable refresh rate:** From 250 ms to 60,000 ms.

## Getting Started

### Prerequisites

A recent stable [Rust toolchain](https://rustup.rs) with support for the 2024 edition.

### Build and run

```bash
git clone https://github.com/bishal312/pulse.git
cd pulse
cargo run --release
```

### Install

```bash
cargo install --path .
pulse
```

## Usage

```bash
pulse [OPTIONS]
```

| Option | Description | Default |
| --- | --- | --- |
| `-r`, `--refresh-interval <MS>` | Refresh interval in milliseconds (250–60000) | `1000` |
| `-h`, `--help` | Print help | |
| `-V`, `--version` | Print version | |

For example, to refresh twice per second:

```bash
pulse --refresh-interval 500
```

Disk information refreshes about every 10 seconds, or at the refresh interval if that is longer.

## Keyboard Controls

### Global

These keys work except while you are typing a search or answering a confirmation prompt.

| Key | Action |
| --- | --- |
| `Tab` | Cycle through views |
| `1` | Dashboard |
| `p` | Processes |
| `d` | Disks |
| `n` | Network |
| `Esc` | Return to the dashboard |
| `q` | Quit |

### Process manager

| Key | Action |
| --- | --- |
| `↑` / `↓` | Move the selection |
| `Home` | Jump to the first process |
| `/` | Start a search |
| `Enter` | Keep the current filter and leave search mode |
| `Esc` (while searching) | Clear the search |
| `s` | Change the sort order |
| `k` | Terminate the selected process |
| `y` / `n` | Confirm or cancel termination |

> **Warning:** Terminating a process can cause data loss. Check the PID before confirming. Some processes need elevated permissions to terminate.

## Project Structure

```text
src/
├── main.rs              # Entry point and application loop
├── cli.rs               # Command-line arguments
├── app.rs               # Application state
├── event.rs             # Keyboard handling
├── system.rs            # System data collection
└── ui_modules/
    ├── mod.rs           # Module declarations
    ├── ui.rs            # Dashboard view
    ├── process_ui.rs    # Process manager view
    ├── disk_ui.rs       # Disk monitor view
    └── network_ui.rs    # Network monitor view
```

## Built With

- [Ratatui](https://crates.io/crates/ratatui): terminal user interface
- [Crossterm](https://crates.io/crates/crossterm): terminal input
- [sysinfo](https://crates.io/crates/sysinfo): system metrics
- [clap](https://crates.io/crates/clap): command-line parsing
- [color-eyre](https://crates.io/crates/color-eyre): error reporting

## Development

```bash
cargo test     # run tests
cargo clippy   # lint
cargo fmt      # format
```

## Contributing

Issues and pull requests are welcome. Please run the commands above before submitting a change.

## Author

**Bishal** ([@bishal312](https://github.com/bishal312))
