use modlock::prelude::*;
use modlock::ui::*;

use super::sounds::Sound;
use super::text::{team_name, Word};
use super::theme::{team_color, team_tint, Color};
use crate::broker::{BrokerOpening, BROKER_OPENINGS};
use crate::draft::{Team, TEAM_SEATS};
use crate::flow::AbilityDraft;
use crate::lobby::{LobbyBot, LobbyPerson, LobbyState};

const TEAM_WIDTH: i32 = 430;
const GUTTER: i32 = 18;

fn seat_row() -> Style {
    style! { width: percent(100), height: 44, margin: [0, 0, 6, 0], border_radius: 6 }
}

pub fn draw_lobby(player: Player, view: &LobbyState) {
    let me = view
        .people
        .iter()
        .find(|person| person.slot == player.slot());
    let ready_count = view.people.iter().filter(|person| person.ready).count();
    let status = match view.starts_in {
        None => format!("{}: {ready_count} / {}", Word::READY, view.people.len()),
        Some(starts_in) => format!("{} {starts_in}", Word::ALL_READY),
    };
    let counting = view.starts_in.is_some();
    let foot: Element = match me {
        Some(me) => ready_button(me.ready),
        None => ui! {
            <label
                text={Word::NO_SEAT}
                style={{ horizontal_align: Align::Center, font_size: 16, color: Color::MUTED }}
            />
        },
    };
    show(
        player,
        ui! {
            <panel style={{ width: percent(100), height: percent(100), background: Color::LOBBY_SHADE }}>
                <panel style={{ horizontal_align: Align::Center, vertical_align: Align::Center, flow: Flow::Down }}>
                    {broker_button(view.broker)}
                    <panel style={{
                        width: 2 * TEAM_WIDTH + 3 * GUTTER, flow: Flow::Down, padding: [22, GUTTER],
                        background: Color::LOBBY_WINDOW, border_radius: 10,
                    }}>
                        <label
                            text={Word::TITLE}
                            style={{
                                horizontal_align: Align::Center, font_size: 30, face: Face::Block, uppercase: true,
                                color: Color::GOLD, shadow: true,
                            }}
                        />
                        <label
                            text={Word::CHOOSE_TEAM}
                            style={{
                                horizontal_align: Align::Center, font_size: 16, color: Color::MUTED,
                                margin: [2, 0, 14, 0],
                            }}
                        />
                        <panel style={{ flow: Flow::Right, horizontal_align: Align::Center }}>
                            {team_column(Team::HiddenKing, me, view)}
                            {team_column(Team::Archmother, me, view)}
                        </panel>
                        <label
                            text={status}
                            style={{
                                horizontal_align: Align::Center, font_size: 16, bold: counting,
                                color: if counting { Color::GOLD } else { Color::MUTED }, margin: [16, 0, 8, 0],
                            }}
                        />
                        {foot}
                    </panel>
                </panel>
            </panel>
        },
    );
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
                horizontal_align: Align::Center, padding: [6, 16], margin: [0, 0, 12, 0], border_radius: 6,
                background: Color::CARD, border_width: 2, border_color: Color::EDGE,
            }}
            hover={{ background: Color::CARD_HOVER }}
            on_press={move |draft: &mut AbilityDraft, _: Player| draft.choose_broker(next)}
        >
            <label
                text={format!("{}: {shown}", Word::BROKER)}
                style={{ horizontal_align: Align::Center, font_size: 15, uppercase: true, color: Color::TEXT }}
            />
        </button>
    }
}

fn ready_button(ready: bool) -> Element {
    ui! {
        <button
            style={{
                horizontal_align: Align::Center, width: 320, padding: [12, 0], border_radius: 8,
                background: if ready { Color::CARD } else { Color::GOLD }, border_width: 2,
                border_color: if ready { Color::EDGE } else { Color::GOLD },
            }}
            hover={{ background: if ready { Color::CARD_HOVER } else { Color::GOLD_HOVER } }}
            on_press={AbilityDraft::toggle_ready}
            sound={Sound::READY}
        >
            <label
                text={if ready { Word::UNREADY_BUTTON } else { Word::READY }}
                style={{
                    horizontal_align: Align::Center, font_size: 20, face: Face::Block, uppercase: true,
                    color: if ready { Color::TEXT } else { Color::ON_GOLD },
                }}
            />
        </button>
    }
}

fn team_column(team: Team, me: Option<&LobbyPerson>, view: &LobbyState) -> Element {
    let people: Vec<&LobbyPerson> = view
        .people
        .iter()
        .filter(|person| person.team == team)
        .collect();
    let bots: Vec<&LobbyBot> = view.bots.iter().filter(|bot| bot.team == team).collect();
    let taken = people.len() + bots.len();
    let empty = TEAM_SEATS.saturating_sub(taken);
    let has_room = empty > 0;
    let color = team_color(team);
    let mine = |person: &LobbyPerson| me.is_some_and(|me| me.slot == person.slot);
    let open_seats = (0..empty).map(|i| {
        let style = seat_row().merge(style! {
            padding: [12, 12, 0, 12], background: Color::OPEN_SEAT,
            border_width: 1, border_color: Color::OPEN_SEAT_EDGE, font_size: 14, color: Color::OPEN_SEAT_TEXT,
        });
        label().key(format!("e{i}")).text(Word::OPEN_SEAT).style(style)
    });
    let join = me.filter(|me| me.team != team && has_room).map(|_| {
        let join = move |draft: &mut AbilityDraft, player: Player| draft.join_team(player, team);
        small_button(Word::JOIN_TEAM, color, join)
    });
    let add_bot = has_room.then(|| {
        let add = move |draft: &mut AbilityDraft, _: Player| draft.seat_bot(team);
        small_button(Word::ADD_BOT, Color::TEXT, add)
    });
    ui! {
        <panel style={{
            width: TEAM_WIDTH, flow: Flow::Down, margin: [0, GUTTER / 2], padding: 10, border_radius: 8,
            background: team_tint(team),
        }}>
            <panel style={{ width: percent(100), flow: Flow::Right, margin: [0, 0, 8, 0] }}>
                <label
                    text={team_name(team)}
                    style={{
                        width: FILL, font_size: 18, bold: true, uppercase: true, letter_spacing: 1, color: color,
                        shadow: true,
                    }}
                />
                <label text={format!("{taken} / {TEAM_SEATS}")} style={{ font_size: 16, color: Color::MUTED }} />
            </panel>
            {people.iter().map(|person| person_row(person, mine(person)).key(format!("p{}", person.slot)))}
            {bots.iter().map(|bot| bot_row(bot).key(format!("b{}", bot.index)))}
            {open_seats}
            <panel style={{ flow: Flow::Right, horizontal_align: Align::Center, margin: [4, 0, 0, 0] }}>
                {join}
                {add_bot}
            </panel>
        </panel>
    }
}

fn person_row(person: &LobbyPerson, mine: bool) -> Element {
    let name = match mine {
        true => format!("{} ({})", person.name, Word::YOU),
        false => person.name.clone(),
    };
    let style = seat_row().merge(style! {
        flow: Flow::Right, padding: [4, 10, 4, 4], background: Color::CARD,
        border_width: 2, border_color: if mine { Color::GOLD } else { Color::GOLD_CLEAR },
    });
    ui! {
        <panel style={style}>
            <avatar
                steam_id={person.steam_id}
                style={{ width: 32, height: 32, vertical_align: Align::Center, border_radius: 4 }}
            />
            <label
                text={name}
                style={{
                    width: FILL, vertical_align: Align::Center, margin: [0, 0, 0, 10], font_size: 16, bold: mine,
                    color: Color::TEXT,
                }}
            />
            <label
                text={if person.ready { Word::READY } else { Word::WAITING }}
                style={{
                    vertical_align: Align::Center, font_size: 14, bold: true,
                    color: if person.ready { Color::GREEN } else { Color::MUTED },
                }}
            />
        </panel>
    }
}

fn bot_row(bot: &LobbyBot) -> Element {
    let index = bot.index;
    let style = seat_row().merge(style! {
        flow: Flow::Right, padding: [4, 6, 4, 4], background: Color::CARD,
    });
    ui! {
        <panel style={style}>
            <label
                text={Word::BOT_TAG}
                style={{
                    width: 32, height: 32, vertical_align: Align::Center, padding: [8, 0, 0, 0], border_radius: 4,
                    background: Color::WELL, text_align: Align::Center, font_size: 11, bold: true,
                    color: Color::MUTED,
                }}
            />
            <label
                text={bot.name.clone()}
                style={{
                    width: FILL, vertical_align: Align::Center, margin: [0, 0, 0, 10], font_size: 16,
                    color: Color::TEXT,
                }}
            />
            <button
                style={{
                    width: 30, height: 30, vertical_align: Align::Center, border_radius: 4,
                    background: Color::WELL, border_width: 1, border_color: Color::EDGE,
                }}
                hover={{ background: Color::REMOVE_BOT_HOVER }}
                on_press={move |draft: &mut AbilityDraft, _: Player| draft.unseat_bot(index)}
            >
                <label
                    text="×"
                    style={{
                        horizontal_align: Align::Center, vertical_align: Align::Center, font_size: 16, bold: true,
                        color: Color::MUTED,
                    }}
                />
            </button>
        </panel>
    }
}

fn small_button<M>(text: &str, color: u32, on_press: impl Pressed<M>) -> Element {
    ui! {
        <button
            style={{
                margin: [0, 5], padding: [6, 14], border_radius: 6, background: Color::CARD,
                border_width: 2, border_color: color,
            }}
            hover={{ background: Color::CARD_HOVER }}
            on_press={on_press}
            sound={Sound::PRESS}
        >
            <label text={text} style={{ font_size: 15, bold: true, color: color }} />
        </button>
    }
}
