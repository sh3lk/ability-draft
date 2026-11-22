use super::rules::{game_rules, POST_GAME};

pub fn match_over() -> bool {
    let state = game_rules().and_then(|rules| rules.m_eGameState().get());
    state.is_some_and(|state| state >= POST_GAME)
}
