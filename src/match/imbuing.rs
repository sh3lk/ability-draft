use modlock::prelude::*;

use crate::draft::ABILITY_SLOTS;

/// Buys an imbuing item for the game's own buydependentitem, which the mod
/// claims: the game looks up the hero's own ability for the slot, so it refuses
/// a drafted one. Modlock's buy_item sells it under the shop's rules, charging
/// the souls, and imbues whatever ability the hero holds in that slot.
///
/// Takes the arguments of buydependentitem: the item, the ability's slot and the purchase's source.
pub fn buy_imbuing_item(player: Player, args: &str) {
    let mut words = args.split_whitespace();
    let name = words.next().unwrap_or("");
    let slot = words.next().and_then(|slot| slot.parse::<usize>().ok());
    let source = words.next().and_then(|source| source.parse::<u32>().ok());
    let (Some(ability), Some(source)) = (slot.filter(|slot| ABILITY_SLOTS.contains(slot)), source)
    else {
        return;
    };
    if !item(name).is_some_and(|item| item.imbue) {
        return;
    }
    let bought = player.buy_item(name, Some(ability as u32), Some(source));
    log!(
        "shop: {name} on slot {ability} of player {}: {}",
        player.slot(),
        if bought { "bought" } else { "refused" }
    );
}
