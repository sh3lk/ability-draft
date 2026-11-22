use std::collections::HashSet;

use modlock::prelude::*;

use super::{Shared, Stage};
use crate::broker::Broker;
use crate::draft::{
    hero_by_id, leftover_picks, Draft, Drafter, Entrant, Rng, Seat, Team, NO_HERO, POOL_HEROES,
};
use crate::person::Person;
use crate::r#match::{
    grant, keep_upgrades, match_over, match_started, spawned, wake_bots, HeroRead, HeroReads,
};
use crate::ui::{paint_playing, send_tab, Word};

const HERO_WAIT_SECONDS: f64 = 20.0;
const READ_SECONDS: f64 = 0.5;

/// The match, played with what the draft gave.
pub struct Playing {
    draft: Draft,
    reads: HeroReads,
    broker: Broker,
    /// Whether the seats' bots joined the match; see frame.
    bots_called: bool,
    /// When the Broker next follows the heroes.
    next_read: f64,
}

impl Playing {
    pub fn new(draft: Draft, now: f64) -> Playing {
        Playing {
            draft,
            reads: HeroReads::default(),
            broker: Broker::default(),
            bots_called: false,
            next_read: now + READ_SECONDS,
        }
    }

    /// One hero is read each frame, in turn. Keeping its drafted abilities acts on
    /// that fresh read alone, so nothing is granted twice from an older one, and a
    /// changed read goes to the Tab screens and the ability bars at once. The
    /// Broker follows the kept reads each READ_SECONDS.
    pub fn frame(mut self, shared: &mut Shared) -> Stage {
        let now = shared.now;
        self.draft.follow_slots(&players());
        if !self.bots_called && match_started() {
            self.bots_called = true;
            self.call_bots();
        }
        if let Some((read, changed)) = self.reads.read_next() {
            self.keep_abilities(&read, &mut shared.rng);
            if changed {
                send_tab(&mut shared.people, &self.reads.all(), &self.draft);
            }
        }
        if now >= self.next_read {
            self.next_read = now + READ_SECONDS;
            self.broker.follow(&self.reads.all());
            if match_over() {
                log!("draft: the match is over; the game gets its HUD back");
                return Stage::Over;
            }
        }
        for person in shared.people.iter_mut() {
            self.give_clicked_hero(person, now);
        }
        self.leave_late_out(shared);
        paint_playing(&mut shared.people);
        Stage::Playing(self)
    }

    /// The seats' bots join with their drafted heroes once the game has started
    /// its match again, so that its start does not put them on the people's
    /// rope: they pick their own lanes and ride out. The seat takes the bot's
    /// slot so its abilities follow, granted as the bot's hero is read.
    fn call_bots(&mut self) {
        wake_bots();
        for seat in self.draft.seats.iter_mut().filter(|seat| seat.is_bot()) {
            let Some(hero) = seat.hero else {
                continue;
            };
            let bot = add_bot(&BotOptions {
                name: seat.name.clone(),
                team: seat.team.number(),
                hero: Some(BotOptionsHero::HeroName(hero.name.to_owned())),
                position: None,
            });
            match bot {
                Some(bot) => seat.slot = Some(bot.slot()),
                None => log!(
                    "draft: could not add the bot {} with {}",
                    seat.name,
                    hero.name
                ),
            }
        }
    }

    fn keep_abilities(&mut self, read: &HeroRead, rng: &mut Rng) {
        let player = read.connection.player;
        let seated = self.draft.seat_index_of(&read.connection);
        let Some(index) = seated.or_else(|| self.seat_late(read, rng)) else {
            return;
        };
        if spawned(&read.pawn, &read.owned) {
            let seat = &mut self.draft.seats[index];
            grant(player, &seat.picks, &read.owned);
            keep_upgrades(player, &seat.picks, &read.owned, &mut seat.bought);
        }
    }

    /// Seats one who took the field after the draft, with random abilities
    /// nobody drafted, and answers the seat's index; one with no hero gets no
    /// seat, see leave_late_out.
    fn seat_late(&mut self, read: &HeroRead, rng: &mut Rng) -> Option<usize> {
        let HeroRead {
            connection: c,
            pawn,
            ..
        } = read;
        if pawn.hero == NO_HERO {
            return None;
        }
        let mut seat = Seat::new(Entrant {
            drafter: Drafter::of(c),
            slot: Some(c.player.slot()),
            name: c.name.clone(),
            team: Team::of(pawn.team)?,
        });
        seat.hero = hero_by_id(pawn.hero).or(POOL_HEROES.first());
        seat.picks = leftover_picks(&self.draft, rng);
        if !c.bot {
            c.player.chat(Word::LATE_JOIN);
        }
        let picks = seat.picks.iter();
        let names: Vec<&str> = picks
            .map(|pick| pick.map_or("none", |pick| pick.name))
            .collect();
        log!("draft: seated {} late with {}", c.name, names.join(" "));
        self.draft.seats.push(seat);
        Some(self.draft.seats.len() - 1)
    }

    /// A drafter's click in the game's hero picker brings their drafted hero.
    /// Modlock keeps the hero clicked waiting for up to 5 seconds, though the mod
    /// claims the click, and refuses select_hero meanwhile, so the drafted hero is
    /// asked for again and again until it stands, for HERO_WAIT_SECONDS.
    fn give_clicked_hero(&self, person: &mut Person, now: f64) {
        let Some(clicked_at) = person.hero_clicked_at else {
            return;
        };
        let player = person.player();
        let seat = self.draft.seat_of(&person.connection);
        let wanted = seat
            .and_then(|seat| Some((seat, seat.hero?)))
            .filter(|(_, hero)| {
                let held = player.pawn().map(|pawn| pawn.hero);
                held != Some(hero.id) && now - clicked_at <= HERO_WAIT_SECONDS
            });
        match wanted {
            None => person.hero_clicked_at = None,
            Some((seat, hero)) => {
                if person.hero_ask_due(now) {
                    let hero = SelectHero::HeroName(hero.name.to_owned());
                    player.select_hero(&hero, seat.team.number());
                }
            }
        }
    }

    /// Those with no hero on a team who drafted no seat watch as spectators until the next match.
    fn leave_late_out(&self, shared: &mut Shared) {
        let reads = self.reads.all();
        let fielded = reads.iter().filter(|read| read.pawn.hero != NO_HERO);
        let fielded: HashSet<i32> = fielded.map(|read| read.connection.player.slot()).collect();
        for person in shared.people.iter_mut() {
            let late = self.draft.seat_of(&person.connection).is_none()
                && !fielded.contains(&person.slot());
            if !late || person.sent_to_spectators {
                continue;
            }
            person.sent_to_spectators = true;
            let player = person.player();
            person.hud.hide_picker(player);
            let watching = player.spectate();
            player.chat(Word::MATCH_STARTED);
            log!(
                "draft: {} arrived after the lobby and {}",
                person.connection.name,
                if watching {
                    "watches"
                } else {
                    "could not be made a spectator"
                }
            );
        }
    }

    /// The mod claims the game's own selecthero: the draft gives every hero, so
    /// the picker gives none. A drafter still without a hero gets the drafted
    /// one again, and one who arrived after the draft none.
    pub fn hero_command(&self, person: &mut Person, now: f64) {
        let player = person.player();
        let has_hero = player
            .pawn()
            .is_some_and(|pawn| pawn.hero != NO_HERO && Team::of(pawn.team).is_some());
        match self.draft.seat_of(&person.connection) {
            _ if has_hero => {
                player.chat(Word::HERO_LOCKED);
            }
            Some(Seat {
                hero: Some(hero),
                team,
                ..
            }) => {
                log!(
                    "draft: selecthero from player {}: the drafted {} on team {}",
                    player.slot(),
                    hero.name,
                    team.number()
                );
                person.hero_clicked_at = Some(now);
            }
            Some(_) => {}
            None => {
                player.chat(Word::MATCH_STARTED);
            }
        }
    }
}
