use modlock::console;
use modlock::entity::{self, CBaseEntity, CCitadelTriggerCorruptedItemShop, Class};
use modlock::prelude::*;

use super::bot_items::corrupt_bot_items;
use crate::r#match::{game_rules, HeroRead};

/// One of the Broker's two places on dl_midtown, as the map's entity data has it.
struct Booth {
    /// Begins the name of each of the booth's entities on the map.
    prefab: u32,
    zone: Vector,
    glow: Vector,
    yaw: f64,
}

const BOOTHS: [Booth; 2] = [
    Booth {
        prefab: 3568,
        zone: Vector {
            x: 1056.0,
            y: -3108.0,
            z: 464.0,
        },
        glow: Vector {
            x: 1048.0,
            y: -2977.0,
            z: 512.0,
        },
        yaw: 270.0,
    },
    Booth {
        prefab: 3578,
        zone: Vector {
            x: -1056.0,
            y: 3108.0,
            z: 464.0,
        },
        glow: Vector {
            x: -1048.0,
            y: 2977.0,
            z: 512.0,
        },
        yaw: 90.0,
    },
];

/// Ends the name of each entity of a booth this touches.
const PULSE: &str = "pulse";
const CLOSED_DOOR: &str = "door_closed";
const CLOSED_SIGN: &str = "closed_prop";

/// The game's team number for what serves both teams, as a booth's zone and glow do.
const NO_TEAM: i32 = 0;

const GLOW_EFFECT: &str = "particles/environmental/corrupted_dealer_glow.vpcf";

/// The spawn flags the map gives its shop zones.
const ZONE_SPAWN_FLAGS: i32 = 4097;

/// Lets the game open and restock the Broker; a match reads this as its world loads.
pub fn switch_on_broker() {
    console::citadel_corrupted_item_shop_enabled().set(true);
}

/// When the Broker first opens, as the lobby chooses: never, or after so many minutes of the match.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BrokerOpening {
    Never = 0,
    Fifteen = 15,
    #[default]
    Thirty = 30,
}

impl BrokerOpening {
    pub fn minutes(self) -> i32 {
        self as i32
    }
}

/// In the order the lobby shows them.
pub const BROKER_OPENINGS: [BrokerOpening; 3] = [
    BrokerOpening::Never,
    BrokerOpening::Fifteen,
    BrokerOpening::Thirty,
];

/// Far past the end of any match, for a Broker who never opens.
const NEVER_SECONDS: i32 = 360_000;

/// Sets when the game first opens the Broker, its spawn_time_base; the game
/// still adds its own spawn_time_variance, a couple of minutes either way. Set
/// as the draft begins, before the match starts again.
pub fn set_broker_opening(opening: BrokerOpening) {
    let never = opening == BrokerOpening::Never;
    let seconds = if never {
        NEVER_SECONDS
    } else {
        opening.minutes() * 60
    };
    console::citadel_corrupted_item_shop_spawn_time_base().set(seconds);
    if never {
        log!("broker: opens never");
    } else {
        log!("broker: opens after {} minutes", opening.minutes());
    }
}

impl Booth {
    fn facing(&self) -> Angles {
        Angles {
            pitch: 0.0,
            yaw: self.yaw,
            roll: 0.0,
        }
    }

    /// The booth's entities on the map whose name ends with part.
    fn named(&self, part: &str) -> Vec<u32> {
        find_entities_by_name(format!("{}_souls_dealer_{part}", self.prefab))
    }

    fn create_closed_zone(&self) -> Option<CCitadelTriggerCorruptedItemShop> {
        let options = EntityOptions {
            team: NO_TEAM,
            position: self.zone,
            facing: Some(self.facing()),
            // The minimap draws him from this entity, which has no model the game would send it by.
            transmit_always: Some(true),
            ..Default::default()
        };
        let prefab = self.prefab;
        entity::citadel_trigger_corrupted_item_shop().create_with(&options, |keys| {
            keys.model = Some(format!(
                "maps/dl_midtown/entities/{prefab}_souls_dealer_shop_trigger_14781_{prefab}_154.vmdl"
            ));
            keys.spawnflags = Some(ZONE_SPAWN_FLAGS);
            keys.StartDisabled = Some(true);
        })
    }

    /// Opens the door through the map's own input and puts the glow in place.
    fn open(&self) {
        // The input hangs the booth's goods each time, so only a closed door gets it.
        if !self.named(CLOSED_DOOR).is_empty() {
            for pulse in self.named(PULSE) {
                fire_input(pulse, "InputOpen", None, None);
            }
        }
        for sign in self.named(CLOSED_SIGN) {
            CBaseEntity::of(sign).input_Kill();
        }
        let options = EntityOptions {
            team: NO_TEAM,
            position: self.glow,
            facing: Some(self.facing()),
            ..Default::default()
        };
        entity::info_particle_system().create_with(&options, |keys| {
            keys.effect_name = Some(GLOW_EFFECT.to_owned());
            keys.start_active = Some(true);
        });
    }
}

/// Keeps zones at the booths, opens the booths once the game opens him, and from
/// then on has the bots corrupt their items.
#[derive(Default)]
pub struct Broker {
    zones: Vec<CCitadelTriggerCorruptedItemShop>,
    opened: bool,
}

impl Broker {
    pub fn follow(&mut self, heroes: &[&HeroRead]) {
        if self.zones.is_empty() {
            self.zones = BOOTHS
                .iter()
                .filter_map(Booth::create_closed_zone)
                .collect();
        }
        let Some(rules) = game_rules() else {
            return;
        };
        let spawns = rules.m_nNumCorruptedItemShopSpawns().get().unwrap_or(0);
        if !self.opened && spawns != 0 {
            self.opened = true;
            for zone in &self.zones {
                zone.input_Enable();
            }
            for booth in &BOOTHS {
                booth.open();
            }
            log!("broker: open");
        }
        if self.opened {
            let limit = rules.m_nNumCorruptedItemsLimit().get().unwrap_or(0);
            corrupt_bot_items(heroes, usize::try_from(limit).unwrap_or(0));
        }
    }
}
