//! The door: the game's actions, the engine's six moves and `Travel`,
//! which takes a move between two stages that no part of the template
//! declares ([`super::door`]). `shuyi new` wrote it because this game's
//! flow has such a move; its README lists them. `files/keymap.ron` binds
//! `Travel` like every other action, and the player rebinds it.
//!
//! The menus take the six moves for their own ([`ActionSet::ui`]);
//! `Travel` is no menu's.

use shuyi::assets::keymap::{Chord, Key};
use shuyi::prelude::{ActionSet, UiAction};

/// Everything a player of the game can ask for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Action {
    /// Move up (a menu's focus, a cursor, a piece).
    Up,
    /// Move down.
    Down,
    /// Move left.
    Left,
    /// Move right.
    Right,
    /// Confirm, choose.
    Confirm,
    /// Cancel, go back.
    Cancel,
    /// Go through the door to the next stage.
    Travel,
}

/// The keys every keymap has on top of its own: plain `Escape` cancels.
const FIXED_KEYS: [(Chord, Action); 1] = [(Chord::plain(Key::Escape), Action::Cancel)];

impl ActionSet for Action {
    /// No two actions share a key.
    type Group = ();

    const ALL: &'static [Self] = &[
        Self::Up,
        Self::Down,
        Self::Left,
        Self::Right,
        Self::Confirm,
        Self::Cancel,
        Self::Travel,
    ];

    fn name(self) -> &'static str {
        match self {
            Self::Up => "Up",
            Self::Down => "Down",
            Self::Left => "Left",
            Self::Right => "Right",
            Self::Confirm => "Confirm",
            Self::Cancel => "Cancel",
            Self::Travel => "Travel",
        }
    }

    /// The four moves repeat while held.
    fn is_repeatable(self) -> bool {
        matches!(self, Self::Up | Self::Down | Self::Left | Self::Right)
    }

    /// Each must keep a key: the game can't be played without one.
    fn is_required(self) -> bool {
        true
    }

    fn is_rebindable(self) -> bool {
        true
    }

    fn group(self) {}

    fn ui(self) -> Option<UiAction> {
        match self {
            Self::Up => Some(UiAction::Up),
            Self::Down => Some(UiAction::Down),
            Self::Left => Some(UiAction::Left),
            Self::Right => Some(UiAction::Right),
            Self::Confirm => Some(UiAction::Confirm),
            Self::Cancel => Some(UiAction::Cancel),
            Self::Travel => None,
        }
    }

    fn fixed_keys() -> &'static [(Chord, Self)] {
        &FIXED_KEYS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_action_has_its_own_name_and_the_six_moves_are_the_menus() {
        for &action in Action::ALL {
            assert_eq!(Action::from_name(action.name()), Some(action));
        }
        for &ui in UiAction::ALL {
            assert_eq!(Action::for_ui(ui).and_then(Action::ui), Some(ui));
        }
        assert_eq!(Action::Travel.ui(), None);
    }
}
