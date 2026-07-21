use std::path::PathBuf;
use anyhow::Result;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::graph::{CircleLayout, Graph};
use crate::notes::{Note, Vault};

#[derive(PartialEq)]
pub enum Mode {
    Normal,
    Searching,
}

#[derive(PartialEq)]
pub enum Focus {
    List,
    Graph,
}

pub struct App {
    pub vault: Vault,
    pub graph: Graph,
    pub layout: CircleLayout,
    pub mode: Mode,
    pub focus: Focus,
    pub selected: usize,
    pub search: String,
    pub should_quit: bool,
}

impl App {
    pub fn new(vault_path: PathBuf) -> Result<Self> {
        let vault = Vault::load(&vault_path)?;
        let graph = Graph::from_notes(&vault.notes);
        let layout = CircleLayout::new(graph.nodes.len());

        Ok(Self {
            vault,
            graph,
            layout,
            mode: Mode::Normal,
            focus: Focus::List,
            selected: 0,
            search: String::new(),
            should_quit: false,
        })
    }

    pub fn filtered_notes(&self) -> Vec<&Note> {
        if self.search.is_empty() {
            self.vault.notes.iter().collect()
        } else {
            let q = self.search.to_lowercase();
            self.vault
                .notes
                .iter()
                .filter(|n| n.name.to_lowercase().contains(&q))
                .collect()
        }
    }

    pub fn selected_note(&self) -> Option<&Note> {
        self.filtered_notes().get(self.selected).copied()
    }

    pub fn selected_graph_index(&self) -> Option<usize> {
        self.selected_note()
            .and_then(|note| self.graph.index_of(&note.name))
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> Result<Option<PathBuf>> {
        match self.mode {
            Mode::Searching => match key.code {
                KeyCode::Esc => {
                    self.search.clear();
                    self.mode = Mode::Normal;
                }
                KeyCode::Enter => {
                    self.mode = Mode::Normal;
                }
                KeyCode::Char(c) => {
                    self.search.push(c);
                    self.reset_selection();
                }
                KeyCode::Backspace => {
                    self.search.pop();
                    self.reset_selection();
                }
                _ => {}
            },
            Mode::Normal => match key.code {
                KeyCode::Char('q') | KeyCode::Char('Q') => {
                    self.should_quit = true;
                }
                KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    self.should_quit = true;
                }
                KeyCode::Tab | KeyCode::Char('i') => {
                    self.focus = match self.focus {
                        Focus::List => Focus::Graph,
                        Focus::Graph => Focus::List,
                    };
                }
                KeyCode::Up => self.move_selection(-1),
                KeyCode::Down => self.move_selection(1),
                KeyCode::Enter if self.focus == Focus::List => {
                    return Ok(self.selected_note().map(|n| n.path.clone()));
                }
                KeyCode::Char('/') => {
                    self.mode = Mode::Searching;
                    self.search.clear();
                }
                KeyCode::Char('r') | KeyCode::Char('R') => {
                    self.refresh()?;
                }
                KeyCode::Char('n') | KeyCode::Char('N') => {
                    self.create_note()?;
                }
                _ => {}
            },
        }
        Ok(None)
    }

    fn move_selection(&mut self, delta: isize) {
        let len = self.filtered_notes().len();
        if len == 0 {
            return;
        }
        let new = self.selected as isize + delta;
        self.selected = new.clamp(0, (len - 1) as isize) as usize;
    }

    fn reset_selection(&mut self) {
        self.selected = 0;
    }

    fn create_note(&mut self) -> Result<()> {
        let name = format!("new-note-{}.md", self.vault.notes.len() + 1);
        std::fs::write(self.vault.path.join(&name), "")?;
        self.refresh()?;
        self.reset_selection();
        Ok(())
    }

    pub fn refresh(&mut self) -> Result<()> {
        self.vault = Vault::load(&self.vault.path)?;
        self.graph = Graph::from_notes(&self.vault.notes);
        self.layout = CircleLayout::new(self.graph.nodes.len());
        Ok(())
    }
}
