//! The page that turns mods on and off. The frontend owns the list and applies it.
use super::{Menu, MenuAction, Page, Row};

const LIMIT: usize = 64;
/// Rows are static, so the page uses the end of this list: `Mod(0)` is the last mod.
const ROWS: [Row; LIMIT + ACTIONS.len()] = {
    let mut rows = [Row::Back; LIMIT + ACTIONS.len()];
    let mut i = 0;
    while i < LIMIT {
        rows[i] = Row::Mod((LIMIT - 1 - i) as u8);
        i += 1;
    }
    i = 0;
    while i < ACTIONS.len() {
        rows[LIMIT + i] = ACTIONS[i];
        i += 1;
    }
    rows
};
/// Below the list, also when it is empty.
pub(super) const ACTIONS: [Row; 6] = [Row::ApplyMods, Row::AddMod, Row::UpdateMods, Row::CheckMods, Row::ModsFolder, Row::Back];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModEntry {
    pub title: String,
    /// Description, or why it cannot be used. One fact for each line.
    pub details: String,
    pub enabled: bool,
}

#[derive(Default)]
pub(super) struct Mods {
    entries: Vec<ModEntry>,
    note: String,
    /// Mods with a later version, and whether the game looks for them when it starts.
    updates: usize,
    automatic: bool,
}

impl Menu {
    /// `note` tells where mods go.
    pub fn set_mods(&mut self, mut entries: Vec<ModEntry>, note: String) {
        entries.truncate(LIMIT);
        self.mods = Mods { entries, note, ..self.mods };
        if self.page == Page::Mods {
            self.selected = self.selected.min(self.rows().len() - 1);
        }
    }
    pub fn set_mod_updates(&mut self, updates: usize, automatic: bool) {
        (self.mods.updates, self.mods.automatic) = (updates, automatic);
    }
    /// The same row looks for updates, then installs them.
    pub(super) fn mod_updates_action(&self) -> MenuAction {
        if self.mods.updates > 0 { MenuAction::UpdateMods } else { MenuAction::CheckModUpdates }
    }
    fn mod_updates_label(&self) -> String {
        match self.mods.updates {
            0 => self.tr("Check for mod updates").into(),
            count => self.tr_format("Install updates: {count}", &[("count", count.to_string())]),
        }
    }
    /// Label of the rows that tell something about the mods.
    pub(super) fn mod_label(&self, row: Row) -> Option<String> {
        match row {
            Row::UpdateMods => Some(self.mod_updates_label()),
            _ => self.mod_entry(row).map(|entry| entry.title.clone()),
        }
    }
    pub(super) fn mod_value(&self, row: Row) -> Option<&'static str> {
        match row {
            Row::CheckMods => Some(if self.mods.automatic { "ON" } else { "OFF" }),
            _ => self.mod_entry(row).map(|entry| if entry.enabled { "ON" } else { "OFF" }),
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
    /// What can be done with a mod, when there is more than turning it on or off. The active
    /// mods come first in the list, in load order.
    pub(super) fn mod_choices(&self, row: Row) -> Vec<(&'static str, MenuAction)> {
        let Some((index, entry)) = self.mod_index(row).zip(self.mod_entry(row)) else { return Vec::new() };
        let active = self.mods.entries.iter().filter(|entry| entry.enabled).count();
        if !entry.enabled || active < 2 {
            return Vec::new();
        }
        let number = index as u8;
        let mut choices = vec![("Turn off", MenuAction::ToggleMod(number))];
        if index > 0 {
            choices.push(("Load earlier", MenuAction::MoveMod(number, false)));
        }
        if index + 1 < active {
            choices.push(("Load later", MenuAction::MoveMod(number, true)));
        }
        choices
    }
    /// Put the cursor on a mod that changed its place.
    pub fn select_mod(&mut self, index: usize) {
        if self.page == Page::Mods && index < self.mods.entries.len() {
            self.selected = index;
        }
    }
    /// Line at the foot of the page: the outcome of the last operation, or the selected mod.
    pub(super) fn mods_text(&self) -> String {
        Some(self.session_message.as_str()).filter(|text| !text.is_empty()).unwrap_or(self.mod_details()).replace('\n', " · ")
    }
    /// For the first page, so that updates found at startup are not missed.
    pub(super) fn mod_updates_notice(&self) -> String {
        match self.mods.updates {
            0 => String::new(),
            count => self.tr_format("Mod updates available: {count}. See System > Mods.", &[("count", count.to_string())]),
        }
    }
    pub(super) fn mod_details(&self) -> &str {
        let entry = self.rows().get(self.selected).and_then(|row| self.mod_entry(*row));
        entry.map(|entry| entry.details.as_str()).filter(|text| !text.is_empty()).unwrap_or(&self.mods.note)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AvConfig, MenuInput};

    #[test]
    fn mods_are_listed_in_order_and_confirm_asks_for_the_change() {
        let (mut menu, mut av) = (Menu::new(true, true), AvConfig::default());
        menu.open(Page::Mods);
        assert_eq!(menu.rows(), ACTIONS);
        let entry = |title: &str, details: &str, enabled| ModEntry { title: title.into(), details: details.into(), enabled };
        menu.set_mods(vec![entry("First", "", true), entry("Second", "It is broken.", false)], "Folder: x".into());
        let titles: Vec<_> = menu.rows().iter().filter_map(|row| menu.mod_entry(*row)).map(|m| m.title.as_str()).collect();
        assert_eq!((titles, menu.rows().len()), (vec!["First", "Second"], 2 + ACTIONS.len()));
        assert_eq!((menu.mods_text().as_str(), menu.handle(MenuInput::Confirm, &mut av)), ("Folder: x", Some(MenuAction::ToggleMod(0))));
        menu.handle(MenuInput::Down, &mut av);
        assert_eq!((menu.mods_text().as_str(), menu.handle(MenuInput::Confirm, &mut av)), ("It is broken.", Some(MenuAction::ToggleMod(1))));
        menu.handle(MenuInput::Down, &mut av);
        assert_eq!(menu.handle(MenuInput::Confirm, &mut av), Some(MenuAction::ApplyMods));
        menu.handle(MenuInput::Down, &mut av);
        assert_eq!(menu.handle(MenuInput::Confirm, &mut av), Some(MenuAction::AddMod));
        menu.handle(MenuInput::Down, &mut av);
        assert_eq!(menu.handle(MenuInput::Confirm, &mut av), Some(MenuAction::CheckModUpdates));
        menu.set_mod_updates(2, true);
        assert_eq!(menu.mod_updates_notice(), "Mod updates available: 2. See System > Mods.");
        assert_eq!((menu.mod_updates_label().as_str(), menu.mod_value(Row::CheckMods)), ("Install updates: 2", Some("ON")));
        assert_eq!(menu.handle(MenuInput::Confirm, &mut av), Some(MenuAction::UpdateMods));
        menu.handle(MenuInput::Down, &mut av);
        assert_eq!(menu.handle(MenuInput::Confirm, &mut av), Some(MenuAction::ToggleModChecks));
        menu.handle(MenuInput::Down, &mut av);
        assert_eq!(menu.handle(MenuInput::Confirm, &mut av), Some(MenuAction::OpenModsFolder));
        // With two active mods there is an order to choose.
        menu.set_mods(vec![entry("First", "", true), entry("Second", "", true), entry("Third", "", false)], String::new());
        menu.select_mod(1);
        assert_eq!(menu.handle(MenuInput::Confirm, &mut av), None);
        menu.handle(MenuInput::Down, &mut av);
        assert_eq!(menu.handle(MenuInput::Confirm, &mut av), Some(MenuAction::MoveMod(1, false)));
        let choices = |menu: &Menu, index: usize| menu.mod_choices(menu.rows()[index]).len();
        assert_eq!([choices(&menu, 0), choices(&menu, 1), choices(&menu, 2)], [2, 2, 0]);
        menu.set_mods(vec![ModEntry::default(); 100], String::new());
        assert_eq!(menu.rows().len(), LIMIT + ACTIONS.len());
        menu.selected = LIMIT + ACTIONS.len() - 1;
        menu.set_mods(vec![], String::new());
        assert_eq!(menu.rows()[menu.selected], Row::Back);
    }
}
