pub const SCRIPTS_DIR: &str = "ahkscript";

#[derive(Debug)]
pub enum ScriptCommand {
    KeyDown(String), // e.g., "ControlLeft"
    KeyUp(String),
    Click(String),   // e.g., "Left", "Right"
    Wait(u64),       // Milliseconds
}
