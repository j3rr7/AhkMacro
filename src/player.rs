use enigo::{Enigo, Button, Direction, Keyboard, Mouse};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use crate::state::{AppState, SharedContext};
use crate::keyboard::map_str_to_key;

pub fn run_script_player(ctx: Arc<SharedContext>, path: PathBuf) {
    let file = match File::open(path) {
        Ok(f) => f,
        Err(_) => {
            *ctx.state.lock() = AppState::Idle;
            return;
        }
    };
    let reader = BufReader::new(file);

    let mut enigo = Enigo::new(&enigo::Settings::default()).expect("Could not initialize Enigo");

    for line_res in reader.lines() {
        if *ctx.state.lock() != AppState::Playing {
            break; 
        }

        if let Ok(line) = line_res {
            let parts: Vec<&str> = line.trim().split_whitespace().collect();
            if parts.is_empty() { continue; }

            let cmd = parts[0];
            let arg = parts.get(1).unwrap_or(&"");

            match cmd {
                "WAIT" => {
                    if let Ok(ms) = arg.parse::<u64>() {
                        thread::sleep(Duration::from_millis(ms));
                    }
                },
                "DOWN" => {
                    if let Some(k) = map_str_to_key(arg) {
                        let _ = enigo.key(k, Direction::Press);
                    }
                },
                "UP" => {
                    if let Some(k) = map_str_to_key(arg) {
                        let _ = enigo.key(k, Direction::Release);
                    }
                },
                "CLICK" => {
                    match *arg {
                        "Left" => { let _ = enigo.button(Button::Left, Direction::Click); },
                        "Right" => { let _ = enigo.button(Button::Right, Direction::Click); },
                        _ => {}
                    }
                },
                _ => {}
            }
        }
    }

    *ctx.state.lock() = AppState::Idle;
}
