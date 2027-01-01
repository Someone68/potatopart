use crate::{app::App, segs::Segment};
use livedisk::{Partition, PhysicalDisk};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, BorderType, Paragraph, Row, Table},
};

const MUTED: Color = Color::DarkGray;
const ACCENT: Color = Color::Cyan;

impl App {
    pub(crate) fn draw(&mut self, frame: &mut Frame) {
        let [header, disksel, partsel, actions, footer] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Fill(1),
            Constraint::Fill(2),
            Constraint::Length(8),
            Constraint::Length(1),
        ])
        .areas(frame.area());

        frame.render_widget(panel("ptpart"), header);
        self.render_disksel(frame, disksel);
        self.render_partsel(frame, partsel);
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

        frame.render_stateful_widget(table.block(panel("Disks")), area, &mut self.disk_state);
    }

    fn render_partsel(&self, frame: &mut Frame, area: Rect) {
        let Some(disk) = self.selected_disk() else {
            frame.render_widget(
                Paragraph::new("No disk selected").block(panel("Partitions")),
                area,
            );
            return;
        };

        let note = self
            .disk_state
            .selected()
            .and_then(|i| self.disk_notes.get(i)?.as_deref());
        if let Some(note) = note {
            frame.render_widget(Paragraph::new(note).block(panel("Partitions")), area);
            return;
        }

        let segs = crate::segs::segments(&disk.partitions, disk.size_bytes);
        if segs.is_empty() {
            frame.render_widget(
                Paragraph::new("No partitions or existing filesystem(s) found.")
                    .block(panel("Partitions")),
                area,
            );
            return;
        }

        let header =
            Row::new(["Name", "Size", "Filesystem", "Mountpoints"]).style(Style::new().bold());

        let rows: Vec<_> = segs
            .into_iter()
            .map(|seg| match seg {
                Segment::Partition(p) => get_partition_row(p),
                Segment::Free { size, .. } => Row::new([
                    String::from("FREE SPACE"),
                    livedisk::human_size(size),
                    String::from("-"),
                    String::from("-"),
                ])
                .style(Color::Green),
            })
            .collect();

        let widths = [
            Constraint::Fill(1),
            Constraint::Length(12),
            Constraint::Length(12),
            Constraint::Fill(2),
        ];

        let table = Table::new(rows, widths)
            .header(header)
            .column_spacing(2)
            .style(Color::White)
            .block(panel("Partitions"));

        frame.render_widget(table, area);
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

fn get_partition_row(part: &Partition) -> Row<'_> {
    Row::new([
        part.name.clone(),
        livedisk::human_size(part.size_bytes),
        part.filesystem.clone().unwrap_or("-".into()),
        part.mount_point.clone().unwrap_or("-".into()),
    ])
}

fn panel(title: &str) -> Block<'static> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(MUTED)
        .title(Line::from(format!("{title}")).fg(ACCENT).bold())
}
