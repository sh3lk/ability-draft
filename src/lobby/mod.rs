//! What the rest of the mod takes from lobby.

mod camera;
mod room;
mod waiting;

pub use camera::spot_of;
pub use room::{LobbyBot, LobbyPerson, LobbyState, Room};
pub use waiting::WaitView;
