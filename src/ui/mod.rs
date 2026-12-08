//! What the rest of the mod takes from ui.

/// A Style with the members named, each set from whatever stands for it, as a
/// tag's style between two pairs of braces is; every other member is unset.
macro_rules! style {
    ($($member:ident: $value:expr),* $(,)?) => {
        ::modlock::Style {
            $($member: ::modlock::ui::Set::set_as($value),)*
            ..::core::default::Default::default()
        }
    };
}

mod avatar;
mod board;
mod cues;
mod helper;
mod hud;
mod lobby;
mod painter;
mod seats;
mod sounds;
mod tab;
mod text;
mod theme;

pub use cues::Cues;
pub use helper::{Tips, TooltipHelpers};
pub use hud::HudMask;
pub use painter::{paint_draft, paint_lobby, paint_over, paint_playing, release_screens, Screen};
pub use tab::{send_tab, show_own_abilities};
pub use text::Word;
