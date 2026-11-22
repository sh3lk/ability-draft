use std::collections::BTreeMap;

use modlock::prelude::*;
use modlock::ui::hide;

use crate::lobby::WaitView;
use crate::r#match::{connected_people, Training};
use crate::ui::{HudMask, Screen};

/// How long a person waits between two requests for their drafted hero.
const HERO_RETRY_SECONDS: f64 = 1.0;

/// Everything the mod remembers about one connected person: what their game
/// shows of the mod and what they last asked of it. It lasts as long as the
/// connection does, so one who joins again starts from nothing, as their game
/// does. What must outlive a connection, such as a drafted seat, is the stage's.
pub struct Person {
    pub connection: Connection,
    pub hud: HudMask,
    pub screen: Screen,
    /// The rows of the Tab screen last sent to them.
    pub tab_rows: Vec<AbilityRow>,
    pub wait_view: WaitView,
    pub training: Training,
    /// When their drafted hero was last asked for.
    hero_asked_at: Option<f64>,
    /// When they, a drafter with no hero, clicked the game's hero picker in the match.
    pub hero_clicked_at: Option<f64>,
    /// Whether they, who came after the lobby, were made a spectator.
    pub sent_to_spectators: bool,
}

impl Person {
    fn new(connection: Connection) -> Person {
        Person {
            connection,
            hud: HudMask::default(),
            screen: Screen::default(),
            tab_rows: Vec::new(),
            wait_view: WaitView::default(),
            training: Training::default(),
            hero_asked_at: None,
            hero_clicked_at: None,
            sent_to_spectators: false,
        }
    }

    pub fn player(&self) -> Player {
        self.connection.player
    }

    pub fn slot(&self) -> i32 {
        self.connection.player.slot()
    }

    /// Whether their drafted hero may be asked for again, which then counts as asked now.
    pub fn hero_ask_due(&mut self, now: f64) -> bool {
        let asked = self.hero_asked_at;
        if asked.is_some_and(|asked| now - asked < HERO_RETRY_SECONDS) {
            return false;
        }
        self.hero_asked_at = Some(now);
        true
    }
}

/// The people connected and ready, by slot.
#[derive(Default)]
pub struct People {
    by_slot: BTreeMap<i32, Person>,
}

impl People {
    /// Drops whoever left and starts whoever came. One who joined again in a
    /// slot is a new person: their game dropped the mod's screen, so the mod
    /// forgets what it showed them and draws from scratch.
    pub fn follow(&mut self) {
        let connected = connected_people();
        self.by_slot.retain(|slot, person| {
            connected.iter().any(|connection| {
                connection.player.slot() == *slot
                    && connection.generation == person.connection.generation
            })
        });
        for connection in connected {
            let slot = connection.player.slot();
            match self.by_slot.get_mut(&slot) {
                Some(person) => person.connection = connection,
                None => {
                    hide(connection.player);
                    self.by_slot.insert(slot, Person::new(connection));
                }
            }
        }
    }

    pub fn get_mut(&mut self, player: Player) -> Option<&mut Person> {
        self.by_slot.get_mut(&player.slot())
    }

    pub fn at_mut(&mut self, slot: i32) -> Option<&mut Person> {
        self.by_slot.get_mut(&slot)
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut Person> {
        self.by_slot.values_mut()
    }

    /// A new world starts every person afresh.
    pub fn clear(&mut self) {
        self.by_slot.clear();
    }
}
