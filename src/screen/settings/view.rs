//! Draws the settings.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Stylize;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};

use super::rows::Row;
use super::{Around, Settings};
use crate::screen::hints::Hint;

pub const HINTS: [Hint; 7] = [
    ("↑↓", "choose"),
    ("←→", "change"),
    ("Enter", "write"),
    ("Backspace", "as usual"),
    ("PgUp PgDn", "page"),
    ("Esc", "back"),
    ("q", "close"),
];

/// The widest column with names.
const LABELS: u16 = 34;

pub fn draw(frame: &mut Frame, area: Rect, block: Block, settings: &Settings, around: Around) {
    let inside = block.inner(area);
    let labels = usize::from(LABELS.min(inside.width / 2));
    let mut lines = Vec::new();
    let mut chosen = 0;
    for row in settings.rows(around) {
        if let Some(title) = row.title {
            lines.extend([Line::default(), Line::from(title).bold()]);
        }
        let is_chosen = row.item == settings.selected;
        if is_chosen {
            chosen = lines.len();
        }
        lines.push(line(&row, is_chosen, labels));
    }
    // The chosen one stays in the middle, except near the ends.
    let height = usize::from(inside.height);
    let last = lines.len().saturating_sub(height);
    let above = chosen.saturating_sub(height / 2).min(last);
    let rows = Paragraph::new(lines).scroll((above as u16, 0));
    frame.render_widget(rows.block(block), area);
}

fn line<'a>(row: &Row, is_chosen: bool, labels: usize) -> Line<'a> {
    let marker = if is_chosen { "▸ " } else { "  " };
    let label = format!("{:<labels$} ", row.label);
    let value = Span::from(row.value.clone());
    Line::from(vec![
        marker.cyan(),
        if is_chosen {
            label.cyan()
        } else {
            label.into()
        },
        if row.is_usual { value.dim() } else { value },
        "  ".into(),
        row.note.dim(),
    ])
}

/// What the user is writing, if anything, and maybe what can be written.
pub fn typed<'a>(settings: &Settings, around: Around, helps: bool) -> Option<Line<'a>> {
    let text = settings.typing.as_ref()?;
    let rows = settings.rows(around);
    let row = rows.iter().find(|row| row.item == settings.selected)?;
    Some(Line::from(vec![
        Span::from(format!("{}: ", row.label)).bold(),
        Span::from(text.clone()),
        "█".cyan(),
        Span::from(if helps {
            format!("  {}", row.item.help())
        } else {
            String::new()
        })
        .dim(),
    ]))
}
