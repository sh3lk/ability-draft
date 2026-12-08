use modlock::prelude::*;
use modlock::ui::ability_bar_presses;

use super::{hide_pickers, Playing, Shared, Stage};
use crate::draft::Draft;
use crate::flow::AbilityDraft;
use crate::r#match::{grant, owns_keys, standing, start_on_ropes};
use crate::ui::{paint_draft, release_screens, Tips, TooltipHelpers};

/// How long the seats' bots wait for the tooltips' helpers to leave before they join anyway.
const HELPERS_LEAVE_SECONDS: f64 = 3.0;
const HERO_WAIT_SECONDS: f64 = 20.0;

/// The picks are over and the tooltips' helpers are leaving.
pub struct Preparing {
    draft: Draft,
    helpers: TooltipHelpers,
    since: f64,
}

impl Preparing {
    pub fn new(draft: Draft, helpers: TooltipHelpers, now: f64) -> Preparing {
        Preparing {
            draft,
            helpers,
            since: now,
        }
    }

    /// The helpers leave a frame or more after their removal; the match waits for that, up to HELPERS_LEAVE_SECONDS.
    pub fn frame(mut self, shared: &mut Shared) -> Stage {
        let now = shared.now;
        shared.match_hold.hold();
        self.draft.follow_slots(&players());
        hide_pickers(shared);
        if !self.helpers.gone() && now - self.since < HELPERS_LEAVE_SECONDS {
            paint_draft(&mut shared.people, &self.draft, now, &Tips::new());
            return Stage::Preparing(self);
        }
        Stage::Heroes(Heroes {
            draft: self.draft,
            since: now,
        })
    }

    /// A press on a bot's seat by one with none; the bot has not joined yet.
    pub fn take_seat(&mut self, connection: &Connection, index: usize, now: f64) {
        self.draft.take_seat(index, connection, now);
    }
}

/// The drafted heroes are taking the field.
pub struct Heroes {
    draft: Draft,
    since: f64,
}

impl Heroes {
    /// A seat whose hero never comes plays the hero it has.
    pub fn frame(mut self, shared: &mut Shared) -> Stage {
        let now = shared.now;
        shared.match_hold.hold();
        self.draft.follow_slots(&players());
        hide_pickers(shared);

        let mut all_standing = true;
        for seat in self.draft.seats.iter().filter(|seat| !seat.away) {
            let (Some(slot), Some(player)) = (seat.slot, seat.player()) else {
                continue;
            };
            let pawn = player.pawn();
            // A bot joined with its drafted hero, so it only has to stand.
            let wanted = seat.hero.filter(|_| !seat.is_bot());
            let missing =
                wanted.filter(|hero| pawn.as_ref().map(|pawn| pawn.hero) != Some(hero.id));
            if let Some(hero) = missing {
                all_standing = false;
                let person = shared.people.at_mut(slot);
                if person.is_some_and(|person| person.hero_ask_due(now)) {
                    let hero = SelectHero::HeroName(hero.name.to_owned());
                    player.select_hero(&hero, seat.team.number());
                }
            } else if !pawn.is_some_and(|pawn| standing(&pawn) && owns_keys(&player.abilities())) {
                all_standing = false;
            }
        }
        shared.hero_hold.hold_seats(&self.draft.seats);
        if all_standing || now - self.since > HERO_WAIT_SECONDS {
            return Stage::Playing(self.finish(shared));
        }
        paint_draft(&mut shared.people, &self.draft, now, &Tips::new());
        Stage::Heroes(self)
    }

    /// A press on a bot's seat by one with none, who is then asked for the
    /// seat's hero as any drafter; the bot has not joined yet.
    pub fn take_seat(&mut self, connection: &Connection, index: usize, now: f64) {
        self.draft.take_seat(index, connection, now);
    }

    /// Lets the heroes go with their drafted abilities and starts the match.
    fn finish(self, shared: &mut Shared) -> Playing {
        for seat in &self.draft.seats {
            if let Some(player) = seat.player() {
                shared.hero_hold.let_go(player);
                grant(player, &seat.picks, &player.abilities());
            }
        }
        for person in shared.people.iter_mut() {
            let player = person.player();
            // A click on the ability bar sends the game nothing for a drafted ability.
            ability_bar_presses(player, AbilityDraft::upgrade_from_bar);
        }
        release_screens(&mut shared.people);
        // The seats were let go above, so the holds still known are those of
        // drafters who left.
        shared.hero_hold.release_leftovers();
        shared.match_hold.release();
        start_on_ropes(&self.draft.seats);
        Playing::new(self.draft, shared.now)
    }
}
