use modlock::prelude::*;
use modlock::ui::ability_display;

use crate::draft::{pool_ability, Draft, ABILITY_SLOTS};
use crate::person::People;
use crate::r#match::HeroRead;

/// The picture of an ability outside the pool, which has none of its own here.
const UNKNOWN_ICON: &str = "s2r://panorama/images/hud/ping/ping_icon_question.vsvg";

/// Each hero's four abilities as Modlock's ability_display shows them: the held
/// ability's own window over its pool picture, a question mark for one outside
/// the pool, and the game's own in a slot that holds none.
///
/// A key shows the upgrades bought on it this match, which its seat keeps, as
/// well as what its ability holds: an ability turns into another form once
/// pressed, such as ability_magician_cloneturret_trigger, which teleports to
/// the clone ability_magician_cloneturret made, and Lycan Curse swaps in the
/// wolf's; such a form is an ability of its own, with no upgrades, though the
/// key's are there all along.
fn display_rows(heroes: &[&HeroRead], draft: &Draft) -> Vec<AbilityRow> {
    let mut ordered: Vec<&HeroRead> = heroes.to_vec();
    ordered.sort_by_key(|hero| (hero.pawn.team, hero.connection.player.slot()));
    let row = |hero: &HeroRead| {
        let seat = draft.seat_of(&hero.connection);
        let bought = seat.map_or([0; 4], |seat| seat.bought);
        let shown = |slot: usize| {
            let held = hero.owned.iter().find(|a| a.slot == slot as i32);
            held.map_or_else(ShownAbility::default, |held| ShownAbility {
                ability: item_id(&held.name),
                image: pool_ability(&held.name)
                    .map_or(UNKNOWN_ICON, |ability| ability.icon)
                    .to_owned(),
                upgrades: bought[slot] | held.upgrades,
            })
        };
        AbilityRow {
            player: hero.connection.player,
            abilities: ABILITY_SLOTS.into_iter().map(shown).collect(),
            ..Default::default()
        }
    };
    ordered.into_iter().map(row).collect()
}

/// Shows every person each hero's drafted abilities on Tab's rows, and their
/// own on their ability bar, through Modlock, which draws them in the game's
/// frames and pips with the game's ability window over each, and gives the
/// game's own back as a person leaves or the screen ends.
pub fn send_tab(people: &mut People, heroes: &[&HeroRead], draft: &Draft) {
    // Every viewer gets the same rows; Modlock marks each viewer's own.
    let rows = display_rows(heroes, draft);
    for person in people.iter_mut() {
        if person.tab_rows != rows {
            person.tab_rows.clone_from(&rows);
            ability_display(person.player(), &rows);
        }
    }
}

/// A new lobby gives every person the game's own abilities back.
pub fn show_own_abilities() {
    for c in players() {
        ability_display(c.player, &[]);
    }
}
