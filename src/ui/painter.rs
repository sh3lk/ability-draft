use modlock::ui::{free_cursor, panel, show};

use super::board::draw_draft;
use super::helper::Tips;
use super::lobby::draw_lobby;
use super::seats::draw_seats;
use crate::draft::{Draft, Phase};
use crate::lobby::LobbyState;
use crate::person::{People, Person};

/// What a person's screen was last drawn from.
#[derive(Clone, PartialEq)]
enum Drawn {
    Draft {
        revision: u64,
        /// None once the picks end.
        seconds_left: Option<u64>,
        /// How many of the board's abilities have a tooltip.
        helped: usize,
    },
    Lobby(LobbyState),
    /// The seats to take, of one with none.
    Seats {
        revision: u64,
        playing: bool,
    },
    NoBoard,
    Over,
}

/// One person's screen of the mod, redrawn only when what it shows changed.
#[derive(Default)]
pub struct Screen {
    drawn: Option<Drawn>,
}

impl Screen {
    /// Whether the screen was last drawn from something else; it then counts as drawn from key.
    fn changed(&mut self, key: &Drawn) -> bool {
        if self.drawn.as_ref() == Some(key) {
            return false;
        }
        self.drawn = Some(key.clone());
        true
    }
}

/// The timer stops counting once the picks end. tips names, by ability, the
/// player whose hero the game's ability window reads for the board's
/// tooltips; it grows as the helpers come, one a frame. One with no seat sees
/// the seats to take in place of the board.
pub fn paint_draft(people: &mut People, draft: &Draft, now: f64, tips: &Tips) {
    let seconds_left = draft.seconds_left(now);
    let key = Drawn::Draft {
        revision: draft.revision(),
        seconds_left: (draft.phase != Phase::Done).then_some(seconds_left),
        helped: tips.len(),
    };
    for person in people.iter_mut() {
        let Some(my_seat) = draft.seat_index_of(&person.connection) else {
            paint_seats(person, draft, false);
            continue;
        };
        if person.screen.changed(&key) {
            // The board frees the mouse to click its abilities; a hidden screen,
            // as after a reconnect, forgets it, so every draw asks again.
            free_cursor(person.player(), true);
            draw_draft(person.player(), Some(my_seat), draft, seconds_left, tips);
        }
    }
}

/// The seats to take, pressed with the mouse; the game's team picker stays hidden under them.
fn paint_seats(person: &mut Person, draft: &Draft, playing: bool) {
    let key = Drawn::Seats {
        revision: draft.revision(),
        playing,
    };
    if person.screen.changed(&key) {
        let player = person.player();
        free_cursor(player, true);
        person.hud.hide_picker(player);
        draw_seats(player, draft, playing);
    }
}

/// Pressed with the mouse, since the chat of a person without a team may not
/// reach the mod; a freed cursor also stops the mouse turning the camera.
/// Those with no seat see the lobby too, to wait for one.
pub fn paint_lobby(people: &mut People, lobby: &LobbyState) {
    let key = Drawn::Lobby(lobby.clone());
    for person in people.iter_mut() {
        if person.screen.changed(&key) {
            free_cursor(person.player(), true);
            draw_lobby(person.player(), lobby);
        }
    }
}

/// In the match one with a seat sees the game alone, and one with none the seats to take.
pub fn paint_playing(people: &mut People, draft: &Draft) {
    for person in people.iter_mut() {
        if draft.seat_of(&person.connection).is_none() {
            paint_seats(person, draft, true);
        } else if person.screen.drawn != Some(Drawn::NoBoard) {
            release_screen(person);
        }
    }
}

/// Once the match is over, each person gets the game's HUD back, and one who
/// was choosing a seat the mouse.
pub fn paint_over(people: &mut People) {
    for person in people.iter_mut() {
        if person.screen.changed(&Drawn::Over) {
            free_cursor(person.player(), false);
            person.hud.show_match_over(person.player());
            show(person.player(), panel());
        }
    }
}

/// Gives every person the mouse and the game's team picker back.
pub fn release_screens(people: &mut People) {
    for person in people.iter_mut() {
        release_screen(person);
    }
}

/// An empty screen clears the board and keeps the HUD claims, the Tab screen's
/// and the ability bar's, which hide would drop with it.
fn release_screen(person: &mut Person) {
    let player = person.player();
    free_cursor(player, false);
    person.hud.show_picker(player);
    show(player, panel());
    person.screen.drawn = Some(Drawn::NoBoard);
}
