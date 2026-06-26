//! Live keyboard InputSource backed by terminal key events.

use std::io;

use ratatui::crossterm::event::{
    KeyEvent, KeyEventKind, KeyboardEnhancementFlags, PopKeyboardEnhancementFlags,
    PushKeyboardEnhancementFlags,
};
use ratatui::crossterm::{execute, terminal};

use crate::config::keymap::KeyMap;
use crate::sim::input::{FrameInput, InputKind, InputSource};

/// Accumulates this frame's translated key edges; drained once per frame.
pub struct LiveInput {
    buffer: Vec<FrameInput>,
    keymap: KeyMap,
}

impl LiveInput {
    pub fn new() -> LiveInput {
        LiveInput {
            buffer: Vec::new(),
            keymap: KeyMap::default(),
        }
    }

    pub fn with_keymap(keymap: KeyMap) -> LiveInput {
        LiveInput {
            buffer: Vec::new(),
            keymap,
        }
    }

    /// Push a pre-translated FrameInput directly (used by the raw-input backend and tests).
    pub fn push_frame_input(&mut self, fi: crate::sim::input::FrameInput) {
        self.buffer.push(fi);
    }

    /// Translates a terminal key event when press and release events are available.
    pub fn push(&mut self, key: KeyEvent) {
        let kind = match key.kind {
            KeyEventKind::Press => InputKind::Down,
            KeyEventKind::Release => InputKind::Up,
            KeyEventKind::Repeat => return,
        };
        let Some(action) = self.keymap.action(key.code) else {
            return;
        };
        self.buffer.push(FrameInput {
            subframe: 0.0,
            kind,
            action,
            hoisted: false,
        });
    }

    /// Translates a terminal key event as a single tap for terminals without releases.
    pub fn push_tap(&mut self, key: KeyEvent) {
        if !matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat) {
            return;
        }
        let Some(action) = self.keymap.action(key.code) else {
            return;
        };
        self.buffer.push(FrameInput {
            subframe: 0.0,
            kind: InputKind::Down,
            action,
            hoisted: false,
        });
        self.buffer.push(FrameInput {
            subframe: 1.0,
            kind: InputKind::Up,
            action,
            hoisted: false,
        });
    }
}

impl Default for LiveInput {
    fn default() -> Self {
        LiveInput::new()
    }
}

impl InputSource for LiveInput {
    fn frame_inputs(&mut self, _frame: i32) -> Vec<FrameInput> {
        std::mem::take(&mut self.buffer)
    }

    fn has_frame(&self, _frame: i32) -> bool {
        true
    }
}

/// True if the terminal supports enhanced keyboard events with key release data.
pub fn kitty_supported() -> bool {
    terminal::supports_keyboard_enhancement().unwrap_or(false)
}

/// Enables key release and repeat reporting.
pub fn enable_kitty<W: io::Write>(w: &mut W) -> io::Result<()> {
    execute!(
        w,
        PushKeyboardEnhancementFlags(KeyboardEnhancementFlags::REPORT_EVENT_TYPES)
    )
}

pub fn disable_kitty<W: io::Write>(w: &mut W) -> io::Result<()> {
    execute!(w, PopKeyboardEnhancementFlags)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::input::{Action, InputKind, InputSource};
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};

    fn key(code: KeyCode, kind: KeyEventKind) -> KeyEvent {
        KeyEvent {
            code,
            modifiers: KeyModifiers::NONE,
            kind,
            state: KeyEventState::NONE,
        }
    }

    #[test]
    fn buffers_press_and_release_as_frame_inputs_then_drains() {
        let mut live = LiveInput::new();
        live.push(key(KeyCode::Left, KeyEventKind::Press));
        live.push(key(KeyCode::Char(' '), KeyEventKind::Press));
        let inputs = live.frame_inputs(0);
        assert_eq!(inputs.len(), 2);
        assert_eq!(inputs[0].action, Action::MoveLeft);
        assert_eq!(inputs[0].kind, InputKind::Down);
        assert_eq!(inputs[0].subframe, 0.0);
        assert_eq!(inputs[1].action, Action::HardDrop);
        // Draining empties the buffer.
        assert!(live.frame_inputs(1).is_empty());
    }

    #[test]
    fn release_maps_to_up_and_unbound_repeat_ignored() {
        let mut live = LiveInput::new();
        live.push(key(KeyCode::Left, KeyEventKind::Release));
        live.push(key(KeyCode::Char('q'), KeyEventKind::Press)); // unbound -> ignored
        live.push(key(KeyCode::Left, KeyEventKind::Repeat)); // repeat -> ignored (held state, not an edge)
        let inputs = live.frame_inputs(0);
        assert_eq!(inputs.len(), 1);
        assert_eq!(inputs[0].action, Action::MoveLeft);
        assert_eq!(inputs[0].kind, InputKind::Up);
    }

    #[test]
    fn tap_fallback_pulses_press_and_repeat() {
        let mut live = LiveInput::new();
        live.push_tap(key(KeyCode::Left, KeyEventKind::Press));
        live.push_tap(key(KeyCode::Right, KeyEventKind::Repeat));
        live.push_tap(key(KeyCode::Char('q'), KeyEventKind::Press));
        live.push_tap(key(KeyCode::Left, KeyEventKind::Release));
        let inputs = live.frame_inputs(0);
        assert_eq!(inputs.len(), 4);
        assert_eq!(inputs[0].action, Action::MoveLeft);
        assert_eq!(inputs[0].kind, InputKind::Down);
        assert_eq!(inputs[1].action, Action::MoveLeft);
        assert_eq!(inputs[1].kind, InputKind::Up);
        assert_eq!(inputs[2].action, Action::MoveRight);
        assert_eq!(inputs[2].kind, InputKind::Down);
        assert_eq!(inputs[3].action, Action::MoveRight);
        assert_eq!(inputs[3].kind, InputKind::Up);
    }

    #[test]
    fn has_frame_is_always_true() {
        let live = LiveInput::new();
        assert!(live.has_frame(0));
        assert!(live.has_frame(1_000_000));
    }
}
