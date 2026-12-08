use modlock::prelude::*;
use modlock::ui::*;

use super::avatar::square_avatar;
use super::sounds::Sound;
use super::text::{team_name, Word};
use super::theme::{team_color, team_tint, Color};
use crate::broker::{BrokerOpening, BROKER_OPENINGS};
use crate::draft::{Team, TEAM_SEATS};
use crate::flow::AbilityDraft;
use crate::lobby::{LobbyBot, LobbyPerson, LobbyState};

pub(super) const TILE_WIDTH: i32 = 138;
const TILE_HEIGHT: i32 = 128;
pub(super) const TILE_GAP: i32 = 6;
const FACE_SIZE: i32 = 52;
pub(super) const SIDE: i32 = 18;
pub(super) const STRIP_PADDING: i32 = 10;
/// The window holds a team's six seats in one row.
pub(super) const WINDOW_WIDTH: i32 = TEAM_SEATS as i32 * TILE_WIDTH
    + (TEAM_SEATS as i32 - 1) * TILE_GAP
    + 2 * (SIDE + STRIP_PADDING);

/// The lobby's window: its head with the Broker's opening, each team's strip
/// of six seats, one team under the other, and its foot with the ready count
/// and the Ready button.
pub fn draw_lobby(player: Player, view: &LobbyState) {
    let me = view
        .people
        .iter()
        .find(|person| person.slot == player.slot());
    show(
        player,
        ui! {
            <panel style={{ width: percent(100), height: percent(100), background: Color::LOBBY_SHADE }}>
                <panel style={{
                    width: WINDOW_WIDTH, horizontal_align: Align::Center, vertical_align: Align::Center,
                    flow: Flow::Down, background: Color::LOBBY_WINDOW,
                }}>
                    {head(Word::CHOOSE_TEAM, Some(broker_button(view.broker)))}
                    <panel style={{ width: percent(100), flow: Flow::Down, padding: [SIDE, SIDE, 6, SIDE] }}>
                        {team_strip(Team::HiddenKing, me, view)}
                        {team_strip(Team::Archmother, me, view)}
                    </panel>
                    {foot(me, view)}
                </panel>
            </panel>
        },
    );
}

/// A window's head: the mod's name, what to do in the window, and a button at its right.
pub(super) fn head(hint: &str, action: Option<Element>) -> Element {
    ui! {
        <panel style={{ width: percent(100), flow: Flow::Down }}>
            <panel style={{ width: percent(100), height: 66, flow: Flow::Right, padding: [0, SIDE] }}>
                <label
                    text={Word::TITLE}
                    style={{
                        vertical_align: Align::Center, font_size: 28, face: Face::Block, bold: true,
                        uppercase: true, letter_spacing: 1, color: Color::ACCENT,
                    }}
                />
                <label
                    text={hint}
                    style={{
                        width: FILL, vertical_align: Align::Center, margin: [6, 0, 0, 14], font_size: 14,
                        color: Color::MUTED,
                    }}
                />
                {action}
            </panel>
            <panel style={{ width: percent(100), height: 2, background: Color::ACCENT }} />
        </panel>
    }
}

/// When the Broker first opens, which anyone in the lobby may change: each
/// press takes the next choice.
fn broker_button(chosen: BrokerOpening) -> Element {
    let at = BROKER_OPENINGS
        .iter()
        .position(|opening| *opening == chosen);
    let next = at.map_or(chosen, |at| {
        BROKER_OPENINGS[(at + 1) % BROKER_OPENINGS.len()]
    });
    let shown = match chosen {
        BrokerOpening::Never => Word::BROKER_NEVER.to_owned(),
        _ => format!("{} {}", chosen.minutes(), Word::MINUTES),
    };
    ui! {
        <button
            style={{
                height: 38, vertical_align: Align::Center, flow: Flow::Right, padding: [0, 14],
                background: Color::CARD, border_width: 2, border_color: Color::EDGE,
            }}
            hover={{ background: Color::CARD_HOVER, border_width: 2, border_color: Color::TEXT }}
            on_press={move |draft: &mut AbilityDraft, _: Player| draft.choose_broker(next)}
        >
            <label
                text={Word::BROKER}
                style={{
                    vertical_align: Align::Center, margin: [0, 10, 0, 0], font_size: 13, face: Face::Block,
                    uppercase: true, letter_spacing: 1.5, color: Color::MUTED,
                }}
            />
            <label
                text={shown}
                style={{
                    vertical_align: Align::Center, font_size: 17, face: Face::Block, uppercase: true,
                    color: Color::TEXT,
                }}
            />
        </button>
    }
}

/// The count of those ready, or the countdown once all are, and the Ready
/// button of one with a seat.
fn foot(me: Option<&LobbyPerson>, view: &LobbyState) -> Element {
    let ready_count = view.people.iter().filter(|person| person.ready).count();
    let count: Element = match view.starts_in {
        Some(starts_in) => ui! {
            <label
                text={format!("{} {starts_in}", Word::ALL_READY)}
                style={{
                    width: FILL, vertical_align: Align::Center, font_size: 18, bold: true,
                    color: Color::ACCENT,
                }}
            />
        },
        None => ui! {
            <panel style={{ width: FILL, vertical_align: Align::Center, flow: Flow::Right }}>
                <label
                    text={Word::READY}
                    style={{
                        vertical_align: Align::Center, margin: [6, 10, 0, 0], font_size: 16,
                        face: Face::Block, uppercase: true, letter_spacing: 1.5, color: Color::MUTED,
                    }}
                />
                <label
                    text={format!("{ready_count} / {}", view.people.len())}
                    style={{
                        vertical_align: Align::Center, font_size: 30, face: Face::Block, bold: true,
                        color: Color::TEXT,
                    }}
                />
            </panel>
        },
    };
    let action: Element = match me {
        Some(me) => ready_button(me.ready),
        None => ui! {
            <label
                text={Word::NO_SEAT}
                style={{ vertical_align: Align::Center, font_size: 14, color: Color::MUTED }}
            />
        },
    };
    ui! {
        <panel style={{
            width: percent(100), height: 80, flow: Flow::Right, padding: [0, SIDE], background: Color::WELL,
        }}>
            {count}
            {action}
        </panel>
    }
}

fn ready_button(ready: bool) -> Element {
    ui! {
        <button
            style={{
                width: 320, height: 52, vertical_align: Align::Center,
                background: if ready { Color::CARD } else { Color::ACCENT }, border_width: 2,
                border_color: if ready { Color::EDGE } else { Color::ACCENT },
            }}
            hover={{ background: if ready { Color::CARD_HOVER } else { Color::ACCENT_HOVER } }}
            on_press={AbilityDraft::toggle_ready}
            sound={Sound::READY}
        >
            <label
                text={if ready { Word::UNREADY_BUTTON } else { Word::READY }}
                style={{
                    horizontal_align: Align::Center, vertical_align: Align::Center, font_size: 22,
                    face: Face::Block, bold: true, uppercase: true, letter_spacing: 1.5,
                    color: if ready { Color::TEXT } else { Color::ON_ACCENT },
                }}
            />
        </button>
    }
}

/// A team's strip: its line, its name and count with its buttons, and its six
/// seats as tiles, all of them shown: people first, then bots, then the open ones.
fn team_strip(team: Team, me: Option<&LobbyPerson>, view: &LobbyState) -> Element {
    let people = view.people.iter().filter(|person| person.team == team);
    let bots = view.bots.iter().filter(|bot| bot.team == team);
    let color = team_color(team);
    let mut tiles: Vec<Element> = Vec::new();
    for person in people {
        let mine = me.is_some_and(|me| me.slot == person.slot);
        tiles.push(person_tile(person, mine, tiles.len()).key(format!("p{}", person.slot)));
    }
    for bot in bots {
        tiles.push(bot_tile(bot, tiles.len()).key(format!("b{}", bot.index)));
    }
    let taken = tiles.len();
    for at in taken..TEAM_SEATS {
        tiles.push(open_tile(at).key(format!("e{at}")));
    }
    let has_room = taken < TEAM_SEATS;
    let own = me.is_some_and(|me| me.team == team);
    let mark = own.then(|| ui! {
        <label
            text={Word::YOUR_TEAM}
            style={{
                vertical_align: Align::Center, margin: [0, 0, 0, 12], font_size: 13, face: Face::Block,
                uppercase: true, letter_spacing: 1.5, color: color,
            }}
        />
    });
    let join = me.filter(|me| me.team != team && has_room).map(|_| {
        let join = move |draft: &mut AbilityDraft, player: Player| draft.join_team(player, team);
        strip_button(
            Word::JOIN_TEAM,
            style! { background: color, border_color: color },
            style! { background: Color::TEXT, border_color: Color::TEXT },
            Color::ON_ACCENT,
            join,
        )
    });
    let add_bot = has_room.then(|| {
        let add = move |draft: &mut AbilityDraft, _: Player| draft.seat_bot(team);
        strip_button(
            Word::ADD_BOT,
            style! { background: Color::CARD, border_color: Color::EDGE },
            style! { background: Color::CARD_HOVER, border_color: Color::TEXT },
            Color::TEXT,
            add,
        )
    });
    ui! {
        <panel style={{
            width: percent(100), flow: Flow::Down, margin: [0, 0, 12, 0], background: team_tint(team),
        }}>
            <panel style={{ width: percent(100), height: 3, background: color }} />
            <panel style={{ width: percent(100), flow: Flow::Down, padding: STRIP_PADDING }}>
                <panel style={{ width: percent(100), height: 34, flow: Flow::Right, margin: [0, 0, 8, 0] }}>
                    <label
                        text={team_name(team)}
                        style={{
                            vertical_align: Align::Center, font_size: 20, face: Face::Block, uppercase: true,
                            letter_spacing: 1, color: color,
                        }}
                    />
                    <label
                        text={format!("{taken} / {TEAM_SEATS}")}
                        style={{
                            width: FILL, vertical_align: Align::Center, margin: [0, 0, 0, 12], font_size: 18,
                            face: Face::Block, color: Color::TEXT,
                        }}
                    />
                    {mark}
                    {join}
                    {add_bot}
                </panel>
                <panel style={{ flow: Flow::Right }}>
                    {tiles}
                </panel>
            </panel>
        </panel>
    }
}

/// A seat's tile, at its place in the row, with the gap before it.
fn tile(at: usize) -> Style {
    style! {
        width: TILE_WIDTH, height: TILE_HEIGHT, margin: [0, 0, 0, if at == 0 { 0 } else { TILE_GAP }],
    }
}

/// The line along a tile's foot that says how its seat stands.
fn tile_status(text: &str, ready: bool) -> Element {
    ui! {
        <label
            text={text}
            style={{
                width: percent(100), height: 22, vertical_align: Align::End, padding: [4, 0, 0, 0],
                background: if ready { Color::ACCENT } else { Color::WELL }, text_align: Align::Center,
                font_size: 12, face: Face::Block, uppercase: true, letter_spacing: 1,
                color: if ready { Color::ON_ACCENT } else { Color::MUTED },
            }}
        />
    }
}

fn tile_name(name: String, bold: bool) -> Element {
    ui! {
        <label
            text={name}
            style={{
                horizontal_align: Align::Center, margin: [6, 4, 0, 4], text_align: Align::Center,
                font_size: 14, bold: bold, color: Color::TEXT,
            }}
        />
    }
}

/// One's own tile stands in a frame of one's team's color.
fn person_tile(person: &LobbyPerson, mine: bool, at: usize) -> Element {
    let style = tile(at).merge(style! {
        background: Color::CARD, border_width: 2,
        border_color: if mine { team_color(person.team) } else { Color::CLEAR_EDGE },
    });
    ui! {
        <panel style={style}>
            <panel style={{ width: percent(100), flow: Flow::Down, margin: [12, 0, 0, 0] }}>
                {square_avatar(person.steam_id, FACE_SIZE, style! { horizontal_align: Align::Center })}
                {tile_name(person.name.clone(), true)}
            </panel>
            {tile_status(if person.ready { Word::READY } else { Word::WAITING }, person.ready)}
        </panel>
    }
}

fn bot_tile(bot: &LobbyBot, at: usize) -> Element {
    let index = bot.index;
    let style = tile(at).merge(style! {
        background: Color::CARD, border_width: 2, border_color: Color::CLEAR_EDGE,
    });
    ui! {
        <panel style={style}>
            <panel style={{ width: percent(100), flow: Flow::Down, margin: [12, 0, 0, 0] }}>
                <label
                    text={Word::BOT_TAG}
                    style={{
                        width: FACE_SIZE, height: FACE_SIZE, horizontal_align: Align::Center,
                        padding: [15, 0, 0, 0], background: Color::WELL, text_align: Align::Center,
                        font_size: 18, face: Face::Block, color: Color::MUTED,
                    }}
                />
                {tile_name(bot.name.clone(), false)}
            </panel>
            {tile_status(Word::BOT_TAG, false)}
            // A button asked to stand at the top stood at the middle, so the
            // button fills a panel that stands at the tile's top right.
            <panel style={{ width: 24, height: 24, horizontal_align: Align::End, margin: [4, 4, 0, 0] }}>
                <button
                    style={{
                        width: percent(100), height: percent(100), background: Color::WELL,
                        border_width: 2, border_color: Color::EDGE,
                    }}
                    hover={{ border_width: 2, border_color: Color::TEXT }}
                    on_press={move |draft: &mut AbilityDraft, _: Player| draft.unseat_bot(index)}
                >
                    <label
                        text="×"
                        style={{
                            horizontal_align: Align::Center, vertical_align: Align::Center, font_size: 14,
                            bold: true, color: Color::MUTED,
                        }}
                    />
                </button>
            </panel>
        </panel>
    }
}

fn open_tile(at: usize) -> Element {
    let style = tile(at).merge(style! { background: Color::WELL });
    ui! {
        <panel style={style}>
            <label
                text={Word::OPEN_SEAT}
                style={{
                    horizontal_align: Align::Center, vertical_align: Align::Center, font_size: 14,
                    color: Color::MUTED,
                }}
            />
        </panel>
    }
}

/// A button of a team's strip, in its resting and hovered colors.
fn strip_button<M>(
    text: &str,
    resting: Style,
    hovered: Style,
    color: u32,
    on_press: impl Pressed<M>,
) -> Element {
    let style = style! {
        height: 34, vertical_align: Align::Center, margin: [0, 0, 0, 8], padding: [0, 16], border_width: 2,
    }
    .merge(resting);
    // The frame is drawn from its width and its color together.
    let hovered = style! { border_width: 2 }.merge(hovered);
    ui! {
        <button style={style} hover={hovered} on_press={on_press} sound={Sound::PRESS}>
            <label
                text={text}
                style={{
                    vertical_align: Align::Center, font_size: 15, face: Face::Block, uppercase: true,
                    letter_spacing: 1, color: color,
                }}
            />
        </button>
    }
}
