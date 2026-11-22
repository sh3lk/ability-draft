use modlock::prelude::*;

use crate::draft::ALTERNATE;

/// By ability, the one it brings to the alternate fire's slot.
const BROUGHT: [(&str, &str); 2] = [
    (
        "ability_chessmaster_queen",
        "ability_chessmaster_movechesspiece",
    ),
    ("ability_artist_homingbrush", "ability_artist_pullbrush"),
];

pub fn make_room_for(player: Player, ability_name: &str) {
    let Some((_, brought)) = BROUGHT.iter().find(|(ability, _)| *ability == ability_name) else {
        return;
    };
    let owned = player.abilities();
    let held = owned.iter().find(|a| a.slot == ALTERNATE);
    if held.is_some_and(|held| held.name != *brought) {
        player.replace_ability(ALTERNATE as u32, brought, None);
    }
}
