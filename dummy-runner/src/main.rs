#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use std::env;

struct RunnerArgs {
    title: String,
    start_hidden: bool,
}

fn parse_args() -> RunnerArgs {
    let args: Vec<String> = env::args().collect();
    let mut title = String::from("Dummy Game Runner");
    let mut start_hidden = false;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--title" => {
                if let Some(val) = args.get(i + 1) {
                    if !val.trim().is_empty() {
                        title = val.clone();
                    }
                    i += 2;
                    continue;
                }
            }
            "--tray" => {
                start_hidden = true;
            }
            _ => {}
        }
        i += 1;
    }

    RunnerArgs {
        title,
        start_hidden,
    }
}

fn main() -> eframe::Result {
    let parsed = parse_args();
    let window_title = parsed.title.clone();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([380.0, 200.0])
            .with_visible(!parsed.start_hidden),
        ..Default::default()
    };

    eframe::run_simple_native(&window_title, options, move |ctx, _frame| {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading(&parsed.title);
            ui.add_space(8.0);
            ui.label("Simulated game process running for Discord detection / RPC.");
            ui.add_space(16.0);
            if ui.button("Close Runner").clicked() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
    })
}