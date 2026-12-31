//! Takes settings out of the file, one line each. The comments above may be about
//! more than that setting, so they stay.

use std::ops::Range;

use toml_edit::{Document, Item, TableLike};

/// Returns the file without the settings of a table that `is_it` picks by name, or
/// `None` if they share their line with others.
pub fn erase(text: &str, path: &[&str], is_it: impl Fn(&str) -> bool) -> Option<String> {
    let document = Document::parse(text).ok()?;
    let mut table: &dyn TableLike = document.as_table();
    for key in path {
        let item = table.get(key)?;
        if item.is_inline_table() {
            return None;
        }
        table = item.as_table_like()?;
    }
    let settings = table
        .iter()
        .filter(|(name, item)| item.is_value() && is_it(name));
    let lines = settings.map(|(_, item)| lines(text, item));
    let mut lines = lines.collect::<Option<Vec<_>>>()?;
    lines.sort_by_key(|line| line.start);
    let mut rest = text.to_string();
    for line in lines.into_iter().rev() {
        rest.replace_range(line, "");
    }
    Some(rest)
}

/// From the start of the line with the name to the end of the one where the value ends.
fn lines(text: &str, item: &Item) -> Option<Range<usize>> {
    let value = item.span()?;
    let start = text[..value.start].rfind('\n').map_or(0, |at| at + 1);
    let end = text[value.end..].find('\n');
    Some(start..end.map_or(text.len(), |at| value.end + at + 1))
}

#[cfg(test)]
#[path = "../../tests/config/erase.rs"]
mod tests;
