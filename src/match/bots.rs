use modlock::console;
use modlock::prelude::*;

/// The game's ECitadelBotDifficulty: Easy is 1, the game's default, Medium 2,
/// Hard 3 and Nightmare 4.
const NIGHTMARE: i32 = 4;

/// A bot takes its difficulty as it is created, and a console variable set in a
/// frame applies only after it, so this runs well before the bots join: as a
/// world starts and as a draft does.
pub fn toughen_bots() {
    console::citadel_default_bot_difficulty().set(NIGHTMARE);
    // Set to zero, they sharpen the bots past their difficulty.
    let sharpness = [
        console::citadel_bot_brain_aim_inaccuracy(),
        console::citadel_bot_brain_enemy_reaction_time(),
    ];
    for variable in sharpness {
        // With no value the console prints the variable's value before.
        server_command(variable.name);
        variable.set(0.0_f32);
    }
}

/// The game runs a bot's brain only in a bot match: without
/// citadel_solo_bot_match a bot add_bot adds stands where it spawns, and with it
/// the bots walk their lanes and fight.
pub fn wake_bots() {
    console::citadel_solo_bot_match().set(true);
}

/// Runs as a world starts, so none starts in the bot match. A person in the bot
/// match has crashed the server (an access violation in server.dll, twice in
/// some ten matches); without it, though, the bots stand still once a person
/// plays.
pub fn sleep_bots() {
    console::citadel_solo_bot_match().set(false);
}
