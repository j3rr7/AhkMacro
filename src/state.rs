use parking_lot::Mutex;
use std::path::PathBuf;
use std::time::Instant;
use crate::script::ScriptCommand;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum AppState {
    Idle,
    Recording,
    Playing,
}

pub struct SharedContext {
    pub state: Mutex<AppState>,
    pub current_script_path: Mutex<Option<PathBuf>>,
    
    // Triggers
    pub record_toggle_key: rdev::Key, // Key to Start/Stop recording (e.g. F9)
    pub playback_trigger_key: rdev::Key, // Key to Run script (e.g. F6)
    pub emergency_key: rdev::Key,     // Key to Kill everything (e.g. Escape)

    // Recorder Buffer
    pub recorded_events: Mutex<Vec<ScriptCommand>>,
    pub last_event_time: Mutex<Option<Instant>>,

    // Debug
    pub show_debug: Mutex<bool>,
}

impl SharedContext {
    pub fn new() -> Self {
        Self {
            state: Mutex::new(AppState::Idle),
            current_script_path: Mutex::new(None),
            
            // Hardcoded defaults for MVP
            record_toggle_key: rdev::Key::F9,
            playback_trigger_key: rdev::Key::F6,
            emergency_key: rdev::Key::Escape,

            recorded_events: Mutex::new(Vec::new()),
            last_event_time: Mutex::new(None),
            show_debug: Mutex::new(false),
        }
    }
}
