use crate::draft::Team;

/// The words the mod shows.
pub struct Word;

impl Word {
    pub const TITLE: &'static str = "Ability Draft";
    pub const PREVIEW: &'static str = "Study the pool";
    pub const PICKING: &'static str = "Picking";
    pub const YOUR_TURN: &'static str = "Your turn!";
    pub const SWAP_KEYS: &'static str = "Tap a slot, then another to swap";
    pub const SWAP_WITH: &'static str = "Tap the slot to swap with";
    pub const HIDDEN_KING: &'static str = "The Hidden King";
    pub const ARCHMOTHER: &'static str = "The Archmother";
    pub const BOT: &'static str = "bot";
    pub const AWAY: &'static str = "left";
    pub const ADD_BOT: &'static str = "+ bot";
    pub const CHOOSE_TEAM: &'static str = "Pick a team and press Ready";
    pub const JOIN_TEAM: &'static str = "Join this team";
    pub const UNREADY_BUTTON: &'static str = "Not ready";
    pub const WAITING: &'static str = "Waiting";
    pub const ALL_READY: &'static str = "Everyone is ready; the draft starts in";
    pub const OPEN_SEAT: &'static str = "Open";
    pub const NO_SEAT: &'static str = "Both teams are full; you get the first seat that opens";
    pub const BOT_TAG: &'static str = "BOT";
    pub const YOU: &'static str = "you";
    pub const YOUR_TEAM: &'static str = "Your team";
    pub const READY: &'static str = "Ready";
    pub const PREPARING: &'static str = "Heroes are taking the field…";
    pub const HERO_LOCKED: &'static str = "The draft gives your hero; it cannot change.";
    pub const HERO_IN_DRAFT: &'static str = "Heroes are picked in the draft.";
    pub const JOIN_DRAFT: &'static str = "Draft in progress. Take a bot's seat to join";
    pub const JOIN_MATCH: &'static str = "Match in progress. Take a bot's seat to play";
    pub const BOTS: &'static str = "bots";
    pub const TAKE_SEAT: &'static str = "Take seat";
    pub const PLAYER_TAG: &'static str = "Player";
    pub const SEAT_AS_IS: &'static str = "You get the bot's hero and abilities as they are";
    pub const BROKER: &'static str = "Broker";
    pub const BROKER_NEVER: &'static str = "Never";
    pub const MINUTES: &'static str = "min";
}

pub fn team_name(team: Team) -> &'static str {
    match team {
        Team::HiddenKing => Word::HIDDEN_KING,
        Team::Archmother => Word::ARCHMOTHER,
    }
}
