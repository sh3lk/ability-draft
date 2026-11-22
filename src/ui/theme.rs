use crate::draft::Team;

/// The colors the mod paints with, each 0xRRGGBBAA.
pub struct Color;

impl Color {
    pub const GOLD: u32 = 0xffd3_4dff;
    pub const GOLD_HOVER: u32 = 0xffe0_7aff;
    pub const ON_GOLD: u32 = 0x1414_14ff;
    pub const TEXT: u32 = 0xe8ed_f2ff;
    pub const MUTED: u32 = 0x8b98_a5ff;
    pub const GREEN: u32 = 0x7bd8_8fff;
    pub const ULTIMATE: u32 = 0xb48c_ffff;
    pub const TIMER_RED: u32 = 0xff6b_6bff;
    pub const TURN_RED: u32 = 0xff4d_4dff;
    /// The cross over a drafted ability.
    pub const TAKEN_CROSS: u32 = 0xff3b_30ff;
    pub const TURN_RED_FILL: u32 = 0xff4d_4d22;

    // A card that does not stand out keeps its frame's width in these.
    pub const GOLD_CLEAR: u32 = 0xffd3_4d00;
    pub const TURN_RED_CLEAR: u32 = 0xff4d_4d00;

    // The backgrounds take the color of the game's tooltip window.
    pub const LOBBY_WINDOW: u32 = 0x1817_16ee;
    pub const STATUS_BAR: u32 = 0x1817_16e8;
    pub const QUEUE_BAR: u32 = 0x1817_1699;
    /// Card fills a seat, a board hero or a small button.
    pub const CARD: u32 = 0x2422_1ff0;
    pub const CARD_HOVER: u32 = 0x2e2b_27f0;
    pub const CARD_ON_TURN: u32 = 0x2a14_14f0;
    /// Well fills an empty picture or slot.
    pub const WELL: u32 = 0x0f0e_0dff;
    /// Edge frames a card or slot that stands out in no way.
    pub const EDGE: u32 = 0x4542_3dff;

    pub const LOBBY_SHADE: u32 = 0x0000_0080;
    pub const DRAFT_SHADE: u32 = 0x0000_00b0;

    pub const OPEN_SEAT: u32 = 0x0f0e_0d80;
    pub const OPEN_SEAT_EDGE: u32 = 0x2a33_3dff;
    pub const OPEN_SEAT_TEXT: u32 = 0x5b66_72ff;

    pub const REMOVE_BOT_HOVER: u32 = 0x3a1c_1cff;

    /// The HUD's stylesheet paints every button grey and rings it in a wide white
    /// border on hover, which shifts the board; a button's own background and border
    /// win.
    pub const CLEAR_FILL: u32 = 0x0000_0001;
    pub const CLEAR_EDGE: u32 = 0xffff_ff00;
    pub const LIT: u32 = 0xffff_ffaa;

    pub const AMBER: u32 = 0xf0a0_3cff;
    pub const AMBER_TINT: u32 = 0x2a1c_0c99;
    pub const SAPPHIRE: u32 = 0x5b9d_ffff;
    pub const SAPPHIRE_TINT: u32 = 0x0c1c_2e99;
}

/// How much of what is taken or out of reach shows.
pub struct Dim;

impl Dim {
    pub const TAKEN_TURN: f32 = 0.3;
    pub const TAKEN_HERO: f32 = 0.25;
    pub const BLOCKED_HERO: f32 = 0.6;
    pub const TAKEN_ABILITY: f32 = 0.2;
    pub const BLOCKED_ABILITY: f32 = 0.55;
}

pub fn team_color(team: Team) -> u32 {
    match team {
        Team::HiddenKing => Color::AMBER,
        Team::Archmother => Color::SAPPHIRE,
    }
}

pub fn team_tint(team: Team) -> u32 {
    match team {
        Team::HiddenKing => Color::AMBER_TINT,
        Team::Archmother => Color::SAPPHIRE_TINT,
    }
}
