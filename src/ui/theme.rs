use crate::draft::Team;

/// The colors the mod paints with, each 0xRRGGBBAA.
pub struct Color;

impl Color {
    /// The accent of what belongs to no team, as the game's menus have it:
    /// deadlockGreenDark of its base styles, lit to deadlockGreen on hover.
    pub const ACCENT: u32 = 0x47a3_6cff;
    pub const ACCENT_HOVER: u32 = 0x69e7_99ff;
    pub const ON_ACCENT: u32 = 0x1414_14ff;
    pub const TEXT: u32 = 0xe8ed_f2ff;
    pub const MUTED: u32 = 0x8b98_a5ff;
    pub const ULTIMATE: u32 = 0xb48c_ffff;
    /// The frame of a seat's ultimate key while it holds nothing.
    pub const ULTIMATE_FAINT: u32 = 0xb48c_ff73;
    /// The turn's color: the game's own green, deadlockGreenDark of its base styles.
    pub const TURN: u32 = 0x47a3_6cff;
    pub const TURN_FILL: u32 = 0x47a3_6c22;

    // A card that does not stand out keeps its frame's width in these.
    pub const TURN_CLEAR: u32 = 0x47a3_6c00;

    // The backgrounds take the color of the game's tooltip window.
    pub const LOBBY_WINDOW: u32 = 0x1817_16ee;
    pub const STATUS_BAR: u32 = 0x1817_16e8;
    pub const QUEUE_BAR: u32 = 0x1817_1699;
    /// Card fills a seat, a board hero or a small button.
    pub const CARD: u32 = 0x2422_1ff0;
    pub const CARD_HOVER: u32 = 0x2e2b_27f0;
    pub const CARD_ON_TURN: u32 = 0x1426_1bf0;
    /// Well fills an empty picture or slot.
    pub const WELL: u32 = 0x0f0e_0dff;
    /// Edge frames a card or slot that stands out in no way.
    pub const EDGE: u32 = 0x4542_3dff;

    // The lobby and the draft cover the whole screen, the game's HUD with it:
    // hiding the HUD is not given back alike in Modlock and in Hyperline.
    pub const LOBBY_SHADE: u32 = 0x0f0e_0dff;
    pub const DRAFT_SHADE: u32 = 0x0f0e_0dff;

    pub const CLEAR_EDGE: u32 = 0xffff_ff00;

    pub const AMBER: u32 = 0xf0a0_3cff;
    pub const AMBER_TINT: u32 = 0x2a1c_0c99;
    pub const SAPPHIRE: u32 = 0x5b9d_ffff;
    pub const SAPPHIRE_TINT: u32 = 0x0c1c_2e99;
    // The tints without their see-through, for a taken hero's group.
    pub const AMBER_SOLID: u32 = 0x2a1c_0cff;
    pub const SAPPHIRE_SOLID: u32 = 0x0c1c_2eff;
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

/// The team's tint without its see-through.
pub fn team_solid(team: Team) -> u32 {
    match team {
        Team::HiddenKing => Color::AMBER_SOLID,
        Team::Archmother => Color::SAPPHIRE_SOLID,
    }
}
