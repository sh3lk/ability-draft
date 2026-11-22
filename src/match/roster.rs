use std::collections::BTreeMap;

use modlock::entity::Readable;
use modlock::prelude::*;

use crate::draft::{Team, ULTIMATE};

pub fn connected_people() -> Vec<Connection> {
    let mut all = players();
    all.retain(|c| c.ready && !c.bot);
    all
}

pub fn controller_of(pawn: u32) -> Option<u32> {
    let controller = read_field(pawn, "CBasePlayerPawn", "m_hController", FieldType::Handle);
    controller.and_then(u32::read)
}

/// One hero as last read, which the match's work shares: reading a hero's abilities walks the game's entities.
#[derive(Clone)]
pub struct HeroRead {
    pub connection: Connection,
    pub pawn: Pawn,
    pub owned: Vec<Ability>,
}

/// What the Tab screen and the ability bar show of a hero, to tell a changed read from the same one.
fn shown(read: &HeroRead) -> String {
    let HeroRead {
        connection,
        pawn,
        owned,
    } = read;
    let mut keys: Vec<String> = owned
        .iter()
        .filter(|a| a.slot <= ULTIMATE as i32)
        .map(|a| format!("{}:{}:{}", a.slot, a.name, a.upgrades))
        .collect();
    keys.sort();
    format!(
        "{} {} {} {} {} {}",
        connection.name,
        pawn.team,
        pawn.hero,
        pawn.ability_points,
        pawn.ability_unlocks,
        keys.join(" ")
    )
}

/// The heroes read one a frame, in turn by player slot, each kept until its next
/// read: a frame reads one hero, so no frame reads them all, and with a dozen
/// players each is read about five times a second.
pub struct HeroReads {
    /// By player slot.
    kept: BTreeMap<i32, HeroRead>,
    last_slot: i32,
}

impl Default for HeroReads {
    fn default() -> Self {
        HeroReads {
            kept: BTreeMap::new(),
            last_slot: -1,
        }
    }
}

impl HeroReads {
    /// Reads the next player's hero, or forgets the player while they have none on
    /// a team. Answers the read, and whether what it shows differs from the last.
    pub fn read_next(&mut self) -> Option<(HeroRead, bool)> {
        let all = players();
        self.kept
            .retain(|slot, _| all.iter().any(|c| c.player.slot() == *slot));
        let later = all.iter().filter(|c| c.player.slot() > self.last_slot);
        let connection = later
            .min_by_key(|c| c.player.slot())
            .or_else(|| all.iter().min_by_key(|c| c.player.slot()))?;
        let slot = connection.player.slot();
        self.last_slot = slot;
        let pawn = connection.player.pawn().filter(|_| connection.ready);
        let Some(pawn) = pawn.filter(|pawn| Team::of(pawn.team).is_some()) else {
            self.kept.remove(&slot);
            return None;
        };
        let read = HeroRead {
            connection: connection.clone(),
            pawn,
            owned: connection.player.abilities(),
        };
        let before = self.kept.insert(slot, read.clone());
        let changed = before.is_none_or(|before| shown(&before) != shown(&read));
        Some((read, changed))
    }

    /// The kept reads by player slot, each at most a round of the players old.
    pub fn all(&self) -> Vec<&HeroRead> {
        self.kept.values().collect()
    }
}
