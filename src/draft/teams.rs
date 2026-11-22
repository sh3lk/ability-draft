/// The game's team numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Team {
    HiddenKing = 2,
    Archmother = 3,
}

/// Team.HiddenKing first, which wins a tie.
pub const TEAMS: [Team; 2] = [Team::HiddenKing, Team::Archmother];

pub const TEAM_SEATS: usize = 6;

impl Team {
    /// Modlock reports a team as a plain number; this is where it becomes a Team.
    pub fn of(number: i32) -> Option<Team> {
        TEAMS.into_iter().find(|team| team.number() == number)
    }

    pub fn number(self) -> i32 {
        self as i32
    }
}
