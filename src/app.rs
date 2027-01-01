use color_eyre::Result;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use livedisk::PhysicalDisk;
use ratatui::{DefaultTerminal, widgets::TableState};

use crate::probe;

#[derive(Debug)]
pub struct App {
    exit: bool,
    pub(crate) disks: Vec<PhysicalDisk>,
    pub(crate) disk_state: TableState,
    pub(crate) disk_notes: Vec<Option<String>>,
}

impl App {
    pub(crate) fn new() -> Self {
        let disks: Vec<PhysicalDisk> = livedisk::enumerate().expect("failed to find disks");
        let disk_notes = disks
            .iter()
            .map(|disk| {
                if !disk.partitions.is_empty() {
                    return None;
                }
                match probe::whole_disk_fs(&disk.device_path) {
                    Ok(Some(fs)) => Some(format!(
                        "No partition table, but an existing {fs} filesystem was found."
                    )),
                    Ok(None) => None,
                    Err(e) => Some(format!("No partition table found.\nThere could be an existing filesystem, but ptpart failed:\n{e}")),
                }
            })
            .collect();

        Self {
            exit: false,
            disks,
            disk_state: TableState::default().with_selected(0),
            disk_notes,
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn handle_events(&mut self) -> Result<()> {
        match event::read()? {
            Event::Key(e) if e.kind == KeyEventKind::Press => self.handle_key_event(e),
            _ => Ok(()),
        }
    }

    fn handle_key_event(&mut self, e: KeyEvent) -> Result<()> {
        match e.code {
            KeyCode::Char('q') => self.exit(),
            KeyCode::Down | KeyCode::Char('j') => self.disk_state.select_next(),
            KeyCode::Up | KeyCode::Char('k') => self.disk_state.select_previous(),
            _ => {}
        }
        Ok(())
    }

    pub(crate) fn selected_disk(&self) -> Option<&PhysicalDisk> {
        self.disks.get(self.disk_state.selected()?)
    }

    fn exit(&mut self) {
        self.exit = true;
    }
}
