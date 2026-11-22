use modlock::entity::{CCitadelGameRules, Class};
use modlock::prelude::*;

/// EGameState's PreGameWait, GameInProgress and PostGame.
pub const PRE_GAME_WAIT: u32 = 6;
pub const GAME_IN_PROGRESS: u32 = 7;
pub const POST_GAME: u32 = 8;

/// The game's rules, which a world has once its match is set up.
pub fn game_rules() -> Option<CCitadelGameRules> {
    let found = find_entities("citadel_gamerules");
    found.first().map(|rules| CCitadelGameRules::of(*rules))
}
