use modlock::prelude::*;

use super::brought::make_room_for;
use crate::draft::{native, Picks, PoolAbility, ABILITY_SLOTS, ULTIMATE};

/// Whether the hero is up: alive, with stamina.
pub fn standing(pawn: &Pawn) -> bool {
    pawn.health > 0 && pawn.stamina.is_some()
}

/// Whether the hero owns its four ability keys.
pub fn owns_keys(owned: &[Ability]) -> bool {
    let has = |slot: usize| owned.iter().any(|a| a.slot == slot as i32);
    ABILITY_SLOTS.into_iter().all(has)
}

/// A hero's abilities can change only once it has fully spawned: alive, with
/// stamina, and owning its four ability keys. Reading a hero's abilities walks
/// the game's entities, so one who has no read at hand asks standing first.
pub fn spawned(pawn: &Pawn, owned: &[Ability]) -> bool {
    standing(pawn) && owns_keys(owned)
}

struct Wanted {
    ability: &'static PoolAbility,
    slot: usize,
}

/// A drafted ability the hero holds in another slot waits until that slot has
/// changed, so the hero never holds it twice when it can be helped.
pub fn grant(player: Player, picks: &Picks, owned: &[Ability]) {
    if owned.is_empty() {
        return;
    }
    let wanted = picks.iter().enumerate();
    let wanted: Vec<Wanted> = wanted
        .filter_map(|(slot, pick)| pick.map(|ability| Wanted { ability, slot }))
        .collect();
    let elsewhere = |w: &Wanted| {
        owned.iter().any(|a| {
            a.name == w.ability.name && a.slot != w.slot as i32 && a.slot <= ULTIMATE as i32
        })
    };
    for w in wanted.iter().filter(|w| !elsewhere(w)) {
        give(player, owned, w);
    }
    for w in wanted.iter().filter(|w| elsewhere(w)) {
        give(player, &player.abilities(), w);
    }
}

/// The game turns some abilities into another form while they are used, such as
/// ability_fencer_riposte_target_select for ability_fencer_riposte. Putting the
/// drafted ability back over such a form mid-use crashed the server.
fn already_given(held: &Ability, ability: &PoolAbility) -> bool {
    let form = held.name.strip_prefix(ability.name);
    form.is_some_and(|rest| rest.is_empty() || rest.starts_with('_'))
}

/// Lycan Curse swaps the first three keys for the wolf's abilities while it
/// runs and puts the held ones back when it ends (abilities.vdata,
/// ability_werewolf_transformation's m_mapWerewolfAbilities; no other ability
/// swaps keys). Putting drafted abilities over the wolf's gave them back with
/// no upgrades, locked.
const SWAPPED_IN: [(&str, [&str; 3]); 1] = [(
    "ability_werewolf_transformation",
    [
        "ability_werewolf_frenzy",
        "ability_werewolf_maulingleap",
        "ability_werewolf_cripplingslash",
    ],
)];

fn swapped_in(held: &Ability, owned: &[Ability]) -> bool {
    SWAPPED_IN.iter().any(|(swapper, swapped)| {
        swapped.contains(&held.name.as_str()) && owned.iter().any(|a| a.name == *swapper)
    })
}

fn held_in(owned: &[Ability], slot: usize) -> Option<&Ability> {
    owned.iter().find(|a| a.slot == slot as i32)
}

/// Keeps each key's upgrades: bought holds the upgrade bits bought on each key
/// this match, and whatever ability of the key it holds has them all: the
/// drafted one, given back after the game put its own abilities back, the form
/// it turns into once pressed, such as ability_magician_cloneturret_trigger,
/// or the wolf's while Lycan Curse runs.
///
/// A key that holds the hero's own ability in its own slot is left to the game,
/// which keeps those upgrades and the points paid for them: writing the bits
/// back here, free, after the game had taken them back with a refund gave the
/// player the points twice.
pub fn keep_upgrades(player: Player, hero: u32, picks: &Picks, owned: &[Ability], bought: &mut [u32; 4]) {
    for slot in ABILITY_SLOTS {
        let (Some(held), Some(pick)) = (held_in(owned, slot), picks[slot]) else {
            continue;
        };
        if !rewrites(hero, slot, held, pick, owned) {
            continue;
        }
        let merged = bought[slot] | held.upgrades;
        bought[slot] = merged;
        let kept = merged != held.upgrades
            && player.set_ability(&AbilityOptions {
                ability: held.name.clone(),
                upgrades: Some(merged),
                ..Default::default()
            });
        if kept {
            log!(
                "draft: kept upgrades {merged} of key {slot} on {} of player {}",
                held.name,
                player.slot()
            );
        }
    }
}

/// Whether keep_upgrades writes the key's bought bits back onto held, the
/// ability of slot: only onto the drafted pick or a form of it, and never onto
/// the hero's own ability in its own slot.
fn rewrites(hero: u32, slot: usize, held: &Ability, pick: &PoolAbility, owned: &[Ability]) -> bool {
    !native(hero, slot, pick) && (already_given(held, pick) || swapped_in(held, owned))
}

fn give(player: Player, owned: &[Ability], wanted: &Wanted) {
    let Wanted { ability, slot } = *wanted;
    let held = held_in(owned, slot);
    if held.is_some_and(|held| already_given(held, ability) || swapped_in(held, owned)) {
        return;
    }
    make_room_for(player, ability.name);
    if !player.replace_ability(slot as u32, ability.name, None) {
        log!(
            "draft: could not give {} to slot {slot} of player {}",
            ability.name,
            player.slot()
        );
        return;
    }
    log!(
        "draft: gave {} to slot {slot} of player {} in place of {}",
        ability.name,
        player.slot(),
        held.map_or("nothing", |held| held.name.as_str())
    );
    if let Some(held) = held.filter(|held| held.upgrades != 0) {
        player.set_ability(&AbilityOptions {
            ability: ability.name.to_owned(),
            upgrades: Some(held.upgrades),
            ..Default::default()
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draft::POOL_HEROES;

    fn holding(pick: &PoolAbility, slot: usize) -> Ability {
        Ability {
            name: pick.name.to_string(),
            slot: slot as i32,
            ..Default::default()
        }
    }

    #[test]
    fn upgrades_stay_with_the_game_on_a_heros_own_key() {
        let hero = &POOL_HEROES[0];
        let own = &hero.abilities[1];
        let held = holding(own, 1);
        assert!(!rewrites(hero.id, 1, &held, own, &[held.clone()]));
    }

    #[test]
    fn upgrades_are_kept_on_a_drafted_key() {
        let hero = &POOL_HEROES[0];
        let drafted = &POOL_HEROES[1].abilities[1];
        let held = holding(drafted, 1);
        assert!(rewrites(hero.id, 1, &held, drafted, &[held.clone()]));
    }
}
