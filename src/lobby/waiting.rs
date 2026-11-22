use modlock::prelude::*;

use super::camera::{observer_of, spot_of};
use crate::draft::Team;
use crate::ui::HudMask;

const VIEW_SECONDS: f64 = 1.0;

/// The observer pawn a person sees the map through, held at their team's spot.
struct HeldView {
    team: Team,
    at: f64,
    observer: Option<u32>,
    /// Where the game kept the observer, noted before its first move, to put it back after the draft.
    home: Option<EntityPlacement>,
}

/// What one person waiting for their hero sees of the game.
#[derive(Default)]
pub struct WaitView {
    /// Whether the game's UI was hidden for them, which is done once.
    ui_hidden: bool,
    held: Option<HeldView>,
}

impl WaitView {
    pub fn show(&mut self, player: Player, team: Team, now: f64, hud: &mut HudMask) {
        self.hide_game_ui(player, hud);
        self.hold_view(player, team, now);
    }

    /// One with no seat keeps the view the game gave them, without its team picker.
    pub fn show_seatless(&mut self, player: Player, hud: &mut HudMask) {
        self.hide_game_ui(player, hud);
    }

    /// The game's team picker stays hidden until the match begins, and its whole
    /// HUD until the last pick; Modlock hides both and gives them back when
    /// the person leaves.
    fn hide_game_ui(&mut self, player: Player, hud: &mut HudMask) {
        if !self.ui_hidden {
            hud.hide_everything(player);
            hud.hide_picker(player);
            self.ui_hidden = true;
        }
    }

    /// Moves the observer pawn the person sees the map through to their team's
    /// spot, at once on a new team and again every VIEW_SECONDS, in case the game
    /// put it back.
    fn hold_view(&mut self, player: Player, team: Team, now: f64) {
        let slot = player.slot();
        let known = self.held.take();
        let same_team = known.as_ref().is_some_and(|known| known.team == team);
        let fresh = |known: &HeldView| now - known.at < VIEW_SECONDS;
        if same_team && known.as_ref().is_some_and(fresh) {
            self.held = known;
            return;
        }
        // Finding the observer walks every entity, which stalls the server, so
        // the one found is kept for the connection and sought again only when
        // moving it fails.
        let spot = spot_of(team);
        let move_to = |entity: Option<u32>| {
            entity.is_some_and(|entity| {
                move_entity(entity, Some(&spot.position), Some(&spot.facing), None)
            })
        };
        let (mut observer, mut home) = match known {
            Some(known) => (known.observer, known.home),
            None => (None, None),
        };
        let mut moved = move_to(observer);
        if !moved {
            let found = observer_of(slot);
            if let Some(found) = found.filter(|found| Some(*found) != observer) {
                home = entity_position(found);
            }
            observer = found;
            moved = move_to(observer);
        }
        if moved && !same_team {
            log!("draft: player {slot} sees team {}'s spot", team.number());
        }
        self.held = Some(HeldView {
            team,
            at: now,
            observer: observer.filter(|_| moved),
            home,
        });
    }

    /// The observer the draft moved goes back where the game kept it: the game
    /// takes a person's observer up again as their hero dies, and the server
    /// crashed as such a hero respawned, the game moving a body with no model.
    pub fn restore(&mut self, player: Player) {
        let held = std::mem::take(self).held;
        let Some((observer, home)) = held.and_then(|view| view.observer.zip(view.home)) else {
            return;
        };
        let EntityPlacement {
            position, facing, ..
        } = home;
        let back = move_entity(observer, Some(&position), Some(&facing), None);
        log!(
            "draft: observer of player {} {} at {} {} {}",
            player.slot(),
            if back { "back" } else { "not back" },
            position.x.round(),
            position.y.round(),
            position.z.round()
        );
    }
}
