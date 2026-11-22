//! Ability Draft: every player drafts a hero and four abilities from a shared
//! board, then plays the match with them.
//!
//! flow holds the mod and hands each event to its stage; stage has the stages,
//! each with its own data; person has what the mod remembers of one
//! connection; and draft, lobby, match, broker and ui handle their own parts.

// The game calls the mod only in its sandbox, so a build for tests calls most of it from nowhere.
#![cfg_attr(not(target_family = "wasm"), allow(dead_code))]

mod broker;
mod draft;
mod flow;
mod lobby;
mod r#match;
mod person;
mod stage;
mod ui;

use modlock::prelude::*;

use crate::broker::switch_on_broker;
use crate::draft::POOL_HEROES;
use crate::flow::AbilityDraft;

impl Mod for AbilityDraft {
    fn start(&mut self, _event: &StartEvent) {
        // Every hero's abilities may land on any hero, so the world loads them all.
        precache(&PrecacheOptions {
            heroes: POOL_HEROES
                .iter()
                .map(|hero| hero.name.to_owned())
                .collect(),
            ..Default::default()
        });
        switch_on_broker();

        // The game's own hero picker sends selecthero; the mod answers it, so that
        // nobody leaves the hero the draft gave them or takes one after the draft.
        command("selecthero", Self::hero_command);

        // The game's own command for an item that strengthens an ability buys nothing
        // for a drafted hero; the mod buys it through the shop for the drafted ability.
        command("buydependentitem", Self::buy_imbuing_item);

        // Alt with an ability's key sends the first, a click on the ability bar the
        // second, and a click on it with Tab held the third or, by the ability's name,
        // the fourth; the game would buy the hero's ability for that place by default,
        // which for a drafted hero may sit in another, or in the field only start
        // learning it, or buy nothing for another hero's ability.
        command("trainorupgradeability", Self::upgrade_by_key);
        command("upgrade_ability", Self::upgrade_by_slot);
        command("upgrade_ability_in_field", Self::upgrade_by_slot);
        command("trainability", Self::upgrade_by_name);
    }

    fn world(&mut self, _event: &WorldEvent) {
        self.reset_for_world();
    }

    fn frame(&mut self, event: &FrameEvent) {
        self.frame_at(event.time_seconds);
    }
}

modlock::run!(AbilityDraft::default());
