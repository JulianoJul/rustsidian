mod app;
mod graph;
mod legacy;
mod notes;
mod ui;

use std::io;
use std::path::PathBuf;
use std::process::Command;

use anyhow::Result;
use crossterm::event::KeyEvent;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use crossterm::ExecutableCommand;
use reratui::backend::CrosstermBackend;
use reratui::Terminal;

use app::App;

type TuiTerminal = Terminal<CrosstermBackend<io::Stdout>>;

#[tokio::main]
async fn main() -> Result<()> {
    let vault_path = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::current_dir().unwrap());

    let mut app = App::new(vault_path)?;
    let mut terminal = init_tui()?;
    let res = run_app(&mut terminal, &mut app).await;
    restore_tui(&mut terminal);

    if let Err(e) = res {
        eprintln!("Error: {e}");
    }

    Ok(())
}

fn init_tui() -> Result<TuiTerminal> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    stdout.execute(EnterAlternateScreen)?;
    Ok(Terminal::new(CrosstermBackend::new(stdout))?)
}

fn restore_tui(terminal: &mut TuiTerminal) {
    let _ = disable_raw_mode();
    let _ = terminal.backend_mut().execute(LeaveAlternateScreen);
    let _ = terminal.show_cursor();
}

fn suspend_tui(terminal: &mut TuiTerminal) -> Result<()> {
    disable_raw_mode()?;
    terminal.backend_mut().execute(LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}

fn resume_tui(terminal: &mut TuiTerminal) -> Result<()> {
    enable_raw_mode()?;
    terminal.backend_mut().execute(EnterAlternateScreen)?;
    terminal.clear()?;
    Ok(())
}

async fn run_app(terminal: &mut TuiTerminal, app: &mut App) -> Result<()> {
    loop {
        terminal.draw(|f| ui::render(f, app))?;

        let key = read_key().await;
        if let Some(key) = key {
            if let Some(path) = app.handle_key(key)? {
                suspend_tui(terminal)?;
                let status = Command::new("micro").arg(&path).status();
                resume_tui(terminal)?;
                match status {
                    Ok(_) => app.refresh()?,
                    Err(e) => eprintln!("micro error: {e}"),
                }
            }
            if app.should_quit {
                break;
            }
        }
    }
    Ok(())
}

async fn read_key() -> Option<KeyEvent> {
    tokio::task::spawn_blocking(|| loop {
        if let Ok(crossterm::event::Event::Key(key)) = crossterm::event::read() {
            return Some(key);
        }
    })
    .await
    .ok()
    .flatten()
}
