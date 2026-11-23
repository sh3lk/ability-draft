use modlock::prelude::*;
use modlock::ui::{ability_display, hide_hud};

/// What the mod hides of one person's game HUD: the team picker until the
/// match begins, and the Broker's countdown, which reads 34 days, until the
/// match is over. Modlock takes the hidden parts as a whole list, so each
/// change sends them all, and gives them all back when the person leaves.
#[derive(Clone, Copy)]
pub struct HudMask {
    hero_picker: bool,
    broker_countdown: bool,
}

impl Default for HudMask {
    fn default() -> Self {
        HudMask {
            hero_picker: false,
            broker_countdown: true,
        }
    }
}

impl HudMask {
    fn send(self, player: Player) {
        let parts = [
            (self.hero_picker, HudPart::HeroPicker),
            (self.broker_countdown, HudPart::BrokerCountdown),
        ];
        let hidden: Vec<HudPart> = parts
            .into_iter()
            .filter_map(|(hidden, part)| hidden.then_some(part))
            .collect();
        hide_hud(player, &hidden);
    }

    /// Hides the game's team picker, which is sent once.
    pub fn hide_picker(&mut self, player: Player) {
        if !self.hero_picker {
            self.hero_picker = true;
            self.send(player);
        }
    }

    pub fn show_picker(&mut self, player: Player) {
        if self.hero_picker {
            self.hero_picker = false;
            self.send(player);
        }
    }

    /// Once the match is over the Broker's countdown comes back, and so do the
    /// game's own abilities on Tab and the ability bar: the game's own lobby
    /// shows the same HUD.
    pub fn show_match_over(&mut self, player: Player) {
        self.broker_countdown = false;
        self.send(player);
        ability_display(player, &[]);
    }
}
