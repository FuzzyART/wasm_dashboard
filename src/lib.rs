use crate::dataset_creators::{make_blobs, make_circles};
use eframe::egui;
use neurogas::Gng;

mod control_panel;
mod dataset_creators;
mod graph_render;

#[derive(Default, Debug, Clone, Copy, PartialEq)]
struct GngParams {
    input_width: usize,
    weight_rng_min: f64,
    weight_rng_max: f64,
    edge_removal_age: usize,
    neuron_creation_interval: usize,
    max_epochs: usize,
    max_neurons: usize,
    target_error: f64,
    epsilon_w: f64,
    epsilon_n: f64,
    alpha: f64,
    beta: f64,
    seed: u64,
}

#[derive(Default, Debug, Clone, Copy, PartialEq)]
pub enum ControlPanelState {
    #[default]
    Parameters,
    Run,
    Datasets,
}

// =========================
// egui application
// =========================
#[derive(Default)]
pub struct MyEguiApp {
    nodes: Vec<(usize, Vec<f64>)>,
    edges: Vec<(usize, usize)>,
    node_size: f32,
    last_file_loaded: String,
    gng: Gng,
    gng_params: GngParams,
    dataset_points: Vec<f64>,
    control_panel_state: ControlPanelState,
    gng_initialized: bool,
}

impl MyEguiApp {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            gng: Gng::default(),
            last_file_loaded: "circles.csv".to_string(),
            node_size: 4.0,
            nodes: Vec::new(),
            edges: Vec::new(),
            gng_params: GngParams {
                input_width: 2,
                weight_rng_min: -1.0,
                weight_rng_max: 1.0,
                edge_removal_age: 10,
                neuron_creation_interval: 100,
                max_epochs: 30,
                max_neurons: 30,
                target_error: 0.096,
                epsilon_w: 0.1,
                epsilon_n: 0.006,
                alpha: 0.5,
                beta: 0.995,
                seed: 123,
            },
            dataset_points: Vec::new(),
            control_panel_state: ControlPanelState::Datasets,
            gng_initialized: false,
        }
    }

    fn run_gng(&mut self) {
        self.gng = Gng::new();
        if self.dataset_points.len() != 0 {
            self.gng.set_parameters(
                self.gng_params.input_width,
                self.gng_params.weight_rng_min,
                self.gng_params.weight_rng_max,
                self.gng_params.edge_removal_age,
                self.gng_params.neuron_creation_interval,
                self.gng_params.max_epochs,
                self.gng_params.max_neurons,
                self.gng_params.target_error,
                self.gng_params.epsilon_w,
                self.gng_params.epsilon_n,
                self.gng_params.alpha,
                self.gng_params.beta,
                self.gng_params.seed,
            );

            self.gng.init_dataset_vec(&self.dataset_points);
            self.gng.fit();

            self.edges = self.gng.get_edges();
            self.nodes = self.gng.get_neurons();
        }
    }

    fn set_dataset_1(&mut self) {
        self.dataset_points = make_circles(2000, Some(0.001), 0.1);
    }

    fn set_dataset_2(&mut self) {
        self.dataset_points = make_blobs(200, 2, 3, 1.0, Some(42));
    }

    fn init_step_gng(&mut self) {
        self.gng = Gng::new();
        self.last_file_loaded = "blobs.csv".to_string();

        self.gng.set_parameters(
            self.gng_params.input_width,
            self.gng_params.weight_rng_min,
            self.gng_params.weight_rng_max,
            self.gng_params.edge_removal_age,
            self.gng_params.neuron_creation_interval,
            self.gng_params.max_epochs,
            self.gng_params.max_neurons,
            self.gng_params.target_error,
            self.gng_params.epsilon_w,
            self.gng_params.epsilon_n,
            self.gng_params.alpha,
            self.gng_params.beta,
            self.gng_params.seed,
        );
        self.gng.init_step();
    }

    fn fit_step(&mut self) {
        if self.dataset_points.len() != 0 {
            if !self.gng_initialized {
                self.init_step_gng();
                self.gng_initialized = true;
            }
            self.gng.init_dataset_vec(&self.dataset_points);
            self.gng.fit_step();

            self.edges = self.gng.get_edges();
            self.nodes = self.gng.get_neurons();
        }
    }
    //--------------------------------------------------------------------------------------------------
    #[cfg(not(target_arch = "wasm32"))]
    fn _load_dataset_file(&mut self) {
        let file_handle = FileDialog::new()
            .add_filter("CSV Files", &["csv"])
            .add_filter("All Files", &["*"])
            .set_title("Select Dataset File")
            .pick_file();

        match file_handle {
            Some(path) => {
                let path_str = path.to_string_lossy().to_string();
                self.last_file_loaded = path_str.clone();
                self._load_dataset_points(&path_str);
            }
            None => {
                self.last_file_loaded = "No file selected".to_string();
            }
        }
    }

    #[cfg(target_arch = "wasm32")]
    // WASM version of file loading using egui's file dialog
    fn _load_dataset_file(&mut self) {
        // In WASM, we can't use rfd::FileDialog directly
        // Instead, we'll use a simpler approach for demo purposes
        // You might want to implement a proper file upload mechanism
        self.dataset_points.clear();
        //self.dataset_points = make_circles(2000, Some(0.001), 0.1, Some(42));
        self.dataset_points = make_circles(2000, Some(0.001), 0.1);
    }

    //--------------------------------------------------------------------------------------------------
    #[cfg(not(target_arch = "wasm32"))]
    fn _load_dataset_points(&mut self, filename: &str) {
        self.dataset_points.clear();

        if let Ok(contents) = std::fs::read_to_string(filename) {
            for line in contents.lines() {
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }

                let parts: Vec<&str> = line.split(',').collect();
                if parts.len() >= 2 {
                    if let (Ok(x), Ok(y)) = (parts[0].parse::<f64>(), parts[1].parse::<f64>()) {
                        self.dataset_points.push(x);
                        self.dataset_points.push(y);
                    }
                }
            }
        }
    }

    #[cfg(target_arch = "wasm32")]
    // In WASM, we can't read from the filesystem directly
    // This is a placeholder that generates data instead
    fn _load_dataset_points(&mut self, _filename: &str) {
        self.dataset_points.clear();
        // Generate some sample data for WASM
        //        self.dataset_points = make_circles(2000, Some(0.001), 0.1, Some(42));
        self.dataset_points = make_circles(2000, Some(0.001), 0.1);
    }
    //--------------------------------------------------------------------------------------------------
}

impl eframe::App for MyEguiApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::left("control_panel").show(ui, |ui| {
            self.show_control_panel(ui);
        });

        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Growing Neural Gas (Prototype)");

            // Correct allocation for painting area
            let available_size = ui.available_size();
            let (rect, _response) = ui.allocate_exact_size(available_size, egui::Sense::hover());

            // Fill background
            ui.painter()
                .rect_filled(rect, 0.0, egui::Color32::from_gray(20));

            self.draw_canvas(ui, rect); // ← pass rect here
        });
    }
}

// =========================
// WASM entry point
// =========================

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;

#[wasm_bindgen(start)]
pub async fn start() -> Result<(), JsValue> {
    // Better panic messages in the browser console
    console_error_panic_hook::set_once();

    let window = web_sys::window().expect("no global `window` exists");
    let document = window.document().expect("should have a document");

    let canvas = document
        .get_element_by_id("the_canvas_id")
        .expect("canvas element not found")
        .dyn_into::<HtmlCanvasElement>()
        .expect("element is not a canvas");

    let web_options = eframe::WebOptions::default();

    eframe::WebRunner::new()
        .start(
            canvas,
            web_options,
            Box::new(|cc| Ok(Box::new(MyEguiApp::new(cc)))),
        )
        .await?;

    Ok(())
}
