use std::collections::{HashMap, HashSet};

use modlock::prelude::{Connection, Player};

use super::pool::{drafted, PoolAbility, PoolHero, POOL_HEROES};
use super::random::Rng;
use super::slots::{ABILITY_SLOTS, REGULAR_ABILITIES, ULTIMATE};
use super::teams::Team;

/// The board column after the abilities' columns, which the ability slots number.
pub const HERO_COLUMN: usize = 4;

const PICKS_PER_SEAT: usize = ABILITY_SLOTS.len() + 1;

/// Dota studies its board for 60.
const PREVIEW_SECONDS: f64 = 60.0;
/// Dota picks in 7.
const PICK_SECONDS: f64 = 10.0;
/// Also the turn of a seat whose player left.
const BOT_SECONDS: f64 = 1.5;

/// Whose a seat is. A person's seat follows their Steam account, so it goes
/// back only to them, whatever slot they return in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drafter {
    Person { steam_id: u64 },
    Bot,
}

impl Drafter {
    pub fn of(connection: &Connection) -> Drafter {
        match connection.bot {
            true => Drafter::Bot,
            false => Drafter::Person {
                steam_id: connection.steam_id,
            },
        }
    }
}

pub struct Entrant {
    pub drafter: Drafter,
    /// None for a bot, which joins only after the draft.
    pub slot: Option<i32>,
    pub name: String,
    pub team: Team,
}

/// A seat's abilities, by ability slot.
pub type Picks = [Option<&'static PoolAbility>; 4];

pub struct Seat {
    pub drafter: Drafter,
    /// Where its player is on the server now: None for a person away from it,
    /// and for a bot that has not joined yet.
    pub slot: Option<i32>,
    pub name: String,
    pub team: Team,
    /// Drafted from the board, or what a late seat plays.
    pub hero: Option<&'static PoolHero>,
    pub picks: Picks,
    /// The upgrade bits bought on each key this match; see keep_upgrades.
    pub bought: [u32; 4],
    /// The player left; the draft then picks for them at once.
    pub away: bool,
}

impl Seat {
    pub fn new(entrant: Entrant) -> Seat {
        Seat {
            drafter: entrant.drafter,
            slot: entrant.slot,
            name: entrant.name,
            team: entrant.team,
            hero: None,
            picks: [None; 4],
            bought: [0; 4],
            away: false,
        }
    }

    pub fn is_bot(&self) -> bool {
        self.drafter == Drafter::Bot
    }

    /// A person's Steam account; None for a bot.
    pub fn steam_id(&self) -> Option<u64> {
        match self.drafter {
            Drafter::Person { steam_id } => Some(steam_id),
            Drafter::Bot => None,
        }
    }

    /// The seat's player, while one is on the server.
    pub fn player(&self) -> Option<Player> {
        self.slot.map(Player::of)
    }

    /// Whether the connection is the seat's own: a person by their Steam account, a bot by its slot.
    pub fn belongs_to(&self, connection: &Connection) -> bool {
        match self.drafter {
            Drafter::Person { steam_id } => !connection.bot && connection.steam_id == steam_id,
            Drafter::Bot => connection.bot && self.slot == Some(connection.player.slot()),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spot {
    /// Index into Draft.board.
    pub hero_index: usize,
    /// An ability slot, or HERO_COLUMN.
    pub column: usize,
}

pub struct Taken {
    pub seat: usize,
    /// None for an ability.
    pub hero: Option<&'static PoolHero>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Preview,
    Picking,
    Done,
}

/// Six full rows of three on the screen, and two rows of nine ultimates,
/// however many seats there are.
pub const POOL_SIZE: usize = 18;

/// Random heroes nobody plays fill the board, sorted as the screen draws them; the seats draft theirs from it.
pub fn pick_board(excluded_hero_ids: &HashSet<u32>, rng: &mut Rng) -> Vec<&'static PoolHero> {
    let free = POOL_HEROES
        .iter()
        .filter(|hero| !excluded_hero_ids.contains(&hero.id));
    let mut board = rng.shuffled(free);
    board.truncate(POOL_SIZE);
    board.sort_by_key(|hero| hero.title.to_lowercase());
    board
}

pub struct Draft {
    /// Shuffled; order and every seat index point into this.
    pub seats: Vec<Seat>,
    /// In the order the screen draws their rows.
    pub board: Vec<&'static PoolHero>,
    /// The seat index of each turn: a snake, reversed every round.
    pub order: Vec<usize>,
    /// Index into order.
    pub turn: usize,
    pub phase: Phase,
    /// When the preview or the current turn ends, on the flow's clock.
    pub deadline: f64,
    pub history: Vec<Taken>,
    /// Seat indexes done studying the board during the preview.
    pub ready: HashSet<usize>,
    /// By ability name, the index of the seat that took it.
    ability_takers: HashMap<&'static str, usize>,
    /// By hero name, the index of the seat that took it.
    hero_takers: HashMap<&'static str, usize>,
    /// By seat index: each drafter's ping, a press outside their turn, as Hearthstone's pings.
    pings: HashMap<usize, Spot>,
    /// By seat index: the regular key its drafter chose, to swap with the next they press.
    swapping: HashMap<usize, usize>,
    /// Grows with each change the board shows.
    revision: u64,
}

impl Draft {
    /// board: as pick_board picks it.
    pub fn new(
        entrants: Vec<Entrant>,
        board: Vec<&'static PoolHero>,
        now: f64,
        rng: &mut Rng,
    ) -> Draft {
        let seats: Vec<Seat> = rng.shuffled(entrants).into_iter().map(Seat::new).collect();
        let order = snake_order(&seats, rng);
        Draft {
            seats,
            board,
            order,
            turn: 0,
            phase: Phase::Preview,
            deadline: now + PREVIEW_SECONDS,
            history: Vec::new(),
            ready: HashSet::new(),
            ability_takers: HashMap::new(),
            hero_takers: HashMap::new(),
            pings: HashMap::new(),
            swapping: HashMap::new(),
            revision: 0,
        }
    }

    /// Differs after each change the board shows, so a screen drawn from the same revision is still right.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// The index of the seat on turn, or None outside picking.
    pub fn current(&self) -> Option<usize> {
        match self.phase {
            Phase::Picking => self.order.get(self.turn).copied(),
            _ => None,
        }
    }

    /// The index of the connection's own seat; None when it has none.
    pub fn seat_index_of(&self, connection: &Connection) -> Option<usize> {
        self.seats
            .iter()
            .position(|seat| seat.belongs_to(connection))
    }

    pub fn seat_of(&self, connection: &Connection) -> Option<&Seat> {
        self.seats.iter().find(|seat| seat.belongs_to(connection))
    }

    /// Notes where each person's seat has its player now: the slot of their
    /// connection, in whatever slot they came back, or none while they are away.
    /// Another person in the slot they left gets nothing of the seat.
    pub fn follow_slots(&mut self, roster: &[Connection]) {
        for seat in self.seats.iter_mut().filter(|seat| !seat.is_bot()) {
            let own = roster.iter().find(|connection| seat.belongs_to(connection));
            seat.slot = own.map(|connection| connection.player.slot());
        }
    }

    pub fn seconds_left(&self, now: f64) -> u64 {
        (self.deadline - now).ceil().max(0.0) as u64
    }

    pub fn current_seat(&self) -> Option<&Seat> {
        self.seats.get(self.current()?)
    }

    pub fn ability_taker(&self, ability: &PoolAbility) -> Option<&Seat> {
        self.seats.get(*self.ability_takers.get(ability.name)?)
    }

    pub fn hero_taker(&self, hero: &PoolHero) -> Option<&Seat> {
        self.seats.get(*self.hero_takers.get(hero.name)?)
    }

    pub fn may_take(&self, seat_index: usize, spot: Spot) -> bool {
        let (Some(drafter), Some(hero)) =
            (self.seats.get(seat_index), self.board.get(spot.hero_index))
        else {
            return false;
        };
        if spot.column == HERO_COLUMN {
            return !self.hero_takers.contains_key(hero.name) && drafter.hero.is_none();
        }
        hero.abilities.get(spot.column).is_some_and(|ability| {
            drafted(ability)
                && !self.ability_takers.contains_key(ability.name)
                && free_slot(drafter, spot.column).is_some()
        })
    }

    fn choices(&self, seat_index: usize) -> Vec<Spot> {
        let mut spots = Vec::new();
        for hero_index in 0..self.board.len() {
            for column in ABILITY_SLOTS.into_iter().chain([HERO_COLUMN]) {
                let spot = Spot { hero_index, column };
                if self.may_take(seat_index, spot) {
                    spots.push(spot);
                }
            }
        }
        spots
    }

    /// Passes the turn on; false when the pick is not allowed.
    pub fn pick(&mut self, seat_index: usize, spot: Spot, now: f64) -> bool {
        if self.phase != Phase::Picking
            || self.current() != Some(seat_index)
            || !self.may_take(seat_index, spot)
        {
            return false;
        }
        let hero = self.board[spot.hero_index];
        let drafter = &mut self.seats[seat_index];
        if spot.column == HERO_COLUMN {
            drafter.hero = Some(hero);
            self.hero_takers.insert(hero.name, seat_index);
            self.history.push(Taken {
                seat: seat_index,
                hero: Some(hero),
            });
        } else {
            let ability = &hero.abilities[spot.column];
            let Some(free) = free_slot(drafter, spot.column) else {
                return false;
            };
            drafter.picks[free] = Some(ability);
            self.ability_takers.insert(ability.name, seat_index);
            self.history.push(Taken {
                seat: seat_index,
                hero: None,
            });
        }
        self.next(now);
        true
    }

    /// Shows the drafter's team a spot the drafter could take, until someone takes
    /// it; a drafter's new ping replaces their last, and a second on the same spot
    /// takes it back. False when they could not take the spot.
    pub fn ping(&mut self, seat_index: usize, spot: Spot) -> bool {
        if self.pings.get(&seat_index) == Some(&spot) {
            self.pings.remove(&seat_index);
            self.revision += 1;
            return true;
        }
        if !self.may_take(seat_index, spot) {
            return false;
        }
        self.pings.insert(seat_index, spot);
        self.revision += 1;
        true
    }

    /// The seat indexes of the drafters of team pinging spot, while they could still take it.
    fn pinger_indexes(&self, spot: Spot, team: Team) -> Vec<usize> {
        (0..self.seats.len())
            .filter(|index| {
                self.seats[*index].team == team
                    && self.pings.get(index) == Some(&spot)
                    && self.may_take(*index, spot)
            })
            .collect()
    }

    /// The drafters of team pinging spot, while they could still take it.
    pub fn pingers_of(&self, spot: Spot, team: Team) -> Vec<&Seat> {
        let pingers = self.pinger_indexes(spot, team);
        pingers
            .into_iter()
            .map(|index| &self.seats[index])
            .collect()
    }

    /// The regular key the seat's drafter chose to swap.
    pub fn swapping(&self, seat_index: usize) -> Option<usize> {
        self.swapping.get(&seat_index).copied()
    }

    /// A press on one of a seat's regular keys, by its drafter: on a key that
    /// holds an ability it chooses the key, then on another key it swaps what
    /// the two hold, and on the chosen key it lets it go. The ultimate's key
    /// takes no part. False when the press does nothing.
    pub fn swap(&mut self, seat_index: usize, slot: usize) -> bool {
        let Some(seat) = self.seats.get_mut(seat_index) else {
            return false;
        };
        if slot >= REGULAR_ABILITIES {
            return false;
        }
        match self.swapping.remove(&seat_index) {
            Some(chosen) if chosen == slot => {}
            Some(chosen) => seat.picks.swap(chosen, slot),
            None if seat.picks[slot].is_some() => {
                self.swapping.insert(seat_index, slot);
            }
            None => return false,
        }
        self.revision += 1;
        true
    }

    /// A bot's pick, or one for a turn that ran out: the seat's own ping while it
    /// may take it, else at random, leaving alone what the seat's teammates
    /// pinged while anything else is left.
    pub fn pick_random(&mut self, now: f64, rng: &mut Rng) {
        let Some(seat) = self.current() else {
            self.next(now);
            return;
        };
        if let Some(own) = self.pings.get(&seat).copied() {
            if self.pick(seat, own, now) {
                return;
            }
        }
        let team = self.seats[seat].team;
        let spots = self.choices(seat);
        let unpinged: Vec<Spot> = spots
            .iter()
            .copied()
            .filter(|spot| {
                let pingers = self.pinger_indexes(*spot, team);
                pingers.into_iter().all(|pinger| pinger == seat)
            })
            .collect();
        let from = if unpinged.is_empty() { spots } else { unpinged };
        let picked = from
            .get(rng.index(from.len()))
            .is_some_and(|spot| self.pick(seat, *spot, now));
        if !picked {
            // No allowed pick is left: the pool ran dry, so the turn passes.
            self.next(now);
        }
    }

    pub fn mark_ready(&mut self, seat_index: usize, now: f64) {
        self.ready.insert(seat_index);
        self.revision += 1;
        self.start_if_ready(now);
    }

    pub fn start_if_ready(&mut self, now: f64) {
        let waits = |(index, seat): (usize, &Seat)| {
            !seat.is_bot() && !seat.away && !self.ready.contains(&index)
        };
        if self.phase == Phase::Preview && !self.seats.iter().enumerate().any(waits) {
            self.start(now);
        }
    }

    pub fn start(&mut self, now: f64) {
        self.phase = Phase::Picking;
        self.enter_turn(0, now);
    }

    fn turn_seconds(&self) -> f64 {
        match self.current_seat() {
            Some(seat) if !seat.is_bot() && !seat.away => PICK_SECONDS,
            _ => BOT_SECONDS,
        }
    }

    fn next(&mut self, now: f64) {
        self.enter_turn(self.turn + 1, now);
    }

    fn enter_turn(&mut self, turn: usize, now: f64) {
        self.revision += 1;
        self.turn = turn;
        if self.turn >= self.order.len() {
            self.phase = Phase::Done;
            return;
        }
        self.deadline = now + self.turn_seconds();
    }

    /// Gives a bot's seat, with all it drafted, to a person who has none, with a
    /// full turn if it is the seat's. False when the seat is no bot's or the
    /// person has a seat.
    pub fn take_seat(&mut self, index: usize, connection: &Connection, now: f64) -> bool {
        if connection.bot || self.seat_index_of(connection).is_some() {
            return false;
        }
        let Some(seat) = self.seats.get_mut(index).filter(|seat| seat.is_bot()) else {
            return false;
        };
        seat.drafter = Drafter::of(connection);
        seat.slot = Some(connection.player.slot());
        seat.name = connection.name.clone();
        self.revision += 1;
        if self.current() == Some(index) {
            self.deadline = self.deadline.max(now + PICK_SECONDS);
        }
        true
    }

    /// Marks the seat away, so the draft picks for it.
    pub fn leave(&mut self, index: usize, now: f64) {
        if self.seats[index].away {
            return;
        }
        self.revision += 1;
        self.seats[index].away = true;
        self.ready.remove(&index);
        self.swapping.remove(&index);
        if self.current() == Some(index) {
            self.deadline = self.deadline.min(now + BOT_SECONDS);
        }
        self.start_if_ready(now);
    }

    /// Gives a returning player their seat back, with a full turn if it is theirs.
    pub fn rejoin(&mut self, index: usize, now: f64) {
        if !self.seats[index].away {
            return;
        }
        self.revision += 1;
        self.seats[index].away = false;
        if self.current() == Some(index) {
            self.deadline = self.deadline.max(now + PICK_SECONDS);
        }
    }
}

/// An ultimate lands only on the ultimate's key, any other ability on the first
/// free regular key; None when there is none.
fn free_slot(seat: &Seat, column: usize) -> Option<usize> {
    let ultimate = column == ULTIMATE;
    (0..seat.picks.len())
        .find(|slot| seat.picks[*slot].is_none() && (*slot == ULTIMATE) == ultimate)
}

/// Seats pick as in Dota: the teams alternate, each team's seats in a shuffled
/// order, and every round runs the previous one backwards. A random team opens.
fn snake_order(seats: &[Seat], rng: &mut Rng) -> Vec<usize> {
    let indexes_on = |team: Team| -> Vec<usize> {
        (0..seats.len())
            .filter(|index| seats[*index].team == team)
            .collect()
    };
    let hidden_king = indexes_on(Team::HiddenKing);
    let archmother = indexes_on(Team::Archmother);
    let longest = hidden_king.len().max(archmother.len());
    let teams = if rng.fraction() < 0.5 {
        [hidden_king, archmother]
    } else {
        [archmother, hidden_king]
    };
    let mut round = Vec::new();
    for i in 0..longest {
        for team in &teams {
            round.extend(team.get(i));
        }
    }
    let mut order = Vec::new();
    for r in 0..PICKS_PER_SEAT {
        if r % 2 == 0 {
            order.extend(round.iter());
        } else {
            order.extend(round.iter().rev());
        }
    }
    order
}
