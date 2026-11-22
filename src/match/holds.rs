use std::collections::HashMap;

use modlock::console;
use modlock::prelude::*;

use crate::draft::Seat;

/// A person's hero waits with every button blocked: the server sees no key and
/// the hero stands. The seats' bots join only once the match runs, so no bot's
/// hero is held.
const EVERY_BUTTON: u64 = u64::MAX;
const NO_BUTTON: u64 = 0;

/// Keep a waiting hero safe and still while blocked: no damage, and no movement
/// the player's game would predict from the blocked keys.
const HELD_STATES: [&str; 2] = [
    "MODIFIER_STATE_INVULNERABLE",
    "MODIFIER_STATE_MOVEMENT_INPUT_DISABLED",
];

fn lift_states(entity: u32) {
    for state in HELD_STATES {
        hold_modifier_state(entity, state, Some(false));
    }
}

/// The lanes' and camps' units stay back while held; true is the game's own value.
fn set_spawns(enabled: bool) {
    console::apply(&[
        console::citadel_trooper_spawn_enabled().to(enabled),
        console::citadel_neutral_spawn_enabled().to(enabled),
    ]);
}

#[derive(Default)]
pub struct MatchHold {
    clock_held: bool,
    spawns_held: bool,
}

impl MatchHold {
    /// The match's timings start once the heroes take the field. match_clock has
    /// nothing until the world has a clock, so this is called every frame.
    pub fn hold(&mut self) {
        if !self.clock_held {
            if let Some(clock) = match_clock() {
                self.clock_held = true;
                hold_match_clock(Some(clock));
            }
        }
        if !self.spawns_held {
            set_spawns(false);
            self.spawns_held = true;
        }
    }

    pub fn release(&mut self) {
        if self.clock_held {
            hold_match_clock(None);
            self.clock_held = false;
        }
        if self.spawns_held {
            set_spawns(true);
            self.spawns_held = false;
        }
    }
}

/// The hero a hold was put on.
#[derive(PartialEq)]
struct HeldPawn {
    entity: u32,
    hero: u32,
    generation: u32,
}

#[derive(Default)]
pub struct HeroHold {
    /// By slot.
    held_pawns: HashMap<i32, HeldPawn>,
}

impl HeroHold {
    /// Again whenever the seat's hero entity or hero changes, as a drafted hero replaces the one it had.
    pub fn hold_seats(&mut self, seats: &[Seat]) {
        for seat in seats {
            let (Some(slot), Some(player)) = (seat.slot, seat.player()) else {
                continue;
            };
            let Some(pawn) = player.pawn().filter(|pawn| pawn.health > 0) else {
                continue;
            };
            // A player who joined again in the slot lost their block, so the
            // connection counts too.
            let held = HeldPawn {
                entity: pawn.entity,
                hero: pawn.hero,
                generation: pawn.generation,
            };
            if self.held_pawns.get(&slot) == Some(&held) {
                continue;
            }
            if player.block_input(EVERY_BUTTON) {
                for state in HELD_STATES {
                    hold_modifier_state(pawn.entity, state, Some(true));
                }
                self.held_pawns.insert(slot, held);
            }
        }
    }

    pub fn let_go(&mut self, player: Player) {
        player.block_input(NO_BUTTON);
        if let Some(held) = self.held_pawns.remove(&player.slot()) {
            lift_states(held.entity);
        }
    }

    /// A drafter who left keeps the holds on their hero, which outlives them.
    pub fn release_leftovers(&mut self) {
        for held in self.held_pawns.values() {
            lift_states(held.entity);
        }
        self.held_pawns.clear();
    }

    /// Lifts the input blocks, which a world change keeps, and forgets every hold.
    pub fn reset(&mut self) {
        for slot in self.held_pawns.keys() {
            Player::of(*slot).block_input(NO_BUTTON);
        }
        self.held_pawns.clear();
    }
}
