//! The game's numbers, as Ability.slot reports them. The board's columns and a
//! seat's picks use the same numbers for the ability keys.

/// The ultimate's key; the keys before it are the regular ones.
pub const ULTIMATE: usize = 3;

/// Holds a weapon's alternate fire.
pub const ALTERNATE: i32 = 20;

pub const ABILITY_SLOTS: [usize; 4] = [0, 1, 2, ULTIMATE];

/// Every key but the ultimate's.
pub const REGULAR_ABILITIES: usize = ABILITY_SLOTS.len() - 1;
