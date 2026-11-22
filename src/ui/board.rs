use modlock::prelude::*;
use modlock::ui::*;

use super::helper::Tips;
use super::sounds::{Sound, COUNTDOWN_SECONDS};
use super::text::{team_name, Word};
use super::theme::{team_color, team_tint, Color, Dim};
use crate::draft::{
    drafted, hero_card, Draft, Phase, PoolAbility, Seat, Spot, Team, HERO_COLUMN, POOL_SIZE,
    REGULAR_ABILITIES, ULTIMATE,
};
use crate::flow::AbilityDraft;

const ICON_SIZE: i32 = 56;

/// Its icon in a 2 pixel frame.
const CELL_WIDTH: i32 = ICON_SIZE + 4;
const HEROES_PER_ROW: usize = 3;
const TEAM_WIDTH: i32 = 240;
const CARD_WIDTH: i32 = 52;
const CARD_HEIGHT: i32 = 70;
const GROUP_GAP: i32 = 8;
const COLUMN_GAP: i32 = 14;
// 12 is the padding, 8 the card's 3 pixel frame and 2 pixel gap, 4 each ability's gap.
const GROUP_WIDTH: i32 = 12 + CARD_WIDTH + 8 + REGULAR_ABILITIES as i32 * (CELL_WIDTH + 4);
const CENTER_WIDTH: i32 = HEROES_PER_ROW as i32 * (GROUP_WIDTH + GROUP_GAP) + GROUP_GAP;
const CONTENT_WIDTH: i32 = 2 * TEAM_WIDTH + CENTER_WIDTH + 2 * COLUMN_GAP;
const ULTS_PER_ROW: usize = POOL_SIZE.div_ceil(2);
/// As big as ULTS_PER_ROW of them fill the middle column, each in its 2 pixel frame with a 4 pixel gap.
const ULT_ICON_SIZE: i32 = CENTER_WIDTH / ULTS_PER_ROW as i32 - 8;
const TURN_WIDTH: i32 = 40;
const FACE_SIZE: i32 = 34;
/// As many turns on each side of the current one as reach past the edges of a 1920 pixel wide screen.
const QUEUE_SIDE: usize = (1920 / 2_usize).div_ceil(TURN_WIDTH as usize) + 1;
const SLIDE_SECONDS: f32 = 0.35;
/// The game refuses a bigger screen whole.
const PANEL_LIMIT: usize = 500;
const PING_SIZE: i32 = 22;
/// Two circles fit across an ability's icon.
const PING_CIRCLES: usize = 2;
/// The game's own close cross, white, tinted and centered over each drafted hero and ability.
const TAKEN_CROSS: &str = "s2r://panorama/images/control_icons/24px/x_close.vsvg";
const LINE_HEIGHT: f32 = 1.3;
const SEAT_CARD_HEIGHT: i32 = 62;

/// What every part of the screen is drawn from.
#[derive(Clone, Copy)]
struct Board<'a> {
    draft: &'a Draft,
    /// The viewer's seat index, or None for one who only watches.
    my_seat: Option<usize>,
    seconds_left: u64,
    /// By ability game name, the player whose hero the game's ability window reads.
    tips: &'a Tips,
}

impl Board<'_> {
    fn may_take(&self, spot: Spot) -> bool {
        self.my_seat
            .is_some_and(|seat| self.draft.may_take(seat, spot))
    }
}

/// The order along the top gives up turns at its ends when the screen would hold too many panels.
pub fn draw_draft(
    player: Player,
    my_seat: Option<usize>,
    draft: &Draft,
    seconds_left: u64,
    tips: &Tips,
) {
    let board = Board {
        draft,
        my_seat,
        seconds_left,
        tips,
    };
    let mut screen = draft_screen(board, QUEUE_SIDE);
    let mut panels = screen.panels();
    if panels > PANEL_LIMIT {
        // Each turn dropped from the order takes one face off each end: two panels.
        let dropped = (panels - PANEL_LIMIT).div_ceil(2);
        screen = draft_screen(board, QUEUE_SIDE.saturating_sub(dropped).max(1));
        panels = screen.panels();
    }
    if panels > PANEL_LIMIT {
        log!(
            "draft: the screen holds {panels} panels, past the {PANEL_LIMIT} a player may be shown"
        );
    }
    show(player, screen);
}

fn draft_screen(board: Board, side: usize) -> Element {
    let draft = board.draft;
    ui! {
        <panel style={{ width: percent(100), height: percent(100), background: Color::DRAFT_SHADE }}>
            <panel style={{ width: percent(100), flow: Flow::Down, vertical_align: Align::Center }}>
                {queue(draft, side)}
                <panel style={{
                    width: CONTENT_WIDTH, horizontal_align: Align::Center, flow: Flow::Right, margin: [12, 0, 0, 0],
                }}>
                    {team_box(draft, Team::HiddenKing)}
                    <panel style={{ width: CENTER_WIDTH, flow: Flow::Down, margin: [0, COLUMN_GAP] }}>
                        {status(board)}
                        {ultimates(board)}
                        {heroes(board)}
                    </panel>
                    {team_box(draft, Team::Archmother)}
                </panel>
            </panel>
        </panel>
    }
}

/// Where a part of the belt starts from as it first shows: one turn to the right.
fn enter() -> Style {
    style! { transform: Transform { translate_x: TURN_WIDTH as f32, ..Default::default() } }
}

fn slide() -> Transition {
    Transition {
        seconds: SLIDE_SECONDS,
        ..Default::default()
    }
}

/// Each pick scrolls the belt one turn left. A moved panel's place does not
/// ease, so each of the belt's three parts is a new panel each turn, which
/// starts one turn to the right, where its faces stood the turn before, and
/// slides into place. Every turn takes TURN_WIDTH pixels, so the faces line up.
fn queue(draft: &Draft, side: usize) -> Element {
    let turn = draft.turn;
    let turns = draft.order.len();
    let taken = turn.saturating_sub(side)..turn.min(turns);
    let next = (turn + 1).min(turns)..(turn + 1 + side).min(turns);
    let current = draft
        .order
        .get(turn)
        .and_then(|index| draft.seats.get(*index));
    let face_at = |at: usize| {
        let drafter = draft.seats.get(draft.order[at])?;
        let style = style! {
            width: FACE_SIZE, height: FACE_SIZE, vertical_align: Align::Center,
            margin: [0, (TURN_WIDTH - FACE_SIZE) / 2], border_radius: 4,
            border_width: 2, border_color: team_color(drafter.team),
            opacity: if at < turn { Dim::TAKEN_TURN } else { 1.0 },
        };
        Some(face(drafter, style, FACE_SIZE).key(at))
    };
    ui! {
        <panel style={{
            width: percent(100), height: 48, flow: Flow::Right, background: Color::QUEUE_BAR,
            overflow_x: Overflow::Clip, overflow_y: Overflow::Clip,
        }}>
            <panel style={{
                width: FILL, height: percent(100), overflow_x: Overflow::Show, overflow_y: Overflow::Show,
            }}>
                <panel
                    key={format!("taken{turn}")}
                    style={{
                        height: percent(100), flow: Flow::Right, horizontal_align: Align::End,
                        overflow_x: Overflow::Show, overflow_y: Overflow::Show, transition: slide(),
                    }}
                    enter={enter()}
                >
                    {taken.filter_map(face_at)}
                </panel>
            </panel>
            <panel style={{
                width: TURN_WIDTH, height: TURN_WIDTH, vertical_align: Align::Center, border_radius: 6,
                border_width: 2, border_color: Color::TURN_RED, background: Color::TURN_RED_FILL,
                overflow_x: Overflow::Show, overflow_y: Overflow::Show,
            }}>
                {current.map(|seat| ui! {
                    <panel
                        key={format!("now{turn}")}
                        style={{
                            width: percent(100), height: percent(100),
                            overflow_x: Overflow::Show, overflow_y: Overflow::Show, transition: slide(),
                        }}
                        enter={enter()}
                    >
                        {face(seat, style! {
                            width: FACE_SIZE - 4, height: FACE_SIZE - 4,
                            horizontal_align: Align::Center, vertical_align: Align::Center, border_radius: 4,
                        }, FACE_SIZE - 4)}
                    </panel>
                })}
            </panel>
            <panel style={{
                width: FILL, height: percent(100), overflow_x: Overflow::Show, overflow_y: Overflow::Show,
            }}>
                <panel
                    key={format!("next{turn}")}
                    style={{
                        height: percent(100), flow: Flow::Right,
                        overflow_x: Overflow::Show, overflow_y: Overflow::Show, transition: slide(),
                    }}
                    enter={enter()}
                >
                    {next.filter_map(face_at)}
                </panel>
            </panel>
        </panel>
    }
}

/// The seat's hero, else its person's picture, else a question mark, in a box height pixels tall.
fn face(seat: &Seat, style: Style, height: i32) -> Element {
    if let Some(hero) = seat.hero {
        return image().src(hero.portrait).style(style).into();
    }
    if let Some(steam_id) = seat.steam_id().filter(|steam_id| *steam_id != 0) {
        return avatar().steam_id(steam_id).style(style).into();
    }
    question_mark(style, height, 20)
}

/// A question mark of size pixels, centered in a box height pixels tall.
fn question_mark(style: Style, height: i32, size: i32) -> Element {
    let top = ((height as f32 - size as f32 * LINE_HEIGHT) / 2.0).max(0.0);
    let style = style! { background: Color::WELL }
        .merge(style)
        .merge(style! {
            padding: [top, 0.0, 0.0, 0.0],
            text_align: Align::Center, font_size: size, face: Face::Block, color: Color::MUTED,
        });
    label().text("?").style(style).into()
}

/// The middle column sets the height, so the box ends where the board does.
fn team_box(draft: &Draft, team: Team) -> Element {
    let seats = draft
        .seats
        .iter()
        .enumerate()
        .filter(|(_, seat)| seat.team == team);
    let cards = seats.map(|(index, seat)| {
        let ready = draft.phase == Phase::Preview && draft.ready.contains(&index);
        seat_card(seat, draft.current() == Some(index), ready).key(index)
    });
    ui! {
        <panel style={{
            width: TEAM_WIDTH, height: percent(100), flow: Flow::Down, padding: 8, border_radius: 8,
            background: team_tint(team),
        }}>
            <label
                text={team_name(team)}
                style={{
                    font_size: 16, bold: true, uppercase: true, letter_spacing: 1, color: team_color(team),
                    margin: [0, 0, 8, 2], shadow: true,
                }}
            />
            {cards}
        </panel>
    }
}

fn seat_card_style() -> Style {
    style! { width: 46, height: SEAT_CARD_HEIGHT, border_radius: 4 }
}

fn seat_card(seat: &Seat, active: bool, ready: bool) -> Element {
    let mut name = seat.name.clone();
    if seat.away {
        name += &format!(" · {}", Word::AWAY);
    } else if seat.is_bot() {
        name += &format!(" · {}", Word::BOT);
    }
    if ready {
        name += &format!(" · {}", Word::READY);
    }
    let card: Element = match seat.hero {
        Some(hero) => image().src(hero_card(hero)).style(seat_card_style()).into(),
        None => {
            let framed =
                seat_card_style().merge(style! { border_width: 2, border_color: Color::EDGE });
            question_mark(framed, SEAT_CARD_HEIGHT, 30)
        }
    };
    let title = seat.hero.map(|hero| {
        ui! {
            <label
                text={hero.title}
                style={{ font_size: 14, bold: true, uppercase: true, color: team_color(seat.team) }}
            />
        }
    });
    let picks = seat.picks.iter().enumerate();
    ui! {
        <panel style={{
            width: percent(100), flow: Flow::Right, margin: [0, 0, 6, 0], padding: 6, border_radius: 6,
            background: if active { Color::CARD_ON_TURN } else { Color::CARD },
            border_width: 2, border_color: if active { Color::TURN_RED } else { Color::TURN_RED_CLEAR },
        }}>
            {card}
            <panel style={{ width: FILL, flow: Flow::Down, margin: [0, 0, 0, 8] }}>
                {title}
                <label
                    text={name}
                    style={{ font_size: 13, color: if seat.away { Color::MUTED } else { Color::TEXT } }}
                />
                <panel style={{ flow: Flow::Right, margin: [4, 0, 0, 0] }}>
                    {picks.map(|(slot, ability)| pick_slot(*ability, slot == ULTIMATE).key(slot))}
                </panel>
            </panel>
        </panel>
    }
}

/// One key of a seat: its drafted ability, or an empty box.
fn pick_slot(ability: Option<&PoolAbility>, ultimate: bool) -> Element {
    let style = style! {
        width: 32, height: 32, margin: [0, 5, 0, 0], border_radius: 4,
        background: Color::WELL, border_width: 2,
        border_color: if ultimate { Color::ULTIMATE } else { Color::EDGE },
    };
    match ability {
        Some(ability) => image().src(ability.icon).style(style).into(),
        None => panel().style(style).into(),
    }
}

fn status(board: Board) -> Element {
    let Board {
        draft,
        my_seat,
        seconds_left,
        ..
    } = board;
    let current = draft.current();
    let studying = draft.phase == Phase::Preview && my_seat.is_some();
    let timed = draft.phase != Phase::Done;
    let urgent = timed && seconds_left <= COUNTDOWN_SECONDS;
    let mine = current.is_some() && current == my_seat;
    let (text, color) = match draft.current_seat() {
        _ if !timed => (Word::PREPARING.to_owned(), Color::TEXT),
        Some(_) if mine => (Word::YOUR_TURN.to_owned(), Color::TURN_RED),
        Some(seat) => (
            format!("{}: {}", Word::PICKING, seat.name),
            team_color(seat.team),
        ),
        None => (Word::PREVIEW.to_owned(), Color::TEXT),
    };
    let unready = studying && !my_seat.is_some_and(|seat| draft.ready.contains(&seat));
    let ready = unready.then(|| ui! {
        <button
            style={{
                vertical_align: Align::Center, margin: [0, 14, 0, 0], padding: [8, 26], border_radius: 8,
                background: Color::GOLD, border_width: 2, border_color: Color::GOLD,
            }}
            hover={{ background: Color::GOLD_HOVER }}
            on_press={AbilityDraft::ready}
            sound={Sound::READY}
        >
            <label
                text={Word::READY}
                style={{ font_size: 18, face: Face::Block, uppercase: true, color: Color::ON_GOLD }}
            />
        </button>
    });
    let ring = if urgent {
        Color::TIMER_RED
    } else if timed {
        Color::GOLD
    } else {
        Color::EDGE
    };
    ui! {
        <panel style={{
            width: percent(100), height: 64, flow: Flow::Right, background: Color::STATUS_BAR,
            border_radius: 8, padding: [0, 18],
        }}>
            <label
                text={text}
                style={{
                    width: FILL, vertical_align: Align::Center, font_size: 26, bold: true, color: color,
                    shadow: true,
                }}
            />
            {ready}
            <label
                text={if timed { seconds_left.to_string() } else { String::new() }}
                style={{
                    width: 50, height: 50, vertical_align: Align::Center, padding: [8, 0, 0, 0],
                    border_radius: 25, background: Color::WELL, border_width: 3, border_color: ring,
                    text_align: Align::Center, font_size: 24, face: Face::Block,
                    color: if urgent { Color::TIMER_RED } else { Color::TEXT },
                }}
            />
        </panel>
    }
}

/// The board's hero indexes in rows of per_row.
fn board_rows(board: Board, per_row: usize) -> Vec<Vec<usize>> {
    let indexes: Vec<usize> = (0..board.draft.board.len()).collect();
    indexes.chunks(per_row).map(<[usize]>::to_vec).collect()
}

fn ultimates(board: Board) -> Element {
    let rows = board_rows(board, ULTS_PER_ROW).into_iter().enumerate();
    ui! {
        <panel style={{ width: percent(100), flow: Flow::Down, margin: [14, 0, 6, 0] }}>
            {rows.map(|(index, row)| ui! {
                <panel
                    key={index}
                    style={{ flow: Flow::Right, horizontal_align: Align::Center, margin: [0, 0, 6, 0] }}
                >
                    {row.into_iter().filter_map(|hero_index| {
                        let spot = Spot { hero_index, column: ULTIMATE };
                        Some(ability_button(board, spot, ULT_ICON_SIZE)?.key(hero_index))
                    })}
                </panel>
            })}
        </panel>
    }
}

fn heroes(board: Board) -> Element {
    let rows = board_rows(board, HEROES_PER_ROW).into_iter().enumerate();
    ui! {
        <panel style={{ width: percent(100), flow: Flow::Down, margin: [6, 0, 0, 0] }}>
            {rows.map(|(index, row)| ui! {
                <panel key={index} style={{ flow: Flow::Right, margin: [0, 0, 8, 0] }}>
                    {row.into_iter().filter_map(|hero_index| {
                        Some(hero_group(board, hero_index)?.key(hero_index))
                    })}
                </panel>
            })}
        </panel>
    }
}

fn hero_group(board: Board, hero_index: usize) -> Option<Element> {
    let Board { draft, my_seat, .. } = board;
    let hero = *draft.board.get(hero_index)?;
    let owner = draft.hero_taker(hero);
    let spot = Spot {
        hero_index,
        column: HERO_COLUMN,
    };
    let allowed = board.may_take(spot);
    let title = match owner {
        Some(owner) => format!("{} · {}", hero.title, owner.name),
        None => hero.title.to_owned(),
    };
    let lit = match owner {
        Some(_) => Style::default(),
        None => style! { border_width: 3, border_color: Color::LIT },
    };
    let opacity = if owner.is_some() {
        Dim::TAKEN_HERO
    } else if allowed || my_seat.is_none() {
        1.0
    } else {
        Dim::BLOCKED_HERO
    };
    let regular = (0..REGULAR_ABILITIES).filter_map(|column| {
        let spot = Spot { hero_index, column };
        Some(ability_button(board, spot, ICON_SIZE)?.key(column))
    });
    let group = ui! {
        <panel style={{
            width: GROUP_WIDTH, flow: Flow::Down, margin: [0, GROUP_GAP, 0, 0], padding: [4, 6],
            border_radius: 6, background: Color::CARD,
        }}>
            <label
                text={title}
                style={{
                    font_size: 13, bold: true, margin: [0, 0, 3, 0],
                    color: owner.map_or(Color::TEXT, |owner| team_color(owner.team)),
                }}
            />
            <panel style={{ flow: Flow::Right }}>
                <button
                    style={{
                        background: Color::CLEAR_FILL, margin: [0, 2, 0, 0], border_radius: 6, border_width: 3,
                        border_color: owner.map_or(Color::CLEAR_EDGE, |owner| team_color(owner.team)),
                    }}
                    hover={lit}
                    on_press={move |draft: &mut AbilityDraft, player: Player| draft.press(player, spot)}
                >
                    <image
                        src={hero_card(hero)}
                        style={{ width: CARD_WIDTH, height: CARD_HEIGHT, border_radius: 4, opacity: opacity }}
                    />
                    {owner.map(|_| taken_cross(CARD_WIDTH))}
                    {ping_badge(board, spot)}
                </button>
                {regular}
            </panel>
        </panel>
    };
    Some(group)
}

fn ability_button(board: Board, spot: Spot, size: i32) -> Option<Element> {
    let Board {
        draft,
        my_seat,
        tips,
        ..
    } = board;
    let ability = draft
        .board
        .get(spot.hero_index)?
        .abilities
        .get(spot.column)?;
    let taker = draft.ability_taker(ability);
    let allowed = board.may_take(spot);
    let crossed = taker.is_some() || !drafted(ability);
    let edge = match taker {
        Some(taker) => team_color(taker.team),
        None if spot.column == ULTIMATE => Color::ULTIMATE,
        None => Color::EDGE,
    };
    let lit = if crossed {
        Style::default()
    } else {
        style! { border_width: 2, border_color: Color::LIT }
    };
    let opacity = if crossed {
        Dim::TAKEN_ABILITY
    } else if allowed || my_seat.is_none() {
        1.0
    } else {
        Dim::BLOCKED_ABILITY
    };
    let cell = button()
        .style(style! {
            margin: [0, 4, 0, 0], border_radius: 6, background: Color::WELL, border_width: 2,
            border_color: edge,
        })
        .hover(lit)
        .on_press(move |draft: &mut AbilityDraft, player: Player| draft.press(player, spot));
    // The game's ability window reads its numbers off the hero of the ability's helper.
    let cell = match tips.get(ability.name) {
        Some(tip) => cell.ability(ability.name, *tip),
        None => cell,
    };
    let icon = ui! {
        <image src={ability.icon} style={{ width: size, height: size, border_radius: 4, opacity: opacity }} />
    };
    let cell = cell
        .child(icon)
        .child(crossed.then(|| taken_cross(size)))
        .child(ping_badge(board, spot));
    Some(cell.into())
}

/// The avatars of those on the viewer's team pinging spot, at its top right, as
/// Hearthstone shows a teammate's ping, in at most PING_CIRCLES circles: past
/// that, the first one's avatar and a count of the rest; nothing when none is.
fn ping_badge(board: Board, spot: Spot) -> Option<Element> {
    let draft = board.draft;
    let team = draft.seats.get(board.my_seat?)?.team;
    let pingers = draft.pingers_of(spot, team);
    if pingers.is_empty() {
        return None;
    }
    let avatars = if pingers.len() <= PING_CIRCLES {
        pingers.len()
    } else {
        PING_CIRCLES - 1
    };
    let more = pingers.len() - avatars;
    let circles = pingers.iter().take(avatars).filter_map(|seat| {
        let circle = ui! {
            <avatar
                key={seat.name.as_str()}
                steam_id={seat.steam_id()?}
                style={{
                    width: PING_SIZE, height: PING_SIZE, margin: [0, 0, 0, 2], border_radius: PING_SIZE / 2,
                    border_width: 2, border_color: team_color(seat.team),
                }}
            />
        };
        Some(circle)
    });
    let count = (more > 0).then(|| ui! {
        <label
            text={format!("+{more}")}
            style={{
                height: PING_SIZE, min_width: PING_SIZE, margin: [0, 0, 0, 2], padding: [3, 5, 0, 5],
                border_radius: PING_SIZE / 2, border_width: 2, border_color: team_color(team),
                background: Color::WELL, font_size: 12, bold: true, text_align: Align::Center,
                color: team_color(team),
            }}
        />
    });
    let badge = ui! {
        <panel style={{
            flow: Flow::Right, horizontal_align: Align::End, vertical_align: Align::Start, margin: [2, 2, 0, 0],
        }}>
            {circles}
            {count}
        </panel>
    };
    Some(badge)
}

fn taken_cross(size: i32) -> Element {
    ui! {
        <image
            src={TAKEN_CROSS}
            style={{
                width: size, height: size, horizontal_align: Align::Center, vertical_align: Align::Center,
                tint: Color::TAKEN_CROSS,
            }}
        />
    }
}
