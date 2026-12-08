use modlock::prelude::*;
use modlock::ui::ignore_ability_bar;

use crate::broker::BrokerOpening;
use crate::draft::{Spot, Team};
use crate::person::Person;
use crate::r#match::{buy_imbuing_item, sleep_bots, toughen_bots};
use crate::stage::{Lobby, Playing, Shared, Stage};
use crate::ui::{show_own_abilities, Word};

/// The mod: the stage it is in, and what outlives a stage. It hands each
/// event to the stage, which answers it only where it has a meaning; a press
/// on a screen older than the stage finds no stage of its own and does nothing.
#[derive(Default)]
pub struct AbilityDraft {
    shared: Shared,
    stage: Stage,
}

impl AbilityDraft {
    /// Forgets the previous world, which took its players' heroes and bots, and
    /// lifts what the game keeps through a world change: the input blocks and
    /// the match's hold.
    pub fn reset_for_world(&mut self) {
        let shared = &mut self.shared;
        shared.hero_hold.reset();
        shared.match_hold.release();
        hold_reload(false);
        toughen_bots();
        sleep_bots();
        for c in players() {
            ignore_ability_bar(c.player);
        }
        show_own_abilities();
        shared.people.clear();
        self.stage = Stage::default();
    }

    pub fn frame_at(&mut self, now: f64) {
        self.shared.now = now;
        self.shared.people.follow();
        let before = self.stage.name();
        self.stage = std::mem::take(&mut self.stage).frame(&mut self.shared);
        if self.stage.name() != before {
            log!("draft: stage {}", self.stage.name());
        }
    }

    /// The lobby and what outlives a stage, while the mod is in the lobby.
    fn lobby(&mut self) -> Option<(&mut Lobby, &mut Shared)> {
        match &mut self.stage {
            Stage::Lobby(lobby) => Some((lobby, &mut self.shared)),
            _ => None,
        }
    }

    /// The match and the person player is, while the mod is in the match.
    fn playing(&mut self, player: Player) -> Option<(&mut Playing, &mut Person, f64)> {
        let now = self.shared.now;
        match &mut self.stage {
            Stage::Playing(playing) => {
                let person = self.shared.people.get_mut(player)?;
                Some((playing, person, now))
            }
            _ => None,
        }
    }

    pub fn join_team(&mut self, player: Player, team: Team) {
        if let Some((lobby, _)) = self.lobby() {
            lobby.join(player, team);
        }
    }

    pub fn seat_bot(&mut self, team: Team) {
        if let Some((lobby, _)) = self.lobby() {
            lobby.seat_bot(team);
        }
    }

    pub fn unseat_bot(&mut self, index: usize) {
        if let Some((lobby, _)) = self.lobby() {
            lobby.unseat_bot(index);
        }
    }

    pub fn toggle_ready(&mut self, player: Player) {
        if let Some((lobby, _)) = self.lobby() {
            lobby.toggle_ready(player);
        }
    }

    pub fn choose_broker(&mut self, opening: BrokerOpening) {
        if let Some((lobby, shared)) = self.lobby() {
            lobby.choose_broker(shared, opening);
        }
    }

    /// A press on the board's Ready.
    pub fn ready(&mut self, player: Player) {
        let now = self.shared.now;
        let person = self.shared.people.get_mut(player);
        if let (Stage::Drafting(drafting), Some(person)) = (&mut self.stage, person) {
            drafting.ready(&person.connection, now);
        }
    }

    /// A press on a hero or an ability of the board.
    pub fn press(&mut self, player: Player, spot: Spot) {
        let now = self.shared.now;
        let person = self.shared.people.get_mut(player);
        if let (Stage::Drafting(drafting), Some(person)) = (&mut self.stage, person) {
            drafting.press(&person.connection, spot, now);
        }
    }

    /// A press on a key of one's own seat on the board.
    pub fn swap(&mut self, player: Player, slot: usize) {
        let person = self.shared.people.get_mut(player);
        if let (Stage::Drafting(drafting), Some(person)) = (&mut self.stage, person) {
            drafting.swap(&person.connection, slot);
        }
    }

    /// A press on a bot's seat by one who came after the lobby and has none.
    pub fn take_seat(&mut self, player: Player, index: usize) {
        let now = self.shared.now;
        let Some(person) = self.shared.people.get_mut(player) else {
            return;
        };
        match &mut self.stage {
            Stage::Drafting(drafting) => drafting.take_seat(&person.connection, index, now),
            Stage::Preparing(preparing) => preparing.take_seat(&person.connection, index, now),
            Stage::Heroes(heroes) => heroes.take_seat(&person.connection, index, now),
            Stage::Playing(playing) => playing.take_seat(person, index, now),
            Stage::Lobby(_) | Stage::Over => {}
        }
    }

    /// buydependentitem: the game's own command for an item that strengthens an ability.
    pub fn buy_imbuing_item(&mut self, player: Player, args: &str) {
        if self.playing(player).is_some() {
            buy_imbuing_item(player, args);
        }
    }

    /// trainorupgradeability: Alt with an ability's key, numbered from 1.
    pub fn upgrade_by_key(&mut self, player: Player, args: &str) {
        if let Some((_, person, now)) = self.playing(player) {
            person.training.request(player, args, 1, now);
        }
    }

    /// upgrade_ability, a click on the ability bar or its pips, and
    /// upgrade_ability_in_field, such a click with Tab held: the slot numbered from 0.
    pub fn upgrade_by_slot(&mut self, player: Player, args: &str) {
        if let Some((_, person, now)) = self.playing(player) {
            person.training.request(player, args, 0, now);
        }
    }

    /// A click on the ability bar's icon or pips in slot, which Modlock reports.
    pub fn upgrade_from_bar(&mut self, player: Player, slot: usize) {
        if let Some((_, person, now)) = self.playing(player) {
            person.training.bar(player, slot, now);
        }
    }

    /// trainability: a click with Tab held that names the ability, bought in the slot that holds it.
    pub fn upgrade_by_name(&mut self, player: Player, args: &str) {
        let Some((_, person, now)) = self.playing(player) else {
            return;
        };
        let name = args.trim();
        let owned = player.abilities();
        let Some(held) = owned.iter().find(|a| a.name == name) else {
            log!("upgrade: {name} of player {}: not held", player.slot());
            return;
        };
        person
            .training
            .request(player, &held.slot.to_string(), 0, now);
    }

    /// The mod claims the game's own selecthero: the draft gives every hero, so
    /// the picker gives none, and once the match is over nobody gets one.
    pub fn hero_command(&mut self, player: Player) {
        match self.stage {
            Stage::Over => {}
            Stage::Playing(_) => {
                if let Some((playing, person, now)) = self.playing(player) {
                    playing.hero_command(person, now);
                }
            }
            _ => {
                player.chat(Word::HERO_IN_DRAFT);
            }
        }
    }
}
