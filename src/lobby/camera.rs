use modlock::prelude::*;

use crate::draft::Team;
use crate::r#match::controller_of;

/// Each team's view of the lobby, as the players chose them.
pub fn spot_of(team: Team) -> EntityPlacement {
    let (position, yaw) = match team {
        Team::HiddenKing => (
            Vector {
                x: -1237.8,
                y: -7205.8,
                z: 2270.4,
            },
            -90.5,
        ),
        Team::Archmother => (
            Vector {
                x: 1288.4,
                y: 7411.0,
                z: 2125.5,
            },
            89.5,
        ),
    };
    EntityPlacement {
        position,
        facing: Angles {
            pitch: 0.0,
            yaw,
            roll: 0.0,
        },
        velocity: None,
    }
}

const HANDLE_INDEX_MASK: u32 = 0x7fff;

/// A slot's controller is the entity at index slot + 1.
pub fn observer_of(slot: i32) -> Option<u32> {
    let index = u32::try_from(slot + 1).ok()?;
    find_entities("observer").into_iter().find(|pawn| {
        controller_of(*pawn).is_some_and(|controller| controller & HANDLE_INDEX_MASK == index)
    })
}
