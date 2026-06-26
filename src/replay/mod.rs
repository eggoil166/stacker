//! Recording parsing and normalized replay data.

mod recording;
mod types;

pub use recording::load_recording;
pub use types::{Handling, KeyEvent, KeyKind, Replay};
