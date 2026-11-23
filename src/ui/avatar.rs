use modlock::prelude::*;
use modlock::ui::*;

use super::theme::Color;

/// How much bigger than its frame the avatar is drawn: the game rounds an
/// avatar's picture into a circle, by its own style sheet, and a circle this
/// much wider than a square covers the square to its corners.
const OVER_FRAME: f32 = 1.42;

/// A player's Steam picture as a square of size pixels, styled by style: the
/// game's round picture, drawn bigger than its frame and cut to it.
pub fn square_avatar(steam_id: u64, size: i32, style: Style) -> Element {
    let frame = style! {
        width: size, height: size, background: Color::WELL,
        overflow_x: Overflow::Clip, overflow_y: Overflow::Clip,
    }
    .merge(style);
    let picture = avatar().steam_id(steam_id).style(style! {
        width: percent(100), height: percent(100),
        transform: Transform {
            scale_x: Some(OVER_FRAME),
            scale_y: Some(OVER_FRAME),
            ..Default::default()
        },
    });
    panel().style(frame).child(picture).into()
}
