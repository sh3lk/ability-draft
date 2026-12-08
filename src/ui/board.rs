use modlock::prelude::*;
use modlock::ui::*;

use super::avatar::square_avatar;
use super::helper::Tips;
use super::sounds::Sound;
use super::text::{team_name, Word};
use super::theme::{team_color, team_solid, team_tint, Color, Dim};
use crate::draft::{
    drafted, hero_card, Draft, Phase, PoolAbility, Seat, Spot, Team, HERO_COLUMN,
    REGULAR_ABILITIES, ULTIMATE,
};
use crate::flow::AbilityDraft;

/// The gap between the screen's columns, and around them.
const COLUMN_GAP: i32 = 12;
const HEROES_PER_ROW: usize = 3;
const GROUP_GAP: i32 = 8;
/// A board ability's picture; its cell adds a 2 pixel frame.
const ICON_SIZE: i32 = 88;
/// A board hero's card; its cell adds a 2 pixel frame.
const CARD_WIDTH: i32 = 65;
const CARD_HEIGHT: i32 = 88;
const CELL_GAP: i32 = 6;
// 16 is the padding, 4 each cell's frame.
const GROUP_WIDTH: i32 =
    16 + CARD_WIDTH + 4 + REGULAR_ABILITIES as i32 * (CELL_GAP + ICON_SIZE + 4);
const CENTER_WIDTH: i32 =
    HEROES_PER_ROW as i32 * GROUP_WIDTH + (HEROES_PER_ROW as i32 - 1) * GROUP_GAP;
/// An ultimate's picture; the eighteen stand in one row.
const ULT_ICON_SIZE: i32 = 56;
const ULT_GAP: i32 = 4;
/// A seat's card in its team's column: as many stand in a row as the column,
/// which takes the width the screen has left, holds.
const SEAT_WIDTH: i32 = 318;
const SEAT_GAP: i32 = 6;
const SEAT_CARD_WIDTH: i32 = 90;
const SEAT_CARD_HEIGHT: i32 = 120;
const PICK_SIZE: i32 = 46;
const QUEUE_HEIGHT: i32 = 96;
const TURN_WIDTH: i32 = 80;
const FACE_SIZE: i32 = 70;
/// As many turns on each side of the current one as reach past the edges of
/// the widest screen, 32:9, which is 3840 wide at this height.
const QUEUE_SIDE: usize = (3840 / 2_usize).div_ceil(TURN_WIDTH as usize) + 1;
const SLIDE_SECONDS: f32 = 0.35;
const HOVER_SECONDS: f32 = 0.1;
/// The plate of a key's number, at the top left of one's own key.
const KEY_PLATE: i32 = 14;
/// The game refuses a bigger screen whole.
const PANEL_LIMIT: usize = 500;
const PING_SIZE: i32 = 24;
/// Two pictures fit across an ability's icon.
const PING_FACES: usize = 2;
/// The game's own close cross, white, tinted and centered over each drafted hero and ability.
const TAKEN_CROSS: &str = "s2r://panorama/images/control_icons/24px/x_close.vsvg";
const LINE_HEIGHT: f32 = 1.3;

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

/// The order runs along the top; under it the pool stands in the middle at its
/// own width, and each team's column takes half of what the screen has left,
/// so the screen is filled at any width without the mod knowing it.
fn draft_screen(board: Board, side: usize) -> Element {
    let draft = board.draft;
    ui! {
        <panel style={{
            width: percent(100), height: percent(100), flow: Flow::Down, background: Color::DRAFT_SHADE,
        }}>
            {queue(draft, side)}
            <panel style={{ width: percent(100), height: FILL, flow: Flow::Right, padding: COLUMN_GAP }}>
                {team_box(board, Team::HiddenKing)}
                <panel style={{ width: CENTER_WIDTH, flow: Flow::Down, margin: [0, COLUMN_GAP] }}>
                    {status(board)}
                    {ultimates(board)}
                    {heroes(board)}
                </panel>
                {team_box(board, Team::Archmother)}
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

/// What a board hero or ability, or a key of one's own, takes under the
/// pointer: the mod's green frame over a dark green.
pub(super) fn lit() -> Style {
    // The frame is drawn from its width and its color together.
    style! { border_width: 2, border_color: Color::ACCENT, background: Color::CARD_ON_TURN }
}

pub(super) fn ease() -> Transition {
    Transition {
        seconds: HOVER_SECONDS,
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
            margin: [0, (TURN_WIDTH - FACE_SIZE) / 2], border_width: 2, border_color: team_color(drafter.team),
            opacity: if at < turn { Dim::TAKEN_TURN } else { 1.0 },
        };
        Some(face(drafter, style, FACE_SIZE).key(at))
    };
    ui! {
        <panel style={{
            width: percent(100), height: QUEUE_HEIGHT, flow: Flow::Right, background: Color::QUEUE_BAR,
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
                width: TURN_WIDTH, height: TURN_WIDTH, vertical_align: Align::Center, border_width: 2, border_color: Color::TURN, background: Color::TURN_FILL,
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
                            width: TURN_WIDTH - 4, height: TURN_WIDTH - 4,
                            horizontal_align: Align::Center, vertical_align: Align::Center, }, TURN_WIDTH - 4)}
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
        return square_avatar(steam_id, height, style);
    }
    question_mark(style, height, 20)
}

/// A question mark of size pixels, centered in a box height pixels tall.
pub(super) fn question_mark(style: Style, height: i32, size: i32) -> Element {
    let top = ((height as f32 - size as f32 * LINE_HEIGHT) / 2.0).max(0.0);
    let style = style! { background: Color::WELL }
        .merge(style)
        .merge(style! {
            padding: [top, 0.0, 0.0, 0.0],
            text_align: Align::Center, font_size: size, face: Face::Block, color: Color::MUTED,
        });
    label().text("?").style(style).into()
}

/// A team's column: its line and name, then its seats' cards, as many in a row as fit.
fn team_box(board: Board, team: Team) -> Element {
    let Board { draft, my_seat, .. } = board;
    let seats = draft
        .seats
        .iter()
        .enumerate()
        .filter(|(_, seat)| seat.team == team);
    let cards = seats.map(|(index, seat)| {
        let ready = draft.phase == Phase::Preview && draft.ready.contains(&index);
        let mine = my_seat == Some(index);
        let chosen = mine.then(|| draft.swapping(index));
        seat_card(seat, chosen, draft.current() == Some(index), ready).key(index)
    });
    ui! {
        <panel style={{ width: FILL, height: percent(100), flow: Flow::Down, background: team_tint(team) }}>
            <panel style={{ width: percent(100), height: 3, background: team_color(team) }} />
            <panel style={{ width: percent(100), flow: Flow::Down, padding: 8 }}>
                <label
                    text={team_name(team)}
                    style={{
                        font_size: 20, face: Face::Block, uppercase: true, letter_spacing: 1,
                        color: team_color(team), margin: [0, 0, 8, 2], shadow: true,
                    }}
                />
                <panel style={{ width: percent(100), flow: Flow::RightWrap }}>
                    {cards}
                </panel>
            </panel>
        </panel>
    }
}

fn seat_card_style() -> Style {
    style! { width: SEAT_CARD_WIDTH, height: SEAT_CARD_HEIGHT }
}

/// The viewer's own seat is marked after its name, as a bot's and a leaver's
/// are, and its regular keys are buttons that swap: chosen is Some for it, and
/// holds the key the viewer chose.
fn seat_card(seat: &Seat, chosen: Option<Option<usize>>, active: bool, ready: bool) -> Element {
    let mine = chosen.is_some();
    let mut name = seat.name.clone();
    if mine {
        name += &format!(" ({})", Word::YOU);
    } else if seat.away {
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
            question_mark(framed, SEAT_CARD_HEIGHT, 40)
        }
    };
    let title = seat.hero.map(|hero| {
        ui! {
            <label
                text={hero.title}
                style={{
                    height: 24, font_size: 18, face: Face::Block, uppercase: true,
                    color: team_color(seat.team),
                }}
            />
        }
    });
    // The hero's line keeps its height while the seat has no hero.
    let above_name = if seat.hero.is_some() { 0 } else { 24 };
    let hint = chosen.map(|chosen| {
        let (text, color) = match chosen {
            Some(_) => (Word::SWAP_WITH, Color::ACCENT),
            None => (Word::SWAP_KEYS, Color::MUTED),
        };
        ui! {
            <label text={text} style={{ height: 16, margin: [0, 0, 4, 0], font_size: 12, color: color }} />
        }
    });
    let picks = seat.picks.iter().enumerate().map(|(slot, ability)| {
        let key = match chosen {
            Some(chosen) if slot != ULTIMATE => own_key(*ability, slot, chosen),
            _ => pick_slot(*ability, slot == ULTIMATE),
        };
        key.key(slot)
    });
    ui! {
        <panel style={{
            width: SEAT_WIDTH, flow: Flow::Right, margin: [0, SEAT_GAP, SEAT_GAP, 0], padding: 6,
            background: if active { Color::CARD_ON_TURN } else { Color::CARD },
            border_width: 2, border_color: if active { Color::TURN } else { Color::TURN_CLEAR },
        }}>
            {card}
            <panel style={{ width: FILL, height: SEAT_CARD_HEIGHT, flow: Flow::Down, margin: [0, 0, 0, 10] }}>
                {title}
                <label
                    text={name}
                    style={{
                        width: percent(100), height: FILL, margin: [above_name, 0, 0, 0], font_size: 14,
                        color: if seat.away { Color::MUTED } else { Color::TEXT },
                    }}
                />
                {hint}
                <panel style={{ flow: Flow::Right }}>
                    {picks}
                </panel>
            </panel>
        </panel>
    }
}

/// One key of a seat: its drafted ability, or an empty box.
fn pick_slot(ability: Option<&PoolAbility>, ultimate: bool) -> Element {
    let edge = match (ultimate, ability) {
        (true, Some(_)) => Color::ULTIMATE,
        (true, None) => Color::ULTIMATE_FAINT,
        (false, _) => Color::EDGE,
    };
    let style = style! {
        width: PICK_SIZE, height: PICK_SIZE, margin: [0, 6, 0, 0], background: Color::WELL,
        border_width: 2, border_color: edge,
    };
    match ability {
        Some(ability) => image().src(ability.icon).style(style).into(),
        None => panel().style(style).into(),
    }
}

/// A regular key of the viewer's own seat, numbered as the game's key is: a
/// button that swaps. The chosen key stands in the mod's green, and takes no
/// look under the pointer, which would cover it; an empty key takes a press
/// only once another is chosen.
fn own_key(ability: Option<&PoolAbility>, slot: usize, chosen: Option<usize>) -> Element {
    let held = chosen == Some(slot);
    let (edge, fill, plate, digit) = match held {
        true => (Color::ACCENT_HOVER, Color::ACCENT, Color::ON_ACCENT, Color::ACCENT_HOVER),
        false => (Color::EDGE, Color::WELL, Color::WELL, Color::MUTED),
    };
    let idle = ability.is_none() && chosen.is_none();
    let key = button()
        .style(style! {
            width: PICK_SIZE, height: PICK_SIZE, margin: [0, 6, 0, 0], background: fill,
            border_width: 2, border_color: edge, transition: ease(),
        })
        .disabled(idle)
        .sound(Sound::PRESS)
        .on_press(move |draft: &mut AbilityDraft, player: Player| draft.swap(player, slot));
    let key = if held || idle { key } else { key.hover(lit()) };
    let icon = ability.map(|ability| ui! {
        <image src={ability.icon} style={{ width: PICK_SIZE - 4, height: PICK_SIZE - 4 }} />
    });
    let number = ui! {
        <label
            text={(slot + 1).to_string()}
            style={{
                width: KEY_PLATE, height: KEY_PLATE, background: plate, font_size: 10, bold: true,
                text_align: Align::Center, color: digit,
            }}
        />
    };
    key.child(icon).child(number).into()
}

/// Whose turn it is, in the color of who picks: the viewer's own turn in the
/// mod's green, another's in their team's color.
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
    let mine = current.is_some() && current == my_seat;
    let (tag, text, color) = match draft.current_seat() {
        _ if !timed => (None, Word::PREPARING.to_owned(), Color::TEXT),
        Some(_) if mine => (None, Word::YOUR_TURN.to_owned(), Color::TURN),
        Some(seat) => (
            Some(Word::PICKING),
            seat.name.clone(),
            team_color(seat.team),
        ),
        None => (None, Word::PREVIEW.to_owned(), Color::TEXT),
    };
    let ring = match draft.current_seat() {
        Some(_) if timed => color,
        _ => Color::TEXT,
    };
    let tag = tag.map(|tag| ui! {
        <label
            text={tag}
            style={{
                vertical_align: Align::Center, margin: [0, 14, 0, 0], font_size: 16, face: Face::Block,
                uppercase: true, letter_spacing: 1.5, color: Color::MUTED,
            }}
        />
    });
    let unready = studying && !my_seat.is_some_and(|seat| draft.ready.contains(&seat));
    let ready = unready.then(|| ui! {
        <button
            style={{
                vertical_align: Align::Center, margin: [0, 14, 0, 0], padding: [8, 26],
                background: Color::ACCENT, border_width: 2, border_color: Color::ACCENT,
            }}
            hover={{ background: Color::ACCENT_HOVER }}
            on_press={AbilityDraft::ready}
            sound={Sound::READY}
        >
            <label
                text={Word::READY}
                style={{ font_size: 18, face: Face::Block, uppercase: true, color: Color::ON_ACCENT }}
            />
        </button>
    });
    ui! {
        <panel style={{ width: percent(100), flow: Flow::Down, background: Color::STATUS_BAR }}>
            <panel style={{ width: percent(100), height: 62, flow: Flow::Right, padding: [0, 18] }}>
                {tag}
                <label
                    text={text}
                    style={{
                        width: FILL, vertical_align: Align::Center, font_size: 30, face: Face::Block,
                        bold: true, uppercase: true, letter_spacing: 0.5, color: color,
                    }}
                />
                {ready}
                <label
                    text={if timed { seconds_left.to_string() } else { String::new() }}
                    style={{
                        width: 50, height: 50, vertical_align: Align::Center, padding: [8, 0, 0, 0],
                        background: Color::WELL, border_width: 3, border_color: ring,
                        text_align: Align::Center, font_size: 24, face: Face::Block,
                        color: if timed { ring } else { Color::TEXT },
                    }}
                />
            </panel>
            <panel style={{ width: percent(100), height: 2, background: ring }} />
        </panel>
    }
}

/// The margin that parts a cell from the one before it in its row.
fn after(index: usize, gap: i32) -> [i32; 4] {
    [0, 0, 0, if index == 0 { 0 } else { gap }]
}

/// The eighteen ultimates in one row.
fn ultimates(board: Board) -> Element {
    let cells = (0..board.draft.board.len()).filter_map(|hero_index| {
        let spot = Spot {
            hero_index,
            column: ULTIMATE,
        };
        let cell = ability_button(board, spot, ULT_ICON_SIZE, after(hero_index, ULT_GAP))?;
        Some(cell.key(hero_index))
    });
    ui! {
        <panel style={{ width: percent(100), margin: [12, 0] }}>
            <panel style={{ flow: Flow::Right, horizontal_align: Align::Center }}>
                {cells}
            </panel>
        </panel>
    }
}

fn heroes(board: Board) -> Element {
    let indexes: Vec<usize> = (0..board.draft.board.len()).collect();
    let rows = indexes.chunks(HEROES_PER_ROW).enumerate();
    ui! {
        <panel style={{ width: percent(100), flow: Flow::Down }}>
            {rows.map(|(row, heroes)| ui! {
                <panel key={row} style={{ flow: Flow::Right, margin: [0, 0, GROUP_GAP, 0] }}>
                    {heroes.iter().enumerate().filter_map(|(at, hero_index)| {
                        Some(hero_group(board, *hero_index, after(at, GROUP_GAP))?.key(*hero_index))
                    })}
                </panel>
            })}
        </panel>
    }
}

/// A hero of the pool with its three regular abilities. A taken hero's group
/// takes the tint of the team that took it, and names who did.
fn hero_group(board: Board, hero_index: usize, margin: [i32; 4]) -> Option<Element> {
    let Board { draft, my_seat, .. } = board;
    let hero = *draft.board.get(hero_index)?;
    let owner = draft.hero_taker(hero);
    let spot = Spot {
        hero_index,
        column: HERO_COLUMN,
    };
    let allowed = board.may_take(spot);
    let lit = match owner {
        Some(_) => Style::default(),
        None => lit(),
    };
    let opacity = if owner.is_some() {
        Dim::TAKEN_HERO
    } else if allowed || my_seat.is_none() {
        1.0
    } else {
        Dim::BLOCKED_HERO
    };
    let color = owner.map_or(Color::TEXT, |owner| team_color(owner.team));
    let taker = owner.map(|owner| {
        ui! {
            <label text={owner.name.clone()} style={{ font_size: 13, color: color }} />
        }
    });
    let regular = (0..REGULAR_ABILITIES).filter_map(|column| {
        let spot = Spot { hero_index, column };
        let cell = ability_button(board, spot, ICON_SIZE, [0, 0, 0, CELL_GAP])?;
        Some(cell.key(column))
    });
    let group = ui! {
        <panel style={{
            width: GROUP_WIDTH, flow: Flow::Down, margin: margin, padding: [6, 8],
            background: owner.map_or(Color::CARD, |owner| team_solid(owner.team)),
        }}>
            <panel style={{ width: percent(100), height: 18, flow: Flow::Right, margin: [0, 0, 4, 0] }}>
                <label
                    text={hero.title}
                    style={{
                        width: FILL, font_size: 15, face: Face::Block, uppercase: true, letter_spacing: 0.5,
                        color: color,
                    }}
                />
                {taker}
            </panel>
            <panel style={{ flow: Flow::Right }}>
                <button
                    style={{
                        background: Color::STATUS_BAR, border_width: 2,
                        border_color: owner.map_or(Color::EDGE, |owner| team_color(owner.team)),
                        transition: ease(),
                    }}
                    hover={lit}
                    on_press={move |draft: &mut AbilityDraft, player: Player| draft.press(player, spot)}
                >
                    <image
                        src={hero_card(hero)}
                        style={{ width: CARD_WIDTH, height: CARD_HEIGHT, opacity: opacity }}
                    />
                    {owner.map(|owner| taken_cross(CARD_WIDTH / 2, team_color(owner.team)))}
                    {ping_badge(board, spot)}
                </button>
                {regular}
            </panel>
        </panel>
    };
    Some(group)
}

/// A board ability of size pixels, in a 2 pixel frame. A taken one dims,
/// takes the frame of the team that took it and a cross in that team's color.
fn ability_button(board: Board, spot: Spot, size: i32, margin: [i32; 4]) -> Option<Element> {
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
    let lit = if crossed { Style::default() } else { lit() };
    let opacity = if crossed {
        Dim::TAKEN_ABILITY
    } else if allowed || my_seat.is_none() {
        1.0
    } else {
        Dim::BLOCKED_ABILITY
    };
    let cell = button()
        .style(style! {
            margin: margin, background: Color::WELL, border_width: 2, border_color: edge,
            transition: ease(),
        })
        .hover(lit)
        .on_press(move |draft: &mut AbilityDraft, player: Player| draft.press(player, spot));
    // The game's ability window reads its numbers off the hero of the ability's helper.
    let cell = match tips.get(ability.name) {
        Some(tip) => cell.ability(ability.name, *tip),
        None => cell,
    };
    let icon = ui! {
        <image src={ability.icon} style={{ width: size, height: size, opacity: opacity }} />
    };
    let cross_color = taker.map_or(Color::MUTED, |taker| team_color(taker.team));
    let cell = cell
        .child(icon)
        .child(crossed.then(|| taken_cross(size * 46 / 100, cross_color)))
        .child(ping_badge(board, spot));
    Some(cell.into())
}

/// The pictures of those on the viewer's team pinging spot, at its top right, as
/// Hearthstone shows a teammate's ping, in at most PING_FACES squares: past
/// that, the first one's picture and a count of the rest; nothing when none is.
fn ping_badge(board: Board, spot: Spot) -> Option<Element> {
    let draft = board.draft;
    let team = draft.seats.get(board.my_seat?)?.team;
    let pingers = draft.pingers_of(spot, team);
    if pingers.is_empty() {
        return None;
    }
    let faces = if pingers.len() <= PING_FACES {
        pingers.len()
    } else {
        PING_FACES - 1
    };
    let more = pingers.len() - faces;
    let me = draft.seats.get(board.my_seat?)?;
    let squares = pingers.iter().take(faces).filter_map(|seat| {
        // The viewer's own ping stands in the mod's green, a teammate's in the team's color.
        let edge = if std::ptr::eq(*seat, me) {
            Color::ACCENT
        } else {
            team_color(seat.team)
        };
        let framed = style! { margin: [0, 0, 0, 2], border_width: 2, border_color: edge };
        let square = square_avatar(seat.steam_id()?, PING_SIZE, framed).key(seat.name.as_str());
        Some(square)
    });
    let count = (more > 0).then(|| ui! {
        <label
            text={format!("+{more}")}
            style={{
                height: PING_SIZE, min_width: PING_SIZE, margin: [0, 0, 0, 2], padding: [3, 4, 0, 4],
                background: team_color(team), font_size: 11, bold: true, text_align: Align::Center,
                color: Color::ON_ACCENT,
            }}
        />
    });
    let badge = ui! {
        <panel style={{
            flow: Flow::Right, horizontal_align: Align::End, vertical_align: Align::Start, margin: [3, 3, 0, 0],
        }}>
            {squares}
            {count}
        </panel>
    };
    Some(badge)
}

/// The cross over what is taken, size pixels across, in color.
fn taken_cross(size: i32, color: u32) -> Element {
    ui! {
        <image
            src={TAKEN_CROSS}
            style={{
                width: size, height: size, horizontal_align: Align::Center, vertical_align: Align::Center,
                tint: color,
            }}
        />
    }
}
