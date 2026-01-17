use rdev::{listen, Event, EventType};
use std::sync::Arc;
use std::thread;
use std::time::Instant;
use crate::state::{AppState, SharedContext};
use crate::script::ScriptCommand;
use crate::player::run_script_player;

pub fn start_global_listener(ctx: Arc<SharedContext>) {
    println!("Global listener thread started.");
    
    let listen_func = move |event: Event| {
        if *ctx.show_debug.lock() {
            println!("RAW EVENT: {:?}", event);
        }

        let mut current_state = AppState::Idle;
        {
            let state_guard = ctx.state.lock();
            current_state = *state_guard;
        }

        match current_state {
            AppState::Idle => {
                match event.event_type {
                    EventType::KeyPress(key) => {
                        if key == ctx.record_toggle_key {
                            let mut state_guard = ctx.state.lock();
                            *state_guard = AppState::Recording;
                            ctx.recorded_events.lock().clear();
                            *ctx.last_event_time.lock() = Some(Instant::now());
                            println!("AppState -> Recording (via toggle key)");
                        } else if key == ctx.playback_trigger_key {
                            let mut state_guard = ctx.state.lock();
                            let playback_ctx = ctx.clone();
                            let script_opt = ctx.current_script_path.lock().clone();
                            
                            if let Some(path) = script_opt {
                                *state_guard = AppState::Playing;
                                println!("AppState -> Playing script: {:?}", path);
                                thread::spawn(move || {
                                    run_script_player(playback_ctx, path);
                                });
                            }
                        }
                    },
                    _ => {}
                }
            },
            AppState::Recording => {
                match event.event_type {
                    EventType::KeyPress(key) => {
                        if key == ctx.record_toggle_key {
                            let mut state_guard = ctx.state.lock();
                            *state_guard = AppState::Idle;
                            println!("AppState -> Idle (Recording Stopped)");
                            return;
                        }
                        record_event(&ctx, ScriptCommand::KeyDown(format!("{:?}", key)));
                    },
                    EventType::KeyRelease(key) => {
                        if key == ctx.record_toggle_key {
                            return;
                        }
                        record_event(&ctx, ScriptCommand::KeyUp(format!("{:?}", key)));
                    },
                    EventType::ButtonPress(btn) => {
                        record_event(&ctx, ScriptCommand::Click(format!("{:?}", btn)));
                    },
                    _ => {}
                }
            },
            AppState::Playing => {
                if let EventType::KeyPress(key) = event.event_type {
                    if key == ctx.emergency_key {
                        println!("EMERGENCY STOP (Esc Pressed)");
                        let mut state_guard = ctx.state.lock();
                        *state_guard = AppState::Idle;
                    }
                }
            }
        }
    };

    if let Err(error) = listen(listen_func) {
        eprintln!("CRITICAL ERROR in rdev listener: {:?}", error);
    }
}

fn record_event(ctx: &SharedContext, cmd: ScriptCommand) {
    let mut last_time = ctx.last_event_time.lock();
    let now = Instant::now();
    
    if let Some(prev) = *last_time {
        let delta = now.duration_since(prev).as_millis() as u64;
        if delta > 10 {
            ctx.recorded_events.lock().push(ScriptCommand::Wait(delta));
        }
    }
    
    ctx.recorded_events.lock().push(cmd);
    *last_time = Some(now);
}
