use std::collections::HashSet;

use super::draft::{Draft, Picks};
use super::pool::{drafted, PoolAbility, POOL_HEROES};
use super::random::Rng;
use super::slots::{REGULAR_ABILITIES, ULTIMATE};

/// For a seat that came after the draft: random abilities nobody drafted, by ability slot.
pub fn leftover_picks(draft: &Draft, rng: &mut Rng) -> Picks {
    let taken: HashSet<&str> = draft
        .seats
        .iter()
        .flat_map(|seat| seat.picks.iter().flatten().map(|pick| pick.name))
        .collect();
    let mut leftovers = |ultimate: bool| -> Vec<&'static PoolAbility> {
        let offered = POOL_HEROES.iter().flat_map(|hero| {
            let column = hero.abilities.iter().enumerate();
            column.filter(|(slot, ability)| {
                (*slot == ULTIMATE) == ultimate && drafted(ability) && !taken.contains(ability.name)
            })
        });
        rng.shuffled(offered.map(|(_, ability)| ability))
    };
    let regular = leftovers(false);
    let mut picks: Picks = [None; 4];
    for (slot, pick) in picks.iter_mut().enumerate().take(REGULAR_ABILITIES) {
        *pick = regular.get(slot).copied();
    }
    picks[ULTIMATE] = leftovers(true).first().copied();
    picks
}
