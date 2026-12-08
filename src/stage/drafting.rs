use modlock::prelude::*;

use super::{hide_pickers, Preparing, Shared, Stage};
use crate::draft::{Draft, Phase, Spot};
use crate::ui::{paint_draft, Cues, TooltipHelpers};

/// The draft: the board's preview, then the picks.
pub struct Drafting {
    draft: Draft,
    cues: Cues,
    helpers: TooltipHelpers,
}

impl Drafting {
    pub fn new(draft: Draft, cues: Cues, helpers: TooltipHelpers) -> Drafting {
        Drafting {
            draft,
            cues,
            helpers,
        }
    }

    pub fn frame(mut self, shared: &mut Shared) -> Stage {
        let now = shared.now;
        shared.match_hold.hold();
        self.follow_leavers(now);
        hide_pickers(shared);
        self.helpers.frame(now);
        shared.hero_hold.hold_seats(&self.draft.seats);

        // The preview ends on time, or once every person still seated is ready,
        // which is at once when no person drafts.
        if self.draft.phase == Phase::Preview {
            if now >= self.draft.deadline {
                self.draft.start(now);
            } else {
                self.draft.start_if_ready(now);
            }
        }
        // A turn that runs out picks at random; the board and the order show it.
        if self.draft.phase == Phase::Picking && now >= self.draft.deadline {
            self.draft.pick_random(now, &mut shared.rng);
        }
        self.cues.follow(&self.draft, now);
        if self.draft.phase != Phase::Done {
            paint_draft(&mut shared.people, &self.draft, now, &self.helpers.tips());
            return Stage::Drafting(self);
        }

        self.cues.end();
        self.helpers.remove();
        paint_draft(&mut shared.people, &self.draft, now, &self.helpers.tips());
        Stage::Preparing(Preparing::new(self.draft, self.helpers, now))
    }

    /// A seat whose person is away is picked for; one back gets their seat again.
    /// A seat's bot joins only after the draft, so it has no connection during it.
    fn follow_leavers(&mut self, now: f64) {
        let roster = players();
        self.draft.follow_slots(&roster);
        for index in 0..self.draft.seats.len() {
            let seat = &self.draft.seats[index];
            if seat.is_bot() {
                continue;
            }
            let own = roster.iter().find(|connection| seat.belongs_to(connection));
            let here = own.is_some_and(|connection| connection.ready);
            match (seat.away, here) {
                (false, false) => self.draft.leave(index, now),
                (true, true) => self.draft.rejoin(index, now),
                _ => {}
            }
        }
    }

    /// A press on the board's Ready, which ends one's study of it.
    pub fn ready(&mut self, connection: &Connection, now: f64) {
        if self.draft.phase != Phase::Preview {
            return;
        }
        if let Some(seat) = self.draft.seat_index_of(connection) {
            self.draft.mark_ready(seat, now);
        }
    }

    /// A press on a bot's seat by one with none, who drafts on from where the bot stood.
    pub fn take_seat(&mut self, connection: &Connection, index: usize, now: f64) {
        if self.draft.take_seat(index, connection, now) {
            log!("draft: {} took the bot's seat {index}", connection.name);
        } else {
            self.cues.refuse(connection.player);
        }
    }

    /// A press on a key of one's own seat, which reorders one's regular keys.
    pub fn swap(&mut self, connection: &Connection, slot: usize) {
        if self.draft.phase == Phase::Done {
            return;
        }
        if let Some(seat) = self.draft.seat_index_of(connection) {
            self.draft.swap(seat, slot);
        }
    }

    /// On one's turn a press picks; at any other time of the board it pings the
    /// spot for one's team. The game's error sound answers a refused press.
    pub fn press(&mut self, connection: &Connection, spot: Spot, now: f64) {
        let draft = &mut self.draft;
        if draft.phase == Phase::Done {
            return;
        }
        let done = draft.seat_index_of(connection).is_some_and(|seat| {
            if draft.current() == Some(seat) {
                draft.pick(seat, spot, now)
            } else {
                draft.ping(seat, spot)
            }
        });
        if !done {
            self.cues.refuse(connection.player);
        }
    }
}
