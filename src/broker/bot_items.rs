use modlock::prelude::*;

use crate::r#match::HeroRead;

/// The upgrade bit the game sets on a corrupted item.
const CORRUPTED_BIT: u32 = 0x80;

/// The game has corrupted forms only for its items from this tier up, the dearest.
const LOWEST_CORRUPTIBLE_TIER: u8 = 3;

fn tier_of(ability: &Ability) -> u8 {
    item(&ability.name).map_or(0, |item| item.tier)
}

fn is_corrupted(ability: &Ability) -> bool {
    ability.upgrades & CORRUPTED_BIT != 0
}

/// Each bot corrupts its dearest items until it holds limit corrupted ones, the limit a person has.
pub fn corrupt_bot_items(heroes: &[&HeroRead], limit: usize) {
    for HeroRead {
        connection, owned, ..
    } in heroes
    {
        if !connection.bot {
            continue;
        }
        let corrupted = owned.iter().filter(|ability| is_corrupted(ability)).count();
        let mut dearest: Vec<&Ability> = owned
            .iter()
            .filter(|ability| tier_of(ability) >= LOWEST_CORRUPTIBLE_TIER && !is_corrupted(ability))
            .collect();
        dearest.sort_by_key(|ability| std::cmp::Reverse(tier_of(ability)));
        for ability in dearest.into_iter().take(limit.saturating_sub(corrupted)) {
            let done = connection.player.set_ability(&AbilityOptions {
                ability: ability.name.clone(),
                upgrades: Some(ability.upgrades | CORRUPTED_BIT),
                ..Default::default()
            });
            log!(
                "broker: {} corrupted {}: {done}",
                connection.name,
                ability.name
            );
        }
    }
}
