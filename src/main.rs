use color_eyre::Result;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use livedisk::PhysicalDisk;
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, BorderType, Paragraph, Row, Table},
};

#[derive(Debug)]
pub struct App {
    exit: bool,
    disks: Vec<PhysicalDisk>,
}

const MUTED: Color = Color::DarkGray;
const ACCENT: Color = Color::Cyan;

impl App {
    fn new() -> Self {
        let disks: Vec<PhysicalDisk> = livedisk::enumerate().expect("failed to find disks");
        Self { exit: false, disks }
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

    fn draw(&mut self, frame: &mut Frame) {
        let [header, disksel, partsel, actions, footer] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Fill(1),
            Constraint::Fill(1),
            Constraint::Length(10),
            Constraint::Length(1),
        ])
        .areas(frame.area());

        frame.render_widget(panel("ptpart"), header);
        self.render_disksel(frame, disksel);
        frame.render_widget(panel("Partitions"), partsel);
        frame.render_widget(panel("Actions"), actions);
        frame.render_widget(Paragraph::new("q quit"), footer);
    }

    fn render_disksel(&mut self, frame: &mut Frame, area: Rect) {
        let header = Row::new(["Model", "Path", "Size", "Removable"]).style(Style::new().bold());
        let rows: Vec<_> = self.disks.iter().map(get_disk_row).collect();

        let widths = [
            Constraint::Percentage(50),
            Constraint::Percentage(40),
            Constraint::Percentage(10),
            Constraint::Length(10),
        ];

        let table = Table::new(rows, widths)
            .header(header)
            .column_spacing(2)
            .style(Color::White)
            .row_highlight_style(Style::new().on_white().fg(Color::Black).bold());

        frame.render_widget(table.block(panel("Disks")), area);
    }
}

fn get_disk_row(disk: &PhysicalDisk) -> Row<'_> {
    Row::new([
        disk.model.clone().unwrap_or(String::from("Unknown")),
        disk.device_path.clone(),
        livedisk::human_size(disk.size_bytes),
        match disk.removable {
            true => String::from("Yes"),
            false => String::from("No"),
        },
    ])
}

fn panel(title: &str) -> Block<'static> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(MUTED)
        .title(Line::from(format!("{title}")).fg(ACCENT).bold())
}
fn main() -> Result<()> {
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    compile_error!("ptpart only supports windows and linux.");

    color_eyre::install()?;
    let mut terminal = ratatui::init();
    let app_result = App::new().run(&mut terminal);
    ratatui::restore();
    app_result
}
