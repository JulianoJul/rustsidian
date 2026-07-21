# Rustsidian

A lightweight, headless Obsidian-inspired Markdown and Zettelkasten terminal user interface (TUI) built in Rust with Ratatui and Tokio.

Rustsidian scans a directory of Markdown notes, parses `[[wikilinks]]` and local Markdown links to compute backlinks and graph connectivity, and renders an interactive split-pane note browser and terminal graph view.

## Features

- **Recursive Vault Scanning:** Loads all `.md` files from any target directory using `walkdir`.
- **Wikilink & Markdown Link Parser:** Extracts both Obsidian-style `[[Note]]` / `[[Note|Alias]]` wikilinks and relative Markdown `[label](note.md)` links (via `pulldown-cmark`) while ignoring external URLs.
- **Backlinks & Adjacency Graph:** Builds an undirected knowledge graph without self-loops, tracks per-note link counts, and computes incoming backlinks.
- **Interactive Terminal Graph View:** Renders notes arranged on a `CircleLayout` Ratatui canvas with connecting chord edges and degree-based color coding (Yellow for selected, Red >4 links, Green >2 links, Cyan >0 links, Blue for isolated notes).
- **Live Note Search & Creation:** Filter notes interactively by name (`/`), create new Markdown notes on the fly (`n`), and reload the vault anytime (`r`).
- **External Editor Integration:** Press `Enter` on any note in the list to suspend the TUI, edit the file in [`micro`](https://micro-editor.github.io/), and automatically refresh the vault and graph when the editor closes.
- **Included Demo Vault:** Ships with an 18-note sample Zettelkasten vault in `vault/` so you can explore the graph immediately.

## Keybindings

| Key | Mode / Focus | Action |
| --- | --- | --- |
| `Up` / `Down` | Normal | Navigate the notes list |
| `Enter` | Normal (List) | Open selected note in `micro` and refresh on exit |
| `/` | Normal | Enter live search mode |
| `Enter` / `Esc` | Searching | Apply filter (`Enter`) or clear search (`Esc`) |
| `n` / `N` | Normal | Create a new Markdown note (`new-note-<N>.md`) |
| `r` / `R` | Normal | Reload vault and rebuild graph |
| `Tab` / `i` | Normal | Switch focus between Notes list and Graph panel |
| `q` / `Q` / `Ctrl+C` | Normal | Quit |

## Tech Stack

- **Language:** Rust (Edition 2021)
- **TUI & Terminal Backend:** [`ratatui`](https://crates.io/crates/ratatui) 0.29 (aliased as `reratui`) + [`crossterm`](https://crates.io/crates/crossterm) 0.28
- **Async Runtime:** [`tokio`](https://crates.io/crates/tokio) 1 (`full`)
- **Markdown & Filesystem:** [`pulldown-cmark`](https://crates.io/crates/pulldown-cmark) 0.12, [`walkdir`](https://crates.io/crates/walkdir) 2
- **Serialization & Errors:** [`serde`](https://crates.io/crates/serde) 1, [`serde_json`](https://crates.io/crates/serde_json) 1, [`anyhow`](https://crates.io/crates/anyhow) 1

## Getting Started

### Prerequisites

- [Rust toolchain](https://rustup.rs/) (`rustc` and `cargo`)
- Optional: [`micro`](https://micro-editor.github.io/) installed in your `PATH` to open and edit notes with `Enter`

### Build & Run

Run against the bundled demo vault:

```bash
git clone https://github.com/JulianoJul/rustsidian.git
cd rustsidian
cargo run -- ./vault
```

Or pass any local Markdown vault path (defaults to the current directory if omitted):

```bash
cargo run -- /path/to/your/vault
```

You can also use the included `Makefile` targets:

```bash
make build
make test
make run VAULT=./vault
```

### Run Unit Tests

```bash
cargo test
```

## Project Structure

```text
rustsidian/
├── src/
│   ├── main.rs       # Async Tokio entrypoint, terminal lifecycle, and editor handoff
│   ├── notes.rs      # Vault scanner, wikilink/Markdown link parser, and backlinks
│   ├── graph.rs      # Undirected knowledge graph and CircleLayout geometry
│   ├── app.rs        # Application state, filtering, note creation, and key handling
│   ├── ui.rs         # Ratatui split-pane Notes list, Graph canvas, and status bar
│   └── legacy.rs     # Reference force-directed graph layout implementation
├── vault/            # 18-note sample Zettelkasten vault
├── Cargo.toml
└── Makefile
```
