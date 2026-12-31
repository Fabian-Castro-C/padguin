//! The keys at the bottom of the screen.

use ratatui::style::Stylize;
use ratatui::text::Line;

/// A key and what it does.
pub type Hint = (&'static str, &'static str);

const GAP: &str = "   ";

/// Takes as many lines as it needs, so that no key is ever missing. A key stays next
/// to what it does.
pub fn lines(hints: &[Hint], width: u16) -> Vec<Line<'static>> {
    let mut lines = vec![Line::default()];
    for &(key, does) in hints {
        let hint = Line::from(vec![key.cyan(), " ".into(), does.dim()]);
        let used = lines.last().map_or(0, Line::width);
        if used > 0 && used + GAP.len() + hint.width() > usize::from(width) {
            lines.push(Line::default());
        }
        if let Some(line) = lines.last_mut() {
            if line.width() > 0 {
                line.push_span(GAP);
            }
            line.extend(hint);
        }
    }
    lines
}

#[cfg(test)]
#[path = "../../tests/screen/hints.rs"]
mod tests;
