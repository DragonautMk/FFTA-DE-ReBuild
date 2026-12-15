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
/// The values that mods set differently take the place of the list.
const CONFLICT_ROWS: [Row; LIMIT + 1] = {
    let mut rows = [Row::Back; LIMIT + 1];
    let mut i = 0;
    while i < LIMIT {
        rows[i] = ROWS[i];
        i += 1;
    }
    rows
};
/// Below the list, also when it is empty.
pub(super) const ACTIONS: [Row; 7] = [Row::ModProfile, Row::ApplyMods, Row::AddMod, Row::UpdateMods, Row::CheckMods, Row::ModsFolder, Row::Back];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModEntry {
    pub title: String,
    /// Description, or why it cannot be used. One fact for each line.
    pub details: String,
    pub enabled: bool,
    /// An earlier version can be brought back.
    pub previous: bool,
    /// It needs other mods that are not active.
    pub lacks: bool,
    /// It sets some values differently from other active mods.
    pub conflicts: bool,
    pub options: Vec<ModOption>,
}

/// Something that a mod lets the player choose.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModOption {
    pub name: String,
    pub choices: Vec<String>,
    pub chosen: usize,
}

/// A value that several mods set, and who wins.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModConflict {
    pub title: String,
    /// What each mod sets, one for each line.
    pub details: String,
    pub mods: Vec<String>,
    /// The mod that the player chose, or the load order.
    pub winner: Option<usize>,
}

#[derive(Default)]
pub(super) struct Mods {
    entries: Vec<ModEntry>,
    note: String,
    /// Mods with a later version, and whether the game looks for them when it starts.
    updates: usize,
    automatic: bool,
    /// Sets of mods with their own progress; the first one has no name.
    profiles: Vec<String>,
    profile: usize,
    /// What happened at startup, until the game closes.
    notice: String,
    /// What is ready to be installed, and what the player should know about it.
    ready: Option<(String, String)>,
    /// What the player decides now, and the place of the mod it is about.
    conflicts: Option<(usize, Vec<ModConflict>)>,
}

impl Menu {
    /// `note` tells where mods go.
    pub fn set_mods(&mut self, mut entries: Vec<ModEntry>, note: String) {
        entries.truncate(LIMIT);
        (self.mods.entries, self.mods.note) = (entries, note);
        if self.page == Page::Mods {
            self.selected = self.selected.min(self.rows().len() - 1);
        }
    }
    pub fn set_mod_updates(&mut self, updates: usize, automatic: bool) {
        (self.mods.updates, self.mods.automatic) = (updates, automatic);
    }
    pub fn set_mod_profiles(&mut self, names: Vec<String>, active: usize) {
        (self.mods.profiles, self.mods.profile) = (names, active);
    }
    pub fn set_mod_notice(&mut self, notice: String) {
        self.mods.notice = notice;
    }
    /// The most values that fit the page.
    pub const MOD_CONFLICTS: usize = LIMIT;
    /// Show the values of one mod that others set too, in place of the list.
    pub fn set_mod_conflicts(&mut self, index: usize, mut conflicts: Vec<ModConflict>) {
        conflicts.truncate(LIMIT);
        if self.mods.conflicts.is_none() {
            self.selected = 0;
        }
        self.mods.conflicts = Some((index, conflicts)).filter(|(_, conflicts)| !conflicts.is_empty());
        self.selected = self.selected.min(self.mod_rows().len() - 1);
    }
    /// The mod whose values are shown.
    pub fn mod_in_conflict(&self) -> Option<usize> {
        self.mods.conflicts.as_ref().map(|(index, _)| *index)
    }
    /// Back to the list, if the page shows something else.
    pub(super) fn leave_mod_conflicts(&mut self) -> bool {
        let Some((index, _)) = self.mods.conflicts.take() else { return false };
        self.select_mod(index);
        true
    }
    fn mod_conflict(&self, row: Row) -> Option<(usize, &ModConflict)> {
        let Row::Mod(from_end) = row else { return None };
        let (_, conflicts) = self.mods.conflicts.as_ref()?;
        let index = conflicts.len().checked_sub(usize::from(from_end) + 1)?;
        Some((index, &conflicts[index]))
    }
    pub(super) fn mod_choice_index(&self, row: Row) -> usize {
        self.mod_conflict(row).and_then(|(_, conflict)| conflict.winner).map_or(0, |winner| winner + 1)
    }
    /// A download that waits for the player's answer, or none.
    pub fn set_mod_ready(&mut self, ready: Option<(String, String)>) {
        self.mods.ready = ready;
        self.leave_mod_conflicts();
        if self.page == Page::Mods && self.mods.ready.is_some() {
            self.selected = self.rows().iter().position(|row| *row == Row::AddMod).unwrap_or(self.selected);
        }
    }
    pub(super) fn add_choices(&self) -> Vec<(&'static str, MenuAction)> {
        match self.mods.ready {
            Some(_) => vec![("Install", MenuAction::InstallMod), ("Do not install", MenuAction::CancelMod)],
            None => Vec::new(),
        }
    }
    fn profile_name(&self, index: usize) -> String {
        self.mods.profiles.get(index).filter(|name| !name.is_empty()).cloned().unwrap_or_else(|| self.tr("Default profile").into())
    }
    pub(super) fn mod_profile(&self) -> usize {
        self.mods.profile
    }
    /// The profiles, then what can be done with them.
    pub(super) fn profile_choices(&self) -> Vec<(String, MenuAction)> {
        let mut choices: Vec<_> = (0..self.mods.profiles.len().max(1)).map(|i| (self.profile_name(i), MenuAction::UseModProfile(i as u8))).collect();
        choices.push((self.tr("New profile with these mods").into(), MenuAction::NewModProfile));
        if self.mods.profile > 0 {
            choices.push((self.tr("Remove this profile").into(), MenuAction::RemoveModProfile));
        }
        choices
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
            Row::AddMod => self.mods.ready.as_ref().map(|(mods, _)| self.tr_format("Install {mods}", &[("mods", mods.clone())])),
            _ if self.mods.conflicts.is_some() => self.mod_conflict(row).map(|(_, conflict)| conflict.title.clone()),
            _ => self.mod_entry(row).map(|entry| entry.title.clone()),
        }
    }
    pub(super) fn mod_value(&self, row: Row) -> Option<String> {
        let switch = |on: bool| if on { "ON" } else { "OFF" }.to_string();
        match row {
            Row::ModProfile => Some(self.profile_name(self.mods.profile)),
            Row::CheckMods => Some(switch(self.mods.automatic)),
            _ if self.mods.conflicts.is_some() => {
                let winner = |(_, conflict): (usize, &ModConflict)| conflict.winner.and_then(|at| conflict.mods.get(at).cloned()).unwrap_or_else(|| self.tr("Load order").into());
                self.mod_conflict(row).map(winner)
            }
            _ => self.mod_entry(row).map(|entry| switch(entry.enabled)),
        }
    }
    pub(super) fn mod_rows(&self) -> &'static [Row] {
        match &self.mods.conflicts {
            Some((_, conflicts)) => &CONFLICT_ROWS[LIMIT - conflicts.len()..],
            None => &ROWS[LIMIT - self.mods.entries.len()..],
        }
    }
    /// Position in the frontend's list.
    pub(super) fn mod_index(&self, row: Row) -> Option<usize> {
        let Row::Mod(from_end) = row else { return None };
        self.mods.entries.len().checked_sub(usize::from(from_end) + 1)
    }
    pub(super) fn mod_entry(&self, row: Row) -> Option<&ModEntry> {
        self.mods.entries.get(self.mod_index(row)?)
    }
    /// What can be done with a mod. The active
    /// mods come first in the list, in load order.
    pub(super) fn mod_choices(&self, row: Row) -> Vec<(String, MenuAction)> {
        if self.mods.conflicts.is_some() {
            let Some((index, conflict)) = self.mod_conflict(row) else { return Vec::new() };
            let names = std::iter::once(self.tr("Load order").to_string()).chain(conflict.mods.iter().cloned());
            return names.enumerate().map(|(at, name)| (name, MenuAction::ChooseModWinner(index as u8, at.checked_sub(1).map(|at| at as u8)))).collect();
        }
        let Some((index, entry)) = self.mod_index(row).zip(self.mod_entry(row)) else { return Vec::new() };
        let active = self.mods.entries.iter().filter(|entry| entry.enabled).count();
        let number = index as u8;
        let mut choices: Vec<_> = self.mod_actions(index, entry, active).into_iter().map(|(text, action)| (self.tr(text).to_string(), action)).collect();
        // Turning it on or off stays first.
        let mut options = Vec::new();
        for (option, known) in entry.options.iter().enumerate() {
            let others = known.choices.iter().enumerate().filter(|(at, _)| *at != known.chosen);
            options.extend(others.map(|(at, choice)| (format!("{}: {choice}", known.name), MenuAction::ChooseModOption(number, option as u8, at as u8))));
        }
        choices.splice(1..1, options);
        choices
    }
    fn mod_actions(&self, index: usize, entry: &ModEntry, active: usize) -> Vec<(&'static str, MenuAction)> {
        let number = index as u8;
        let mut choices = vec![(if entry.enabled { "Turn off" } else { "Turn on" }, MenuAction::ToggleMod(number))];
        if entry.enabled && index > 0 {
            choices.push(("Load earlier", MenuAction::MoveMod(number, false)));
        }
        if entry.enabled && index + 1 < active {
            choices.push(("Load later", MenuAction::MoveMod(number, true)));
        }
        if entry.conflicts {
            choices.push(("Choose who wins", MenuAction::ShowModConflicts(number)));
        }
        if entry.lacks {
            choices.push(("Get what it needs", MenuAction::CompleteMod(number)));
        }
        if entry.previous {
            choices.push(("Previous version", MenuAction::RestoreMod(number)));
        }
        choices.push(("Remove", MenuAction::RemoveMod(number)));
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
    /// For the first page, so that what happened at startup is not missed.
    pub(super) fn mod_updates_notice(&self) -> String {
        match self.mods.updates {
            _ if !self.mods.notice.is_empty() => self.mods.notice.clone(),
            0 => String::new(),
            count => self.tr_format("Mod updates available: {count}. See System > Mods.", &[("count", count.to_string())]),
        }
    }
    pub(super) fn mod_details(&self) -> &str {
        let row = self.rows().get(self.selected);
        if let Some((_, details)) = self.mods.ready.as_ref().filter(|_| row == Some(&Row::AddMod)) {
            return details;
        }
        if self.mods.conflicts.is_some() {
            return row.and_then(|row| self.mod_conflict(*row)).map_or("", |(_, conflict)| conflict.details.as_str());
        }
        let entry = row.and_then(|row| self.mod_entry(*row));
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
        let entry = |title: &str, details: &str, enabled| ModEntry { title: title.into(), details: details.into(), enabled, previous: title == "Second", lacks: title == "Third", ..Default::default() };
        menu.set_mods(vec![entry("First", "", true), entry("Second", "It is broken.", false)], "Folder: x".into());
        let titles: Vec<_> = menu.rows().iter().filter_map(|row| menu.mod_entry(*row)).map(|m| m.title.as_str()).collect();
        assert_eq!((titles, menu.rows().len()), (vec!["First", "Second"], 2 + ACTIONS.len()));
        assert_eq!((menu.mods_text().as_str(), menu.handle(MenuInput::Confirm, &mut av)), ("Folder: x", None));
        assert_eq!(menu.handle(MenuInput::Confirm, &mut av), Some(MenuAction::ToggleMod(0)));
        menu.handle(MenuInput::Down, &mut av);
        assert_eq!((menu.mods_text().as_str(), menu.handle(MenuInput::Confirm, &mut av)), ("It is broken.", None));
        menu.handle(MenuInput::Down, &mut av);
        assert_eq!(menu.handle(MenuInput::Confirm, &mut av), Some(MenuAction::RestoreMod(1)));
        menu.handle(MenuInput::Down, &mut av);
        // Profiles: the two there are, a new one, and the removal of one with a name.
        menu.set_mod_profiles(vec![String::new(), "Hard".into()], 1);
        assert_eq!((menu.mod_value(Row::ModProfile).as_deref(), menu.handle(MenuInput::Confirm, &mut av)), (Some("Hard"), None));
        menu.handle(MenuInput::Up, &mut av);
        assert_eq!(menu.handle(MenuInput::Confirm, &mut av), Some(MenuAction::UseModProfile(0)));
        let actions: Vec<_> = menu.profile_choices().into_iter().map(|(_, action)| action).collect();
        assert_eq!(actions[2..], [MenuAction::NewModProfile, MenuAction::RemoveModProfile]);
        menu.handle(MenuInput::Down, &mut av);
        assert_eq!(menu.handle(MenuInput::Confirm, &mut av), Some(MenuAction::ApplyMods));
        menu.handle(MenuInput::Down, &mut av);
        assert_eq!(menu.handle(MenuInput::Confirm, &mut av), Some(MenuAction::AddMod));
        menu.handle(MenuInput::Down, &mut av);
        assert_eq!(menu.handle(MenuInput::Confirm, &mut av), Some(MenuAction::CheckModUpdates));
        menu.set_mod_updates(2, true);
        assert_eq!(menu.mod_updates_notice(), "Mod updates available: 2. See System > Mods.");
        assert_eq!((menu.mod_updates_label().as_str(), menu.mod_value(Row::CheckMods).as_deref()), ("Install updates: 2", Some("ON")));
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
        assert_eq!([choices(&menu, 0), choices(&menu, 1), choices(&menu, 2)], [3, 4, 3]);
        assert_eq!(menu.mod_choices(menu.rows()[2])[1].1, MenuAction::CompleteMod(2));
        // A download waits for an answer, and the cursor goes there.
        menu.set_mod_ready(Some(("Hats 1.0".into(), "New hats".into())));
        assert_eq!((menu.mod_label(Row::AddMod).as_deref(), menu.mods_text().as_str()), (Some("Install Hats 1.0"), "New hats"));
        assert_eq!(menu.handle(MenuInput::Confirm, &mut av), None);
        assert_eq!(menu.handle(MenuInput::Confirm, &mut av), Some(MenuAction::InstallMod));
        menu.set_mod_ready(None);
        assert_eq!(menu.handle(MenuInput::Confirm, &mut av), Some(MenuAction::AddMod));
        // An option offers the other choices. The values in conflict take the place of the list.
        let options = vec![ModOption { name: "Level".into(), choices: vec!["Easy".into(), "Hard".into()], chosen: 1 }];
        menu.set_mods(vec![ModEntry::default(), ModEntry { enabled: true, conflicts: true, options, ..Default::default() }], String::new());
        let choices = menu.mod_choices(menu.rows()[1]);
        assert_eq!(choices[1], ("Level: Easy".to_string(), MenuAction::ChooseModOption(1, 0, 0)));
        assert!(choices.iter().any(|(_, action)| *action == MenuAction::ShowModConflicts(1)));
        let conflict = ModConflict { title: "price".into(), details: "A: 1".into(), mods: vec!["A".into(), "B".into()], winner: Some(1) };
        menu.set_mod_conflicts(1, vec![conflict.clone(), conflict]);
        assert_eq!((menu.rows().len(), menu.mods_text().as_str(), menu.mod_value(menu.rows()[0]).as_deref()), (3, "A: 1", Some("B")));
        assert_eq!(menu.handle(MenuInput::Confirm, &mut av), None);
        menu.handle(MenuInput::Up, &mut av);
        assert_eq!(menu.handle(MenuInput::Confirm, &mut av), Some(MenuAction::ChooseModWinner(0, Some(0))));
        assert_eq!(menu.handle(MenuInput::Cancel, &mut av), None);
        assert_eq!((menu.page, menu.rows().len(), menu.selected), (Page::Mods, 2 + ACTIONS.len(), 1));
        menu.set_mods(vec![ModEntry::default(); 100], String::new());
        assert_eq!(menu.rows().len(), LIMIT + ACTIONS.len());
        menu.selected = LIMIT + ACTIONS.len() - 1;
        menu.set_mods(vec![], String::new());
        assert_eq!(menu.rows()[menu.selected], Row::Back);
    }
}
