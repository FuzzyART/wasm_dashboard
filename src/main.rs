use eframe::egui;
use neurogas::Gng;

mod control_panel;
mod dataset_creators;
mod graph_render;

#[cfg(not(target_arch = "wasm32"))]
pub fn main() {
    let native_options = eframe::NativeOptions::default();
    let _ = eframe::run_native(
        "GNG Dashboard",
        native_options,
        Box::new(|cc| Ok(Box::new(crate::MyEguiApp::new(cc)))),
    );
}