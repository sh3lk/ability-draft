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
/// How long a person who took a bot's seat waits for the bot to leave before their hero is asked for anyway.
const BOT_LEAVE_SECONDS: f64 = 3.0;

/// A bot's seat passing to the person who took it in the match: the bot
/// leaves, the person gets the seat's hero, and the hero what the bot earned.
struct Handover {
    /// Index into the draft's seats.
    seat: usize,
    /// The bot's slot, until the bot has left it: the game makes no seventh on a team.
    leaving: Option<i32>,
    /// Whether the person's hero was asked for.
    asked: bool,
    /// The souls the bot earned, spent or not.
    souls: i32,
    since: f64,
}

/// The souls a hero earned this match, spent or not; what it holds when the game's scoreboard cannot be read.
fn earned(pawn: &Pawn) -> i32 {
    let score = pawn.score.as_ref();
    score.map_or(pawn.souls, |score| score.net_worth.max(pawn.souls))
}

/// The match, played with what the draft gave.
pub struct Playing {
    draft: Draft,
    reads: HeroReads,
    broker: Broker,
    /// Whether the seats' bots joined the match; see frame.
    bots_called: bool,
    /// When the Broker next follows the heroes.
    next_read: f64,
    handovers: Vec<Handover>,
}

impl Playing {
    pub fn new(draft: Draft, now: f64) -> Playing {
        Playing {
            draft,
            reads: HeroReads::default(),
            broker: Broker::default(),
            bots_called: false,
            next_read: now + READ_SECONDS,
            handovers: Vec::new(),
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
        self.follow_handovers(shared);
        for person in shared.people.iter_mut() {
            self.give_clicked_hero(person, now);
        }
        paint_playing(&mut shared.people, &self.draft);
        Stage::Playing(self)
    }

    /// A press on a bot's seat by one with none. The bot leaves, and the seat
    /// is the person's as the bot drafted it, with no upgrade bought: the hero
    /// comes new, and gets the souls the bot earned to buy its own with.
    pub fn take_seat(&mut self, person: &mut Person, index: usize, now: f64) {
        let bots_seat = self.draft.seats.get(index).filter(|seat| seat.is_bot());
        let (Some(seat), None) = (bots_seat, self.draft.seat_of(&person.connection)) else {
            return;
        };
        let roster = players();
        let joined = |slot: &i32| roster.iter().any(|c| c.bot && c.player.slot() == *slot);
        // A seat's bot joins only once the game has started its match again.
        let leaving = seat.slot.filter(joined);
        let mut souls = 0;
        if let Some(slot) = leaving {
            let bot = Player::of(slot);
            souls = bot.pawn().as_ref().map_or(0, earned);
            if !bot.remove_bot() {
                log!("draft: could not remove the bot {} for {}", seat.name, person.connection.name);
                return;
            }
        }
        if !self.draft.take_seat(index, &person.connection, now) {
            return;
        }
        self.draft.seats[index].bought = [0; 4];
        log!(
            "draft: {} took the bot's seat {index} in the match, with {souls} souls",
            person.connection.name
        );
        self.handovers.push(Handover {
            seat: index,
            leaving,
            asked: false,
            souls,
            since: now,
        });
    }

    /// Asks for the hero of each person who took a bot's seat once the bot has
    /// left its slot; the hero then comes as a drafter's who clicked the game's
    /// hero picker, see give_clicked_hero.
    fn follow_handovers(&mut self, shared: &mut Shared) {
        let now = shared.now;
        let roster = players();
        for handover in &mut self.handovers {
            let still_here = |slot: i32| roster.iter().any(|c| c.bot && c.player.slot() == slot);
            if handover.leaving.is_some_and(|slot| !still_here(slot))
                || now - handover.since > BOT_LEAVE_SECONDS
            {
                handover.leaving = None;
            }
            if handover.leaving.is_some() || handover.asked {
                continue;
            }
            let slot = self.draft.seats[handover.seat].slot;
            if let Some(person) = slot.and_then(|slot| shared.people.at_mut(slot)) {
                person.hero_clicked_at = Some(now);
                handover.asked = true;
            }
        }
    }

    /// Gives the hero of one who took a bot's seat the souls the bot earned,
    /// once the seat's hero stands: the game levels a hero by its souls.
    fn hand_over(&mut self, index: usize, read: &HeroRead) {
        let waiting = |handover: &Handover| handover.seat == index && handover.leaving.is_none();
        let Some(at) = self.handovers.iter().position(waiting) else {
            return;
        };
        let hero = self.draft.seats[index].hero;
        if hero.is_some_and(|hero| hero.id != read.pawn.hero) {
            return;
        }
        let handover = self.handovers.remove(at);
        let missing = handover.souls - earned(&read.pawn);
        if missing > 0 {
            let given = read.connection.player.adjust_souls(missing, Some(true));
            log!(
                "draft: {} got the bot's {missing} souls: {given}",
                read.connection.name
            );
        }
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
            keep_upgrades(player, read.pawn.hero, &seat.picks, &read.owned, &mut seat.bought);
            self.hand_over(index, read);
        }
    }

    /// Seats a bot that took the field after the draft, as one added by hand,
    /// with random abilities nobody drafted, and answers the seat's index. A
    /// person takes a bot's seat or none, and a bot leaving its seat to a
    /// person gets no other.
    fn seat_late(&mut self, read: &HeroRead, rng: &mut Rng) -> Option<usize> {
        let HeroRead {
            connection: c,
            pawn,
            ..
        } = read;
        let slot = c.player.slot();
        let leaving = |handover: &Handover| handover.leaving == Some(slot);
        if !c.bot || pawn.hero == NO_HERO || self.handovers.iter().any(leaving) {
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

    /// The mod claims the game's own selecthero: the draft gives every hero, so
    /// the picker gives none. One with a seat and still no hero gets the seat's
    /// again, and one with no seat none.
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
            _ => {}
        }
    }
}
