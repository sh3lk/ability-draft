use modlock::prelude::*;
use modlock::ui::*;

use super::board::{ease, lit, question_mark};
use super::lobby::{head, SIDE, STRIP_PADDING, TILE_GAP, TILE_WIDTH, WINDOW_WIDTH};
use super::sounds::Sound;
use super::text::{team_name, Word};
use super::theme::{team_color, team_tint, Color};
use crate::draft::{hero_card, Draft, PoolAbility, Seat, Team, ULTIMATE};
use crate::flow::AbilityDraft;

const TILE_HEIGHT: i32 = 172;
const CARD_WIDTH: i32 = 45;
const CARD_HEIGHT: i32 = 60;
/// A seat's key, with its 2 pixel frame.
const KEY_SIZE: i32 = 28;
const KEY_GAP: i32 = 4;

/// What one with no seat sees once the lobby is over: every seat of the draft
/// with what it drafted, each bot's a button that takes it. With no bot left
/// the window only shows that.
pub fn draw_seats(player: Player, draft: &Draft, playing: bool) {
    let hint = if playing {
        Word::JOIN_MATCH
    } else {
        Word::JOIN_DRAFT
    };
    show(
        player,
        ui! {
            <panel style={{ width: percent(100), height: percent(100), background: Color::LOBBY_SHADE }}>
                <panel style={{
                    width: WINDOW_WIDTH, horizontal_align: Align::Center, vertical_align: Align::Center,
                    flow: Flow::Down, background: Color::LOBBY_WINDOW,
                }}>
                    {head(hint, None)}
                    <panel style={{ width: percent(100), flow: Flow::Down, padding: [SIDE, SIDE, 6, SIDE] }}>
                        {team_strip(draft, Team::HiddenKing)}
                        {team_strip(draft, Team::Archmother)}
                    </panel>
                    <panel style={{ width: percent(100), height: 56, padding: [0, SIDE], background: Color::WELL }}>
                        <label
                            text={Word::SEAT_AS_IS}
                            style={{ vertical_align: Align::Center, font_size: 14, color: Color::MUTED }}
                        />
                    </panel>
                </panel>
            </panel>
        },
    );
}

/// A team's strip: its line, its name and how many bots it has, and its seats as tiles.
fn team_strip(draft: &Draft, team: Team) -> Element {
    let seats = draft.seats.iter().enumerate();
    let seats: Vec<(usize, &Seat)> = seats.filter(|(_, seat)| seat.team == team).collect();
    let bots = seats.iter().filter(|(_, seat)| seat.is_bot()).count();
    let color = team_color(team);
    let tiles = seats
        .iter()
        .enumerate()
        .map(|(at, (index, seat))| seat_tile(seat, *index, at).key(*index));
    let unit = if bots == 1 { Word::BOT } else { Word::BOTS };
    ui! {
        <panel style={{
            width: percent(100), flow: Flow::Down, margin: [0, 0, 12, 0], background: team_tint(team),
        }}>
            <panel style={{ width: percent(100), height: 3, background: color }} />
            <panel style={{ width: percent(100), flow: Flow::Down, padding: STRIP_PADDING }}>
                <panel style={{ width: percent(100), height: 28, flow: Flow::Right, margin: [0, 0, 8, 0] }}>
                    <label
                        text={team_name(team)}
                        style={{
                            vertical_align: Align::Center, font_size: 20, face: Face::Block, uppercase: true,
                            letter_spacing: 1, color: color,
                        }}
                    />
                    <label
                        text={format!("{bots} {unit}")}
                        style={{
                            vertical_align: Align::Center, margin: [0, 0, 0, 12], font_size: 18,
                            face: Face::Block, uppercase: true, color: Color::TEXT,
                        }}
                    />
                </panel>
                <panel style={{ flow: Flow::Right }}>
                    {tiles}
                </panel>
            </panel>
        </panel>
    }
}

/// A seat's tile, at its place in the row: its hero, who holds it and its four
/// keys. A bot's is a button whole, which takes the seat; a person's is not.
fn seat_tile(seat: &Seat, index: usize, at: usize) -> Element {
    let bot = seat.is_bot();
    let card: Element = match seat.hero {
        Some(hero) => ui! {
            <image
                src={hero_card(hero)}
                style={{ width: CARD_WIDTH, height: CARD_HEIGHT, horizontal_align: Align::Center }}
            />
        },
        None => {
            let framed = style! {
                width: CARD_WIDTH, height: CARD_HEIGHT, horizontal_align: Align::Center,
                border_width: 2, border_color: Color::EDGE,
            };
            question_mark(framed, CARD_HEIGHT, 24)
        }
    };
    let mut name = seat.name.clone();
    if bot {
        name += &format!(" · {}", Word::BOT);
    } else if seat.away {
        name += &format!(" · {}", Word::AWAY);
    }
    let keys = seat
        .picks
        .iter()
        .enumerate()
        .map(|(slot, ability)| key_cell(*ability, slot).key(slot));
    let (status, fill, ink) = match bot {
        true => (Word::TAKE_SEAT, Color::ACCENT, Color::ON_ACCENT),
        false => (Word::PLAYER_TAG, Color::WELL, Color::MUTED),
    };
    let inside = ui! {
        <panel style={{ width: percent(100), height: percent(100) }}>
            <panel style={{ width: percent(100), flow: Flow::Down, margin: [8, 0, 0, 0] }}>
                {card}
                <label
                    text={seat.hero.map_or("", |hero| hero.title)}
                    style={{
                        width: percent(100), height: 16, margin: [4, 0, 0, 0], text_align: Align::Center,
                        font_size: 13, face: Face::Block, uppercase: true, color: team_color(seat.team),
                    }}
                />
                <label
                    text={name}
                    style={{
                        width: percent(100), height: 16, margin: [4, 0, 0, 0], text_align: Align::Center,
                        font_size: 12, color: if bot { Color::TEXT } else { Color::MUTED },
                    }}
                />
                <panel style={{ flow: Flow::Right, horizontal_align: Align::Center, margin: [4, 0, 0, 0] }}>
                    {keys}
                </panel>
            </panel>
            <label
                text={status}
                style={{
                    width: percent(100), height: 24, vertical_align: Align::End, padding: [5, 0, 0, 0],
                    background: fill, text_align: Align::Center, font_size: 12, face: Face::Block,
                    uppercase: true, letter_spacing: 1, color: ink,
                }}
            />
        </panel>
    };
    let place = style! {
        width: TILE_WIDTH, height: TILE_HEIGHT, margin: [0, 0, 0, if at == 0 { 0 } else { TILE_GAP }],
        border_width: 2, border_color: Color::CLEAR_EDGE,
    };
    if !bot {
        let style = place.merge(style! { background: Color::WELL });
        return panel().style(style).child(inside).into();
    }
    button()
        .style(place.merge(style! { background: Color::CARD, transition: ease() }))
        .hover(lit())
        .sound(Sound::PRESS)
        .on_press(move |draft: &mut AbilityDraft, player: Player| draft.take_seat(player, index))
        .child(inside)
        .into()
}

/// One key of a seat: its drafted ability, or an empty box; the ultimate's stands in its own frame.
fn key_cell(ability: Option<&PoolAbility>, slot: usize) -> Element {
    let edge = match (slot == ULTIMATE, ability) {
        (true, Some(_)) => Color::ULTIMATE,
        (true, None) => Color::ULTIMATE_FAINT,
        (false, _) => Color::EDGE,
    };
    let style = style! {
        width: KEY_SIZE, height: KEY_SIZE, margin: [0, 0, 0, if slot == 0 { 0 } else { KEY_GAP }],
        background: Color::WELL, border_width: 2, border_color: edge,
    };
    match ability {
        Some(ability) => image().src(ability.icon).style(style).into(),
        None => panel().style(style).into(),
    }
}
