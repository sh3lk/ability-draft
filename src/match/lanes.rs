use std::collections::HashMap;

use modlock::entity::{CCitadelPlayerController, Class};
use modlock::prelude::*;

use super::roster::controller_of;
use super::rules::{game_rules, GAME_IN_PROGRESS, PRE_GAME_WAIT};
use crate::draft::{Seat, TEAMS};

/// dl_midtown's lanes, as its barracks and ropes number them: yellow, blue and
/// purple. The game's other lane, green, is 3, and this map has none. A tie for
/// the emptiest lane goes to the earliest here.
const LANES: [i8; 3] = [1, 4, 6];

fn assign_lane(player: Player, lane: i8) -> bool {
    let controller = player.pawn().and_then(|pawn| controller_of(pawn.entity));
    controller.is_some_and(|controller| {
        let controller = CCitadelPlayerController::of(controller);
        controller.m_nAssignedLane().set(lane) && controller.m_nOriginalLaneAssignment().set(lane)
    })
}

/// Spreads each team's people over its lanes, two to a lane.
fn assign_lanes(seats: &[Seat]) {
    for team in TEAMS {
        let mut counts: HashMap<i8, usize> = HashMap::new();
        for seat in seats
            .iter()
            .filter(|seat| seat.team == team && !seat.is_bot())
        {
            let Some(player) = seat.player() else {
                continue;
            };
            let count = |lane: &i8| counts.get(lane).copied().unwrap_or(0);
            let lane = LANES.into_iter().min_by_key(count).unwrap_or(LANES[0]);
            *counts.entry(lane).or_default() += 1;
            log!("draft: player {} takes lane {lane}", player.slot());
            if !assign_lane(player, lane) {
                log!("draft: could not give player {} lane {lane}", player.slot());
            }
        }
    }
}

/// Gives every person a lane, then has the game start its match again, which starts each hero on a rope.
pub fn start_on_ropes(seats: &[Seat]) {
    assign_lanes(seats);
    let restarted = game_rules().is_some_and(|rules| {
        let start = rules.m_flGameStateStartTime().get();
        start.is_some_and(|start| {
            rules.m_eGameState().set(PRE_GAME_WAIT) && rules.m_flGameStateEndTime().set(start)
        })
    });
    if restarted {
        log!("draft: the game starts its match again, each hero on its rope");
    } else {
        log!("draft: could not start the match again");
    }
}

/// Whether the game runs its match, as once it has started it again; a world without its rules counts as running.
pub fn match_started() -> bool {
    game_rules().is_none_or(|rules| rules.m_eGameState().get() == Some(GAME_IN_PROGRESS))
}
