//! The stages of the mod, each with the data it alone needs. A stage's frame
//! answers the stage that goes on, itself or the next one, which takes what
//! it needs of the old one's data; the rest ends with the stage.

mod drafting;
mod heroes;
mod lobby;
mod playing;

pub use drafting::Drafting;
pub use heroes::{Heroes, Preparing};
pub use lobby::Lobby;
pub use playing::Playing;

use crate::broker::BrokerOpening;
use crate::draft::Rng;
use crate::person::People;
use crate::r#match::{HeroHold, MatchHold};
use crate::ui::paint_over;

/// What outlives a stage.
#[derive(Default)]
pub struct Shared {
    /// The time of the frame, in seconds.
    pub now: f64,
    pub rng: Rng,
    /// When the Broker first opens, as the lobby chose; kept from one lobby to the next.
    pub broker_opening: BrokerOpening,
    pub people: People,
    /// The match stands still until the heroes take the field: no clock, no
    /// lanes, and nobody on the map. The game keeps the hold, so it is lifted
    /// by hand.
    pub match_hold: MatchHold,
    /// The drafters' heroes wait with their input blocked, which the game keeps too.
    pub hero_hold: HeroHold,
}

pub enum Stage {
    Lobby(Lobby),
    Drafting(Drafting),
    /// The match made ready after the picks: the tooltips' helpers leave, since
    /// the game makes no bot on a team of six and they fill team 3 until they
    /// have left; the seats' bots join once the match has started again.
    Preparing(Preparing),
    /// The drafted heroes taking the field.
    Heroes(Heroes),
    Playing(Playing),
    /// From the game's end of the match until the next world: each person gets
    /// the game's HUD back, since the game's own lobby shows the same HUD.
    Over,
}

impl Default for Stage {
    fn default() -> Self {
        Stage::Lobby(Lobby::default())
    }
}

impl Stage {
    pub fn name(&self) -> &'static str {
        match self {
            Stage::Lobby(_) => "lobby",
            Stage::Drafting(_) => "drafting",
            Stage::Preparing(_) => "preparing",
            Stage::Heroes(_) => "heroes",
            Stage::Playing(_) => "playing",
            Stage::Over => "over",
        }
    }

    /// Runs one frame of the stage and answers the stage that goes on.
    pub fn frame(self, shared: &mut Shared) -> Stage {
        match self {
            Stage::Lobby(lobby) => lobby.frame(shared),
            Stage::Drafting(drafting) => drafting.frame(shared),
            Stage::Preparing(preparing) => preparing.frame(shared),
            Stage::Heroes(heroes) => heroes.frame(shared),
            Stage::Playing(playing) => playing.frame(shared),
            Stage::Over => {
                paint_over(&mut shared.people);
                Stage::Over
            }
        }
    }
}

/// Those waiting through a lobby or a draft stay as they joined, on no team
/// of the game's and without a hero, under the mod's screen, which covers the
/// game's view; each has the game's team picker hidden until the match begins.
fn hide_pickers(shared: &mut Shared) {
    for person in shared.people.iter_mut() {
        person.hud.hide_picker(person.player());
    }
}
