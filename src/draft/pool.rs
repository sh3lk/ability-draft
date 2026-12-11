#[rustfmt::skip]
#[path = "pool.gen.rs"]
mod table;

pub use table::POOL_HEROES;

/// Pawn.hero for a player without a hero.
pub const NO_HERO: u32 = 0;

#[derive(Debug, PartialEq, Eq)]
pub struct PoolAbility {
    /// Such as citadel_ability_card_toss.
    pub name: &'static str,
    /// An image's src.
    pub icon: &'static str,
}

#[derive(Debug, PartialEq, Eq)]
pub struct PoolHero {
    /// Such as hero_wraith.
    pub name: &'static str,
    /// As Pawn.hero reports it.
    pub id: u32,
    /// Such as Wraith.
    pub title: &'static str,
    /// The small one, as an image's src.
    pub portrait: &'static str,
    /// By ability slot.
    pub abilities: [PoolAbility; 4],
}

/// The tall 280 by 380 portrait the game keeps beside each small one.
pub fn hero_card(hero: &PoolHero) -> String {
    for small in ["_sm.psd", "_sm.png"] {
        if let Some(stem) = hero.portrait.strip_suffix(small) {
            return format!("{stem}_card.psd");
        }
    }
    hero.portrait.to_owned()
}

pub fn hero_by_id(id: u32) -> Option<&'static PoolHero> {
    POOL_HEROES.iter().find(|hero| hero.id == id)
}

/// Whether the hero with id holds ability in slot as its own: the game then
/// keeps the ability's upgrades and the points spent on them itself.
pub fn native(id: u32, slot: usize, ability: &PoolAbility) -> bool {
    hero_by_id(id)
        .and_then(|hero| hero.abilities.get(slot))
        .is_some_and(|own| own.name == ability.name)
}

/// Abilities the board shows crossed out from the start, which nobody may
/// draft. Sinclair's Audience Participation, drafted onto another hero, copies
/// nothing. Deadman Danny's Charge Blast and Flamethrower take the ability on
/// the hero's second key as his Rocketeer, and with any other ability there the
/// server crashes.
const LEFT_OUT_ABILITIES: [&str; 3] = [
    "ability_magician_copyult",
    "ability_deadpack_chargeblast",
    "ability_deadpack_flamethrower",
];

pub fn drafted(ability: &PoolAbility) -> bool {
    !LEFT_OUT_ABILITIES.contains(&ability.name)
}

fn pool_abilities() -> impl Iterator<Item = &'static PoolAbility> {
    POOL_HEROES.iter().flat_map(|hero| &hero.abilities)
}

/// The offered ability named name, or the one whose form in use it is, such as
/// ability_fencer_riposte for ability_fencer_riposte_target_select.
pub fn pool_ability(name: &str) -> Option<&'static PoolAbility> {
    let form_of = |base: &&PoolAbility| {
        name.strip_prefix(base.name)
            .is_some_and(|rest| rest.starts_with('_'))
    };
    pool_abilities()
        .find(|ability| ability.name == name)
        .or_else(|| {
            pool_abilities()
                .filter(form_of)
                .max_by_key(|base| base.name.len())
        })
}
