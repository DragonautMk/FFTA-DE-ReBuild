//! What the clan owns during a battle (`02001940`): potions and the like, and what its units can throw.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Second job of who has the Items command.
pub const ITEMS_JOB: u16 = 1;

/// The rows of the Items command: the ability and the item that it uses up, as `080CEDD0` and `08137878` pair them.
pub const USES: [(u16, u16); 14] = [
    (251, 362),
    (252, 363),
    (253, 364),
    (254, 365),
    (255, 366),
    (256, 375),
    (257, 369),
    (258, 370),
    (259, 371),
    (263, 373),
    (260, 372),
    (261, 367),
    (264, 374),
    (262, 368),
];

/// Most of one item that the clan can own.
const MOST: u8 = 99;

/// The item that an ability uses up.
pub fn used_by(ability: u16) -> Option<u16> {
    USES.iter().find(|row| row.0 == ability).map(|row| row.1)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Count {
    /// Also those that its units wear.
    pub owned: u8,
    pub worn: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stock(pub BTreeMap<u16, Count>);

impl Stock {
    /// How many are free, worn by nobody (`080CECFC`).
    pub fn free(&self, item: u16) -> u8 {
        self.0.get(&item).map_or(0, |count| count.owned.saturating_sub(count.worn))
    }

    /// `080CE348`
    pub fn gain(&mut self, item: u16) {
        if item != 0 {
            let count = self.0.entry(item).or_default();
            count.owned = (count.owned + 1).min(MOST);
        }
    }

    /// `080CE430`
    pub fn lose(&mut self, item: u16) {
        if let Some(count) = self.0.get_mut(&item) {
            count.owned = count.owned.saturating_sub(1);
        }
    }

    /// Somebody puts it on (`080CE56C`).
    pub fn wear(&mut self, item: u16) {
        if let Some(count) = self.0.get_mut(&item).filter(|count| count.worn < count.owned) {
            count.worn += 1;
        }
    }

    /// Somebody does not wear it any longer (`080CE56C`).
    pub fn take_off(&mut self, item: u16) {
        if let Some(count) = self.0.get_mut(&item) {
            count.worn = count.worn.saturating_sub(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worn_items_are_not_free() {
        let mut stock = Stock::default();
        stock.gain(7);
        stock.gain(7);
        stock.wear(7);
        assert_eq!(stock.free(7), 1);
        stock.lose(7);
        assert_eq!(stock.free(7), 0);
        stock.wear(7);
        stock.take_off(7);
        assert_eq!(stock.0[&7], Count { owned: 1, worn: 0 });
        stock.lose(8);
        assert_eq!(stock.free(8), 0);
    }
}
