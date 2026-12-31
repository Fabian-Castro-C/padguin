//! Edits the text of the file without touching what the user wrote around it.

use toml_edit::{Item, Table, TableLike, Value, value};

use crate::protocol::buttons::Buttons;

/// Finds the table inside of these, or adds what is missing on the way.
pub fn table<'a>(
    parent: &'a mut dyn TableLike,
    path: &[&str],
) -> Result<&'a mut dyn TableLike, String> {
    let [key, rest @ ..] = path else {
        return Ok(parent);
    };
    let item = parent.entry(key).or_insert_with(|| {
        let mut new = Table::new();
        // One that only holds others has no header of its own.
        new.set_implicit(!rest.is_empty());
        Item::Table(new)
    });
    let inner = item
        .as_table_like_mut()
        .ok_or_else(|| format!("`{key}` is not a table in config.toml"))?;
    table(inner, rest)
}

/// The same, but only if it is there.
pub fn existing<'a>(parent: &'a mut dyn TableLike, path: &[&str]) -> Option<&'a mut dyn TableLike> {
    let [key, rest @ ..] = path else {
        return Some(parent);
    };
    existing(parent.get_mut(key)?.as_table_like_mut()?, rest)
}

/// Changes a value but not the comment after it.
pub fn put(table: &mut dyn TableLike, key: &str, new: impl Into<Value>) {
    let mut new = value(new);
    let old = table.get(key).and_then(Item::as_value);
    if let (Some(new), Some(old)) = (new.as_value_mut(), old) {
        *new.decor_mut() = old.decor().clone();
    }
    match table.get_mut(key) {
        Some(item) => *item = new,
        None => drop(table.insert(key, new)),
    }
}

/// Makes a button act like others, or gives it back its own job. The user may have
/// written its name in several ways.
pub fn assign(buttons: &mut dyn TableLike, button: Buttons, target: Option<&str>) {
    let names = buttons.iter().map(|(name, _)| name.to_string());
    let is_it = |name: &String| Buttons::parse(name) == Some(button);
    let mut names = names.filter(is_it).collect::<Vec<_>>().into_iter();
    if let Some(target) = target {
        let own = button.names().join("+");
        put(buttons, &names.next().unwrap_or(own), target);
    }
    names.for_each(|name| drop(buttons.remove(&name)));
}

/// The full name of every value in a table and in those inside of it.
pub fn names(table: &dyn TableLike) -> Vec<String> {
    let mut names = Vec::new();
    for (key, item) in table.iter() {
        match item.as_table_like() {
            Some(inner) => names.extend(self::names(inner).iter().map(|n| format!("{key}.{n}"))),
            None => names.push(key.to_string()),
        }
    }
    names
}
