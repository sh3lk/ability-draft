use modlock::prelude::*;

use crate::draft::ABILITY_SLOTS;

/// One click on the ability bar may reach the mod twice: as Modlock's bar press
/// and as the game's own command, when the game finds an ability of the hero's
/// for the slot. Two from different ways within this long are the same click.
const SAME_CLICK_SECONDS: f64 = 0.5;

/// How a request to train reached the mod.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Way {
    Bar,
    Command,
}

impl Way {
    fn name(self) -> &'static str {
        match self {
            Way::Bar => "bar",
            Way::Command => "command",
        }
    }
}

/// A training sent for a slot, and whether a second way has answered for it.
struct Sent {
    slot: usize,
    way: Way,
    at: f64,
    paired: bool,
}

/// Trains or upgrades one person's drafted abilities for the game's own
/// commands, which the mod claims, and for clicks on the ability bar, which
/// Modlock reports: the game looks up the hero's own ability for a slot, so it
/// would buy the wrong one or nothing. Modlock's train_ability runs the game's
/// own upgrade on the ability the hero holds there, charging the unlock or the
/// points.
#[derive(Default)]
pub struct Training {
    last: Option<Sent>,
}

impl Training {
    /// Takes the arguments of trainorupgradeability, the key's number from 1, or of upgrade_ability, the slot's from 0.
    pub fn request(&mut self, player: Player, args: &str, first: usize, now: f64) {
        let digits = !args.is_empty() && args.bytes().all(|byte| byte.is_ascii_digit());
        let number = args.parse::<usize>().ok().filter(|_| digits);
        let slot = number.and_then(|number| number.checked_sub(first));
        if let Some(slot) = slot.filter(|slot| ABILITY_SLOTS.contains(slot)) {
            self.train(player, slot, Way::Command, now);
        }
    }

    /// Takes a click on the ability bar in slot.
    pub fn bar(&mut self, player: Player, slot: usize, now: f64) {
        if ABILITY_SLOTS.contains(&slot) {
            self.train(player, slot, Way::Bar, now);
        }
    }

    fn train(&mut self, player: Player, slot: usize, way: Way, now: f64) {
        // The other way's word for the same click trains nothing more.
        if let Some(last) = &mut self.last {
            let same_click = !last.paired
                && last.slot == slot
                && last.way != way
                && now - last.at < SAME_CLICK_SECONDS;
            if same_click {
                last.paired = true;
                return;
            }
        }
        self.last = Some(Sent {
            slot,
            way,
            at: now,
            paired: false,
        });
        let trained = player.train_ability(slot as u32);
        log!(
            "upgrade: {} {slot} of player {}: {}",
            way.name(),
            player.slot(),
            if trained { "trained" } else { "refused" }
        );
    }
}
