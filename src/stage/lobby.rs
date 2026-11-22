use std::collections::HashSet;

use modlock::prelude::*;

use super::{Drafting, Shared, Stage};
use crate::broker::{set_broker_opening, BrokerOpening};
use crate::draft::{pick_board, Draft, Drafter, Entrant, PoolHero, Team};
use crate::lobby::Room;
use crate::r#match::toughen_bots;
use crate::ui::{paint_lobby, Cues, TooltipHelpers};

/// The lobby: people take their teams, seat bots and press ready.
#[derive(Default)]
pub struct Lobby {
    room: Room,
    /// The next draft's board, picked as the lobby opens, so that its tooltips' helpers come before the draft.
    board: Option<Vec<&'static PoolHero>>,
    helpers: TooltipHelpers,
}

impl Lobby {
    pub fn frame(mut self, shared: &mut Shared) -> Stage {
        shared.match_hold.hold();
        self.seat_waiting(shared);
        self.prepare_board(shared);
        if self.room.advance_countdown(shared.now) {
            return Stage::Drafting(self.begin(shared));
        }
        let view = self.room.view(shared.now, shared.broker_opening);
        paint_lobby(&mut shared.people, &view);
        Stage::Lobby(self)
    }

    /// Puts each person on a team of the mod's, the smaller one with a seat;
    /// with both teams full, they wait with no seat and take the first that
    /// opens. The teams are made here: one who arrives after the lobby gets no
    /// seat. Each one waiting has the game's team picker hidden, and one on a
    /// team sees their team's spot. Modlock also hides the rest of the game's
    /// HUD until the last pick.
    fn seat_waiting(&mut self, shared: &mut Shared) {
        // One still loading, as after a reconnect, keeps their team; one gone
        // from the server does not.
        let here = players().into_iter().filter(|c| !c.bot);
        self.room
            .forget_left(&here.map(|c| c.player.slot()).collect());
        for person in shared.people.iter_mut() {
            let (player, slot) = (person.player(), person.slot());
            let seated = self.room.team_of(slot);
            let team = seated.or_else(|| self.room.open_team(|slot| self.helpers.holds(slot)));
            match team {
                Some(team) => {
                    self.room.seat(slot, team);
                    person
                        .wait_view
                        .show(player, team, shared.now, &mut person.hud);
                }
                None => person.wait_view.show_seatless(player, &mut person.hud),
            }
        }
    }

    /// The board's tooltips read a helper bot for each of its heroes, so the
    /// board is picked as the lobby opens and its helpers come one a frame from
    /// then on; they take no seats and go with the picks, before the seats' bots
    /// come.
    fn prepare_board(&mut self, shared: &mut Shared) {
        if self.board.is_none() {
            let board = pick_board(&self.gather_entrants().1, &mut shared.rng);
            self.helpers.start(&board);
            self.board = Some(board);
        }
        self.helpers.frame(shared.now);
    }

    /// Those who draft, and the heroes on the map no draft may offer; the helpers count as neither.
    fn gather_entrants(&self) -> (Vec<Entrant>, HashSet<u32>) {
        let mut entrants = Vec::new();
        let mut excluded = HashSet::new();
        for c in players() {
            let slot = c.player.slot();
            if self.helpers.holds(slot) {
                continue;
            }
            // One still loading, as after a reconnect, drafts too: the draft
            // marks their seat away and picks for them until they are back.
            match self.room.team_of(slot).filter(|_| !c.bot) {
                Some(team) => entrants.push(Entrant {
                    drafter: Drafter::of(&c),
                    slot: Some(slot),
                    name: c.name,
                    team,
                }),
                // A hero already on the map, such as a bot from before, stays its own.
                None => excluded.extend(c.player.pawn().map(|pawn| pawn.hero)),
            }
        }
        for (name, team) in self.room.bots() {
            entrants.push(Entrant {
                drafter: Drafter::Bot,
                slot: None,
                name: name.to_owned(),
                team,
            });
        }
        (entrants, excluded)
    }

    /// Every person waiting on a team and every seated bot drafts a hero: people
    /// get theirs and the bots join with theirs once the picks end.
    fn begin(mut self, shared: &mut Shared) -> Drafting {
        let (entrants, excluded) = self.gather_entrants();
        let offers_excluded =
            |board: &Vec<&PoolHero>| board.iter().any(|hero| excluded.contains(&hero.id));
        let board = match self.board.take().filter(|board| !offers_excluded(board)) {
            Some(board) => board,
            None => {
                // A hero someone brought to the map since the lobby opened leaves the
                // board, which is picked again with its helpers.
                self.helpers.remove();
                let board = pick_board(&excluded, &mut shared.rng);
                self.helpers.start(&board);
                board
            }
        };
        let names: Vec<&str> = board.iter().map(|hero| hero.name).collect();
        log!("draft: {} seats, board {}", entrants.len(), names.join(" "));
        let draft = Draft::new(entrants, board, shared.now, &mut shared.rng);

        // Keep this build through the draft and the match it sets up: a reload
        // would forget the picks.
        hold_reload(true);
        toughen_bots();
        set_broker_opening(shared.broker_opening);
        let mut cues = Cues::default();
        cues.start();
        Drafting::new(draft, cues, self.helpers)
    }

    pub fn join(&mut self, player: Player, team: Team) {
        self.room.join(player.slot(), team);
    }

    pub fn seat_bot(&mut self, team: Team) {
        self.room.seat_bot(team);
    }

    pub fn unseat_bot(&mut self, index: usize) {
        self.room.unseat_bot(index);
    }

    pub fn toggle_ready(&mut self, player: Player) {
        self.room.toggle_ready(player.slot());
    }

    /// When the Broker first opens, which anyone in the lobby may change.
    pub fn choose_broker(&mut self, shared: &mut Shared, opening: BrokerOpening) {
        if shared.broker_opening != opening {
            shared.broker_opening = opening;
            self.room.take_back_ready();
        }
    }
}
