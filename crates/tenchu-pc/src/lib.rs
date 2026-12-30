#[cfg(target_os = "android")]
mod android;
mod app_icon;
mod audio;
mod campaign;
mod campaign_saves;
#[cfg(not(target_arch = "wasm32"))]
mod capture;
mod controls;
#[cfg(not(target_arch = "wasm32"))]
mod darkness;
mod debug;
mod demo;
mod diagnostics;
#[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
mod dialog;
#[cfg(not(target_arch = "wasm32"))]
mod disc_storage;
mod enemy_executions;
mod enemy_replacements;
mod fonts;
mod frontend;
#[cfg(not(target_arch = "wasm32"))]
pub mod kurenai;
mod level_editor;
mod lighting;
mod navigation;
mod netplay;
mod online;
mod performance;
mod randomizer;
mod recording;
mod render_effects;
mod render_mesh;
mod renderer;
#[cfg(not(target_arch = "wasm32"))]
mod retail;
mod rewind;
mod sandbox;
mod savestate;
mod session;
mod settings;
mod sheathing;
mod source;
#[cfg(not(target_arch = "wasm32"))]
mod startup;
mod storage;
mod tenchu1;
mod tenchu2;
mod touch;
mod trial;
mod ui;
#[cfg(not(target_arch = "wasm32"))]
mod video;
mod visuals;
mod walking;
mod window;

#[cfg(not(target_arch = "wasm32"))]
pub mod cli;
#[cfg(target_arch = "wasm32")]
mod web;

mod web_assets;
#[cfg(not(target_arch = "wasm32"))]
mod web_export;
