use std::collections::{HashMap, HashSet};

use modlock::prelude::*;

use crate::broker::BrokerOpening;
use crate::draft::{Team, TEAMS, TEAM_SEATS};
use crate::r#match::connected_people;

/// So one can still take their ready back.
const START_SECONDS: f64 = 3.0;

const BOT_NAMES: [&str; 12] = [
    "Ava", "Bo", "Cy", "Dex", "Eli", "Fay", "Gus", "Hal", "Ivy", "Jo", "Kai", "Lux",
];

#[derive(Clone, PartialEq)]
pub struct LobbyPerson {
    pub slot: i32,
    pub name: String,
    pub steam_id: u64,
    pub team: Team,
    pub ready: bool,
}

/// Only takes a seat, since the game would not let a bot change its hero: it
/// joins the match once the picks end, with the hero it drafted.
#[derive(Clone, PartialEq)]
pub struct LobbyBot {
    pub name: String,
    pub team: Team,
    /// The bot's place in the list, by which its button takes it out.
    pub index: usize,
}

/// What the lobby's screen shows.
#[derive(Clone, PartialEq)]
pub struct LobbyState {
    pub people: Vec<LobbyPerson>,
    pub bots: Vec<LobbyBot>,
    /// None until every person is ready.
    pub starts_in: Option<u64>,
    pub broker: BrokerOpening,
}

struct SeatedBot {
    name: String,
    team: Team,
}

#[derive(Default)]
pub struct Room {
    /// By slot, until the draft gives them a hero.
    teams: HashMap<i32, Team>,
    lobby_ready: HashSet<i32>,
    start_at: Option<f64>,
    /// In the order they took their seats.
    seated_bots: Vec<SeatedBot>,
}

impl Room {
    pub fn team_of(&self, slot: i32) -> Option<Team> {
        self.teams.get(&slot).copied()
    }

    /// The name and team of each seated bot, in the order they took their seats.
    pub fn bots(&self) -> impl Iterator<Item = (&str, Team)> {
        self.seated_bots
            .iter()
            .map(|bot| (bot.name.as_str(), bot.team))
    }

    /// Whatever room the team has; open_team names one that has some.
    pub fn seat(&mut self, slot: i32, team: Team) {
        self.teams.insert(slot, team);
    }

    /// Forgets the team and the ready of each person no longer here, so a team
    /// counts only those who are, and whoever takes the slot next starts afresh.
    pub fn forget_left(&mut self, present: &HashSet<i32>) {
        let lobby_ready = &mut self.lobby_ready;
        self.teams.retain(|slot, _| {
            let here = present.contains(slot);
            if !here {
                lobby_ready.remove(slot);
            }
            here
        });
    }

    fn people(&self) -> Vec<(Connection, Team)> {
        let waiting = connected_people().into_iter();
        waiting
            .filter_map(|c| self.team_of(c.player.slot()).map(|team| (c, team)))
            .collect()
    }

    fn team_count(&self, team: Team) -> usize {
        let people = self.people().iter().filter(|(_, on)| *on == team).count();
        people
            + self
                .seated_bots
                .iter()
                .filter(|bot| bot.team == team)
                .count()
    }

    /// When the team has room. A change of the teams takes back every ready, so the
    /// draft starts only with teams everyone pressed ready for.
    pub fn join(&mut self, slot: i32, team: Team) {
        if self.team_of(slot) == Some(team) || self.team_count(team) >= TEAM_SEATS {
            return;
        }
        self.teams.insert(slot, team);
        self.lobby_ready.clear();
    }

    /// When the team has room; it takes back every ready, as join does.
    pub fn seat_bot(&mut self, team: Team) {
        if self.team_count(team) >= TEAM_SEATS {
            return;
        }
        let name = self.free_bot_name();
        self.seated_bots.push(SeatedBot { name, team });
        self.lobby_ready.clear();
    }

    pub fn unseat_bot(&mut self, index: usize) {
        if index < self.seated_bots.len() {
            self.seated_bots.remove(index);
            self.lobby_ready.clear();
        }
    }

    /// A change of what the lobby chose takes back every ready, as a change of the teams or the bots does.
    pub fn take_back_ready(&mut self) {
        self.lobby_ready.clear();
    }

    pub fn toggle_ready(&mut self, slot: i32) {
        if !self.teams.contains_key(&slot) {
            return;
        }
        if !self.lobby_ready.remove(&slot) {
            self.lobby_ready.insert(slot);
        }
    }

    /// Runs the count and says whether it ran out: START_SECONDS after every person
    /// in the lobby is ready; one who takes it back, a new person, or a change of
    /// the teams or the bots stops it.
    /// view shows what this leaves, so this comes first in a frame.
    pub fn advance_countdown(&mut self, now: f64) -> bool {
        let people = self.people();
        let ready = |(c, _): &(Connection, Team)| self.lobby_ready.contains(&c.player.slot());
        if people.is_empty() || !people.iter().all(ready) {
            self.start_at = None;
            return false;
        }
        now >= *self.start_at.get_or_insert(now + START_SECONDS)
    }

    /// The game keeps one bot to a name.
    fn free_bot_name(&self) -> String {
        let in_match = players().into_iter().filter(|c| c.bot).map(|c| c.name);
        let seated = self.seated_bots.iter().map(|bot| bot.name.clone());
        let taken: HashSet<String> = seated.chain(in_match).collect();
        let free = BOT_NAMES.into_iter().find(|name| !taken.contains(*name));
        free.map_or_else(|| format!("Bot {}", taken.len() + 1), str::to_owned)
    }

    /// Team.HiddenKing on a tie. Counts those waiting, the seated bots and the heroes on the map but the helpers.
    fn smaller_team(&self, helper: impl Fn(i32) -> bool) -> Team {
        let mut on_teams: Vec<Option<Team>> = Vec::new();
        on_teams.extend(self.people().into_iter().map(|(_, team)| Some(team)));
        on_teams.extend(self.seated_bots.iter().map(|bot| Some(bot.team)));
        for c in players() {
            let slot = c.player.slot();
            if !self.teams.contains_key(&slot) && !helper(slot) {
                on_teams.push(c.player.pawn().and_then(|pawn| Team::of(pawn.team)));
            }
        }
        let size = |team: Team| on_teams.iter().filter(|on| **on == Some(team)).count();
        if size(Team::HiddenKing) <= size(Team::Archmother) {
            Team::HiddenKing
        } else {
            Team::Archmother
        }
    }

    /// The smaller team when both have a seat, else the one that has; None
    /// once both are full, and the person waits with no seat. Only a choice
    /// between two open teams reads the heroes on the map, so those who wait
    /// with no seat cost nothing each frame. helper: whether a slot is one of
    /// the tooltips' helpers, which the room does not count.
    pub fn open_team(&self, helper: impl Fn(i32) -> bool) -> Option<Team> {
        let open: Vec<Team> = TEAMS
            .into_iter()
            .filter(|team| self.team_count(*team) < TEAM_SEATS)
            .collect();
        if open.len() == TEAMS.len() {
            Some(self.smaller_team(helper))
        } else {
            open.first().copied()
        }
    }

    /// broker: when the Broker first opens, as the lobby chose.
    pub fn view(&self, now: f64, broker: BrokerOpening) -> LobbyState {
        let people = self.people().into_iter().map(|(c, team)| LobbyPerson {
            slot: c.player.slot(),
            ready: self.lobby_ready.contains(&c.player.slot()),
            name: c.name,
            steam_id: c.steam_id,
            team,
        });
        let bots = self
            .seated_bots
            .iter()
            .enumerate()
            .map(|(index, bot)| LobbyBot {
                name: bot.name.clone(),
                team: bot.team,
                index,
            });
        LobbyState {
            people: people.collect(),
            bots: bots.collect(),
            starts_in: self.start_at.map(|at| (at - now).ceil().max(0.0) as u64),
            broker,
        }
    }
}
