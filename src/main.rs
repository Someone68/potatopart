use color_eyre::Result;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Layout},
    widgets::{Block, Paragraph, Widget},
};

#[derive(Debug)]
pub struct App {
    exit: bool,
}

impl App {
    fn new() -> Self {
        Self { exit: false }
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
            _ => {}
        }
        Ok(())
    }

    fn exit(&mut self) {
        self.exit = true;
    }

    fn draw(&self, frame: &mut Frame) {
        let [header, disks, partinfo, footer] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Fill(1),
            Constraint::Length(10),
            Constraint::Length(1),
        ])
        .areas(frame.area());

        let [disksel, partsel] =
            Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
                .areas(disks);

        frame.render_widget(Block::bordered().title("ptpart"), header);
        frame.render_widget(Block::bordered().title("Disks"), disksel);
        frame.render_widget(Block::bordered().title("Partitions"), partsel);
        frame.render_widget(Block::bordered().title("Info"), partinfo);
        frame.render_widget(Paragraph::new("q quit"), footer);
    }
}

fn main() -> Result<()> {
    color_eyre::install()?;
    let mut terminal = ratatui::init();
    let app_result = App::new().run(&mut terminal);
    ratatui::restore();
    app_result
}
