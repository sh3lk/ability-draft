use modlock::prelude::*;
use modlock::ui::sound;

use super::sounds::{Sound, COUNTDOWN_SECONDS, SCROLL_SECONDS};
use crate::draft::{Draft, Phase};
use crate::r#match::connected_people;

/// The length of a sound played whole.
const WHOLE: f32 = 0.0;

#[derive(Default)]
pub struct Cues {
    heard_picks: usize,
    /// None until the picks open.
    heard_turn: Option<usize>,
    /// The turn and the second last ticked.
    ticked: Option<(usize, u64)>,
}

impl Cues {
    pub fn start(&mut self) {
        *self = Cues::default();
        to_all(Sound::START, WHOLE);
    }

    pub fn end(&self) {
        to_all(Sound::END, WHOLE);
    }

    pub fn refuse(&self, player: Player) {
        sound(player, Sound::REFUSE, WHOLE);
    }

    pub fn follow(&mut self, draft: &Draft, now: f64) {
        self.play_picks(draft);
        if draft.phase != Phase::Picking {
            return;
        }
        let seat = draft
            .current_seat()
            .filter(|seat| !seat.is_bot() && !seat.away);
        let drafter = seat.and_then(|seat| seat.player());
        self.play_turn_start(draft.turn, drafter);
        self.play_countdown(draft, now, drafter);
    }

    fn play_picks(&mut self, draft: &Draft) {
        for taken in draft.history.iter().skip(self.heard_picks) {
            let seat = draft.seats.get(taken.seat).filter(|seat| !seat.is_bot());
            if let Some(picker) = seat.and_then(|seat| seat.player()) {
                let own = if taken.hero.is_some() {
                    Sound::OWN_HERO
                } else {
                    Sound::OWN_ABILITY
                };
                sound(picker, own, WHOLE);
            }
        }
        self.heard_picks = draft.history.len();
    }

    fn play_turn_start(&mut self, turn: usize, drafter: Option<Player>) {
        if self.heard_turn == Some(turn) {
            return;
        }
        // The first turn opens the picks; each later one scrolls the order.
        if self.heard_turn.is_some() {
            to_all(Sound::SCROLL, SCROLL_SECONDS);
        }
        self.heard_turn = Some(turn);
        if let Some(drafter) = drafter {
            sound(drafter, Sound::YOUR_TURN, WHOLE);
        }
    }

    fn play_countdown(&mut self, draft: &Draft, now: f64, drafter: Option<Player>) {
        let left = draft.seconds_left(now);
        let tick = Some((draft.turn, left));
        let Some(drafter) = drafter else {
            return;
        };
        if (1..=COUNTDOWN_SECONDS).contains(&left) && self.ticked != tick {
            self.ticked = tick;
            sound(drafter, Sound::TICK, WHOLE);
        }
    }
}

/// Once in each person's game, for them alone; cut after seconds when they are above 0, to keep only its start.
fn to_all(name: &str, seconds: f32) {
    for c in connected_people() {
        sound(c.player, name, seconds);
    }
}
