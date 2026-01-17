use eframe::egui;
use glob::glob;
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;
use std::thread;

use crate::state::{AppState, SharedContext};
use crate::script::{ScriptCommand, SCRIPTS_DIR};
use crate::listener::start_global_listener;

pub struct AhkApp {
    pub shared: Arc<SharedContext>,
    pub available_scripts: Vec<PathBuf>,
    pub script_name_input: String,
    pub status_msg: String,
}

impl AhkApp {
    pub fn new(_cc: &eframe::CreationContext) -> Self {
        let _ = fs::create_dir_all(SCRIPTS_DIR);

        let shared = Arc::new(SharedContext::new());
        let shared_listener = shared.clone();

        thread::spawn(move || {
            start_global_listener(shared_listener);
        });

        let mut app = Self {
            shared,
            available_scripts: Vec::new(),
            script_name_input: "macro_1".to_string(),
            status_msg: "Ready. F9 to Record | F6 to Play".to_string(),
        };
        app.refresh_scripts();
        app
    }

    pub fn refresh_scripts(&mut self) {
        self.available_scripts.clear();
        if let Ok(paths) = glob(&format!("{}/*.txt", SCRIPTS_DIR)) {
            for entry in paths.filter_map(|e| e.ok()) {
                self.available_scripts.push(entry);
            }
        }
        let mut current = self.shared.current_script_path.lock();
        if current.is_none() && !self.available_scripts.is_empty() {
            *current = Some(self.available_scripts[0].clone());
        }
    }

    pub fn save_recording(&mut self) {
        let filename = format!("{}/{}.txt", SCRIPTS_DIR, self.script_name_input);
        let path = PathBuf::from(&filename);

        let success = {
            let events = self.shared.recorded_events.lock();
            if events.is_empty() {
                self.status_msg = "Nothing to save!".to_string();
                return;
            }

            if let Ok(mut file) = File::create(&path) {
                for cmd in events.iter() {
                    let line = match cmd {
                        ScriptCommand::KeyDown(k) => format!("DOWN {}\n", k),
                        ScriptCommand::KeyUp(k) => format!("UP {}\n", k),
                        ScriptCommand::Click(b) => format!("CLICK {}\n", b),
                        ScriptCommand::Wait(ms) => format!("WAIT {}\n", ms),
                    };
                    let _ = file.write_all(line.as_bytes());
                }
                true
            } else {
                false
            }
        };

        if success {
            self.status_msg = format!("Saved to {}", filename);
            self.refresh_scripts();
            *self.shared.current_script_path.lock() = Some(path);
        } else {
            self.status_msg = "Error saving file".to_string();
        }
    }
}

impl eframe::App for AhkApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let current_state = *self.shared.state.lock();

        // Adjust spacing for a larger feel
        let mut style = (*ctx.style()).clone();
        style.spacing.item_spacing = egui::vec2(10.0, 15.0);
        style.spacing.button_padding = egui::vec2(12.0, 8.0);
        ctx.set_style(style);

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(10.0);
                ui.heading(egui::RichText::new("Macro Hotkey").size(32.0).strong());
                ui.add_space(5.0);
                
                // State Indicator
                let state_text = match current_state {
                    AppState::Idle => egui::RichText::new("IDLE").color(egui::Color32::GRAY).size(20.0),
                    AppState::Recording => egui::RichText::new("⏺ RECORDING").color(egui::Color32::RED).size(20.0),
                    AppState::Playing => egui::RichText::new("▶ PLAYING").color(egui::Color32::GREEN).size(20.0),
                };
                ui.label(state_text);
                ui.add_space(10.0);
            });

            ui.separator();
            ui.add_space(10.0);

            // Status message with a nice frame
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(egui::RichText::new(&self.status_msg).italics().size(14.0));
            });

            ui.add_space(15.0);

            // Recorder Section
            ui.group(|ui| {
                ui.set_min_width(ui.available_width());
                ui.label(egui::RichText::new("RECORDER").strong().size(18.0));
                ui.add_space(5.0);

                ui.horizontal(|ui| {
                    ui.label("Filename:");
                    let response = ui.add(
                        egui::TextEdit::singleline(&mut self.script_name_input)
                            .hint_text("macro_name")
                            .desired_width(200.0)
                    );
                    if response.changed() {
                        // Reset status when typing
                    }
                    ui.label(".txt");
                });

                ui.add_space(10.0);

                ui.horizontal(|ui| {
                    if current_state != AppState::Recording {
                        if ui.add_sized([120.0, 40.0], egui::Button::new("💾 Save Recording")).clicked() {
                            self.save_recording();
                        }
                        ui.label(egui::RichText::new("Press F9 to Start").weak());
                    } else {
                        ui.add_sized([120.0, 40.0], egui::Button::new("⏺ Recording...").fill(egui::Color32::from_rgb(100, 0, 0)));
                        ui.label(egui::RichText::new("Press F9 to Stop").strong().color(egui::Color32::RED));
                    }
                });
            });

            ui.add_space(20.0);

            // Playback Section
            ui.group(|ui| {
                ui.set_min_width(ui.available_width());
                ui.label(egui::RichText::new("PLAYBACK").strong().size(18.0));
                ui.add_space(5.0);

                ui.horizontal(|ui| {
                    let selected_text = {
                        let current_path = self.shared.current_script_path.lock();
                        current_path.as_ref()
                            .and_then(|p| p.file_name())
                            .and_then(|n| n.to_str())
                            .unwrap_or("Select a script...")
                            .to_string()
                    };

                    egui::ComboBox::new(egui::Id::new("script_select"), "")
                        .selected_text(egui::RichText::new(selected_text).size(16.0))
                        .width(250.0)
                        .show_ui(ui, |ui| {
                            let mut current_path = self.shared.current_script_path.lock();
                            for path in &self.available_scripts {
                                let name = path.file_name().unwrap().to_str().unwrap().to_string();
                                if ui.selectable_value(&mut *current_path, Some(path.clone()), name).changed() {
                                    self.status_msg = "Script selected.".to_string();
                                }
                            }
                        });
                    
                    if ui.button("🔄").on_hover_ui(|ui| { ui.label("Refresh List"); }).clicked() {
                        self.refresh_scripts();
                    }
                });

                ui.add_space(10.0);

                ui.horizontal(|ui| {
                    if current_state == AppState::Playing {
                        ui.add_sized([120.0, 40.0], egui::Button::new("⏹ Stop Playback").fill(egui::Color32::from_rgb(0, 100, 0)));
                        ui.label(egui::RichText::new("Press ESC to Stop").strong().color(egui::Color32::GREEN));
                    } else {
                        ui.add_enabled_ui(current_state == AppState::Idle, |ui: &mut egui::Ui| {
                            if ui.add_sized([120.0, 40.0], egui::Button::new("▶ Play Script")).clicked() {
                                // Logic handled by listener, but we could trigger it here too if needed
                            }
                        });
                        ui.label(egui::RichText::new("Press F6 to Play").weak());
                    }
                });
            });

            ui.add_space(20.0);

            // Settings/Options area
            // ui.collapsing("Settings & Debug", |ui| {
            //     let mut debug = self.shared.show_debug.lock();
            //     ui.checkbox(&mut *debug, "Show Debug Logs in Console");
                
            //     ui.add_space(5.0);
            //     ui.label(egui::RichText::new("F9: Record | F6: Play | ESC: Stop").small());
            // });

            ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                ui.add_space(10.0);
                ui.label(egui::RichText::new("Supported: Ctrl/Shift/Alt, Mouse, Timing").small().weak());
            });
        });

        ctx.request_repaint();
    }
}
