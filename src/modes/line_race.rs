//! Line-race mode with no passive gravity.

use crate::replay::Handling;
use crate::sim::EngineConfig;

pub const GOAL_LINES: u32 = 40;

pub fn engine_config(handling: Handling, allow_180: bool) -> EngineConfig {
    EngineConfig {
        handling,
        allow_180,
        gravity: None,
        gravity_may20g: false,
    }
}
