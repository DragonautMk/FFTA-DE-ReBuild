//! The page that turns mods on and off. The frontend owns the list and applies it.
use super::{Menu, Page, Row};

const LIMIT: usize = 64;
/// Rows are static, so the page uses the end of this list: `Mod(0)` is the last mod.
const ROWS: [Row; LIMIT + 2] = {
    let mut rows = [Row::Back; LIMIT + 2];
    let mut i = 0;
    while i < LIMIT {
        rows[i] = Row::Mod((LIMIT - 1 - i) as u8);
        i += 1;
    }
    rows[LIMIT] = Row::ApplyMods;
    rows
};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModEntry {
    pub title: String,
    /// Description, or why it cannot be used.
    pub details: String,
    pub enabled: bool,
}

#[derive(Default)]
pub(super) struct Mods {
    entries: Vec<ModEntry>,
    note: String,
}

impl Menu {
    /// `note` tells where mods go.
    pub fn set_mods(&mut self, mut entries: Vec<ModEntry>, note: String) {
        entries.truncate(LIMIT);
        self.mods = Mods { entries, note };
        if self.page == Page::Mods {
            self.selected = self.selected.min(self.rows().len() - 1);
        }
    }
    pub(super) fn mod_rows(&self) -> &'static [Row] {
        &ROWS[LIMIT - self.mods.entries.len()..]
    }
    /// Position in the frontend's list.
    pub(super) fn mod_index(&self, row: Row) -> Option<usize> {
        let Row::Mod(from_end) = row else { return None };
        self.mods.entries.len().checked_sub(usize::from(from_end) + 1)
    }
    pub(super) fn mod_entry(&self, row: Row) -> Option<&ModEntry> {
        self.mods.entries.get(self.mod_index(row)?)
    }
    /// Line at the foot of the page: the outcome of the last operation, or the selected mod.
    pub(super) fn mods_text(&self) -> &str {
        Some(self.session_message.as_str()).filter(|text| !text.is_empty()).unwrap_or(self.mod_details())
    }
    pub(super) fn mod_details(&self) -> &str {
        let entry = self.rows().get(self.selected).and_then(|row| self.mod_entry(*row));
        entry.map(|entry| entry.details.as_str()).filter(|text| !text.is_empty()).unwrap_or(&self.mods.note)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AvConfig, MenuAction, MenuInput};

    #[test]
    fn mods_are_listed_in_order_and_confirm_asks_for_the_change() {
        let (mut menu, mut av) = (Menu::new(true, true), AvConfig::default());
        menu.open(Page::Mods);
        assert_eq!(menu.rows(), [Row::ApplyMods, Row::Back]);
        let entry = |title: &str, details: &str, enabled| ModEntry { title: title.into(), details: details.into(), enabled };
        menu.set_mods(vec![entry("First", "", true), entry("Second", "It is broken.", false)], "Folder: x".into());
        let titles: Vec<_> = menu.rows().iter().filter_map(|row| menu.mod_entry(*row)).map(|m| m.title.as_str()).collect();
        assert_eq!((titles, menu.rows().len()), (vec!["First", "Second"], 4));
        assert_eq!((menu.mods_text().to_string().as_str(), menu.handle(MenuInput::Confirm, &mut av)), ("Folder: x", Some(MenuAction::ToggleMod(0))));
        menu.handle(MenuInput::Down, &mut av);
        assert_eq!((menu.mods_text().to_string().as_str(), menu.handle(MenuInput::Confirm, &mut av)), ("It is broken.", Some(MenuAction::ToggleMod(1))));
        menu.handle(MenuInput::Down, &mut av);
        assert_eq!(menu.handle(MenuInput::Confirm, &mut av), Some(MenuAction::ApplyMods));
        menu.set_mods(vec![ModEntry::default(); 100], String::new());
        assert_eq!(menu.rows().len(), LIMIT + 2);
        menu.selected = 65;
        menu.set_mods(vec![], String::new());
        assert_eq!(menu.rows()[menu.selected], Row::Back);
    }
}
