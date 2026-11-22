/// The game's sound events the mod plays.
pub struct Sound;

impl Sound {
    pub const START: &'static str = "UI.ItemDraft.Start";
    pub const END: &'static str = "UI.ItemDraft.End";
    pub const SCROLL: &'static str = "UI.ItemDraft.RevolverSpin";
    pub const YOUR_TURN: &'static str = "UI.Matchmake.Made";
    pub const TICK: &'static str = "Gameplay.Pause.Resume.Countdown.Tick";
    pub const OWN_ABILITY: &'static str = "UI.Shop.Ability.Upgrade";
    pub const OWN_HERO: &'static str = "UI.Roster.Confirm";
    pub const REFUSE: &'static str = "UI.Settings.Error";
    pub const READY: &'static str = "UI.PlayMenu.Activate";
    pub const PRESS: &'static str = "UI.MainMenu.Activate";
}

/// Keeps the scroll's first run of clicks: the item draft's spin clicks for about
/// 0.65 seconds, rests, then clicks on for two more.
pub const SCROLL_SECONDS: f32 = 0.6;

pub const COUNTDOWN_SECONDS: u64 = 3;
