use std::collections::{HashMap, VecDeque};

use modlock::entity::{CBaseEntity, Class};
use modlock::prelude::*;

use crate::draft::{PoolHero, Team, TEAMS};
use crate::lobby::spot_of;

/// A helper the game refused is asked for again this much later.
const RETRY_SECONDS: f64 = 1.0;

/// A helper whose hero has not stood this long after it was added is removed,
/// and its hero waits for another, up to TRIES helpers in all.
const STAND_SECONDS: f64 = 10.0;

const TRIES: u32 = 3;

/// CBaseEntity's m_fEffects flag that keeps an entity from drawing.
const EF_NODRAW: u32 = 0x20;

/// How far, in units, a helper's hero may stand from its place before it is moved back.
const STRAY: f64 = 64.0;

/// How many of a helper's moves back are logged, with where it stood.
const LOGGED_MOVES: u32 = 3;

/// By ability game name, the player whose hero the game's ability window reads.
pub type Tips = HashMap<&'static str, Player>;

struct Helper {
    hero: &'static PoolHero,
    bot: Player,
    /// The team view it stands at.
    place: EntityPlacement,
    /// The game keeps one bot to a name, so the name tells this helper from whoever takes its slot after it.
    name: String,
    /// In seconds.
    added_at: f64,
    /// Once the game lists it among the players, after which its leaving counts.
    seen: bool,
    /// Moved to team 3 once its hero stood, after which its window works.
    ready: bool,
    /// Times its hero was moved back to its place.
    moves: u32,
}

/// A helper removed whose player the game may still list.
struct Leaving {
    slot: i32,
    name: String,
}

#[derive(Default)]
pub struct TooltipHelpers {
    waiting: VecDeque<&'static PoolHero>,
    helpers: Vec<Helper>,
    /// Helpers asked for so far, which numbers their names.
    made: usize,
    /// By hero name, the helpers added for it so far.
    tries: HashMap<&'static str, u32>,
    leaving: Vec<Leaving>,
    retry_at: f64,
    /// Whether the game refused the last helper asked for, which is logged once.
    refused: bool,
    /// Index of the helper whose hero keep_next_aside looks at next.
    next_aside: usize,
}

/// Whether the bot named name still holds slot among the players listed.
fn here(listed: &[Connection], slot: i32, name: &str) -> bool {
    let at = listed.iter().find(|c| c.player.slot() == slot);
    at.is_some_and(|c| c.bot && c.name == name)
}

impl TooltipHelpers {
    /// The heroes to add helpers for, one a frame from the next frame on.
    pub fn start(&mut self, heroes: &[&'static PoolHero]) {
        self.waiting = heroes.iter().copied().collect();
    }

    /// Moves the newest helper once its hero stands, else adds the next.
    pub fn frame(&mut self, now: f64) {
        self.forget_gone();
        self.keep_next_aside();
        if let Some(newest) = self.helpers.last_mut().filter(|newest| !newest.ready) {
            let hero = newest.hero;
            let bot = newest.bot;
            let mut failed = false;
            if let Some(pawn) = bot.pawn() {
                // It stands in a team's view, so it hides and goes there at once
                // rather than in turn.
                keep_aside(newest, pawn.entity);
                newest.ready = bot.change_team(Team::Archmother.number());
                if !newest.ready {
                    log!(
                        "draft: tooltip helper for {} did not move to team 3",
                        hero.name
                    );
                    failed = true;
                }
            } else if now - newest.added_at > STAND_SECONDS {
                let tried = self.tries.get(hero.name).copied().unwrap_or(0);
                log!(
                    "draft: tooltip helper for {} did not stand in {STAND_SECONDS} s, try {tried} of {TRIES}",
                    hero.name
                );
                failed = true;
                if tried < TRIES {
                    self.waiting.push_back(hero);
                }
            }
            if failed {
                self.helpers.pop();
                bot.remove_bot();
            }
            return;
        }
        let Some(hero) = self
            .waiting
            .front()
            .copied()
            .filter(|_| now >= self.retry_at)
        else {
            return;
        };
        let name = format!("Ability Draft {}", self.made + 1);
        let place = spot_of(TEAMS[self.made % TEAMS.len()]);
        let bot = add_bot(&BotOptions {
            name: name.clone(),
            team: Team::HiddenKing.number(),
            hero: Some(BotOptionsHero::HeroName(hero.name.to_owned())),
            position: Some(place.position),
        });
        let Some(bot) = bot else {
            if !self.refused {
                log!(
                    "draft: the game refused a tooltip helper for {}; asking again every {RETRY_SECONDS} s",
                    hero.name
                );
            }
            self.refused = true;
            self.retry_at = now + RETRY_SECONDS;
            return;
        };
        self.made += 1;
        *self.tries.entry(hero.name).or_default() += 1;
        self.waiting.pop_front();
        self.refused = false;
        self.helpers.push(Helper {
            hero,
            bot,
            place,
            name,
            added_at: now,
            seen: false,
            ready: false,
            moves: 0,
        });
    }

    /// Keeps one helper's hero a frame hidden and at its place, in turn: the game
    /// clears EF_NODRAW and puts the hero back at its spawn as a hero spawns.
    fn keep_next_aside(&mut self) {
        if self.helpers.is_empty() {
            return;
        }
        self.next_aside %= self.helpers.len();
        let helper = &mut self.helpers[self.next_aside];
        self.next_aside += 1;
        if let Some(pawn) = helper.bot.pawn() {
            keep_aside(helper, pawn.entity);
        }
    }

    /// A helper gone from its slot, as one kicked, is forgotten, so that whoever
    /// takes the slot after it counts as a player and stays at the end; its hero
    /// waits for a new one.
    fn forget_gone(&mut self) {
        let listed = players();
        let waiting = &mut self.waiting;
        self.helpers.retain_mut(|helper| {
            if here(&listed, helper.bot.slot(), &helper.name) {
                helper.seen = true;
            } else if helper.seen {
                log!("draft: tooltip helper for {} left", helper.hero.name);
                waiting.push_back(helper.hero);
                return false;
            }
            true
        });
    }

    /// Whether slot is a helper's, which no count of players or heroes takes in.
    pub fn holds(&self, slot: i32) -> bool {
        self.helpers.iter().any(|helper| helper.bot.slot() == slot)
    }

    /// By ability game name, its hero's helper, for the helpers ready and still
    /// here: the game's ability window reads the numbers off the helper's hero.
    pub fn tips(&self) -> Tips {
        let ready = self
            .helpers
            .iter()
            .filter(|helper| helper.seen && helper.ready);
        ready
            .flat_map(|helper| {
                helper
                    .hero
                    .abilities
                    .iter()
                    .map(|ability| (ability.name, helper.bot))
            })
            .collect()
    }

    /// Removes the helpers still in their slots.
    pub fn remove(&mut self) {
        self.forget_gone();
        let mut leaving = Vec::new();
        for helper in &self.helpers {
            helper.bot.remove_bot();
            leaving.push(Leaving {
                slot: helper.bot.slot(),
                name: helper.name.clone(),
            });
        }
        self.forget();
        self.leaving = leaving;
    }

    /// Whether the helpers removed have left: until then they still fill team 3,
    /// where the game makes no bot while it holds six players.
    pub fn gone(&mut self) -> bool {
        let listed = players();
        self.leaving
            .retain(|helper| here(&listed, helper.slot, &helper.name));
        self.leaving.is_empty()
    }

    /// The world took the bots with it.
    pub fn forget(&mut self) {
        self.waiting.clear();
        self.helpers.clear();
        self.leaving.clear();
        self.made = 0;
        self.tries.clear();
        self.retry_at = 0.0;
        self.refused = false;
    }
}

/// Hides the helper's hero and holds it at its place, logging its first moves back with where it stood.
fn keep_aside(helper: &mut Helper, entity: u32) {
    hide_entity(entity);
    let EntityPlacement {
        position, facing, ..
    } = &helper.place;
    let Some(at) = entity_position(entity).map(|placement| placement.position) else {
        return;
    };
    let (x, y, z) = (at.x - position.x, at.y - position.y, at.z - position.z);
    if (x * x + y * y + z * z).sqrt() <= STRAY {
        return;
    }
    helper.moves += 1;
    let moved =
        move_entity(entity, Some(position), Some(facing), None) && helper.bot.freeze(Some(true));
    if helper.moves <= LOGGED_MOVES {
        log!(
            "draft: tooltip helper for {} stood at {}; {} to {}",
            helper.hero.name,
            place_of(&at),
            if moved { "moved" } else { "could not move" },
            place_of(position)
        );
    }
}

fn place_of(at: &Vector) -> String {
    format!("{} {} {}", at.x.round(), at.y.round(), at.z.round())
}

/// Sets EF_NODRAW on the entity unless it has it.
fn hide_entity(entity: u32) {
    let effects = CBaseEntity::of(entity).m_fEffects();
    let held = effects.get().unwrap_or(0);
    if held & EF_NODRAW == 0 {
        effects.set(held | EF_NODRAW);
    }
}
