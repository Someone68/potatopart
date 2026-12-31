use color_eyre::Result;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use livedisk::PhysicalDisk;
use ratatui::{DefaultTerminal, widgets::TableState};

#[derive(Debug)]
pub struct App {
    exit: bool,
    pub(crate) disks: Vec<PhysicalDisk>,
    pub(crate) disk_state: TableState,
}

impl App {
    pub(crate) fn new() -> Self {
        let disks: Vec<PhysicalDisk> = livedisk::enumerate().expect("failed to find disks");
        Self {
            exit: false,
            disks,
            disk_state: TableState::default().with_selected(0),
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

    fn exit(&mut self) {
        self.exit = true;
    }
}
