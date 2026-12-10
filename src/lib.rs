use crate::dataset_creators::{make_blobs, make_circles};
use eframe::egui;
use neurogas::Gng;

mod control_panel;
mod dataset_creators;
mod graph_render;

// =========================
// Graph data structures
// =========================

#[derive(Clone, Copy)]
struct Node {
    pos: egui::Pos2,
}

struct Edge {
    a: usize,
    b: usize,
}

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
    #[cfg(not(target_arch = "wasm32"))]
    rng_seed: u64,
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
                #[cfg(not(target_arch = "wasm32"))]
                rng_seed: 42,
            },
            dataset_points: Vec::new(),
            control_panel_state: ControlPanelState::Datasets,
            gng_initialized: false,
        }
    }

    fn run_gng(&mut self) {
        self.gng = Gng::new();
        if self.dataset_points.len() != 0 {
            #[cfg(not(target_arch = "wasm32"))]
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
                self.gng_params.rng_seed,
            );
            #[cfg(target_arch = "wasm32")]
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
            );

            self.gng.init_dataset_vec(&self.dataset_points);
            self.gng.fit();

            self.edges = self.gng.get_edges();
            self.nodes = self.gng.get_neurons();
        }
    }

    fn set_dataset_1(&mut self) {
        self.dataset_points = make_circles(2000, Some(0.001), 0.1, Some(42));
    }

    fn set_dataset_2(&mut self) {
        self.dataset_points = make_blobs(200, 2, 3, 1.0, Some(42));
    }

    fn init_step_gng(&mut self) {
        self.gng = Gng::new();
        self.last_file_loaded = "blobs.csv".to_string();

        #[cfg(not(target_arch = "wasm32"))]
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
            self.gng_params.rng_seed,
        );
        #[cfg(target_arch = "wasm32")]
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

    #[cfg(not(target_arch = "wasm32"))]
    fn load_dataset_file(&mut self) {
        use rfd::FileDialog;
        let file_handle = FileDialog::new()
            .add_filter("CSV Files", &["csv"])
            .add_filter("All Files", &["*"])
            .set_title("Select Dataset File")
            .pick_file();

        match file_handle {
            Some(path) => {
                let path_str = path.to_string_lossy().to_string();
                self.last_file_loaded = path_str.clone();
                self.load_dataset_points(&path_str);
            }
            None => {
                self.last_file_loaded = "No file selected".to_string();
            }
        }
    }

    // In WASM, we can't read from the filesystem directly
    // This is a placeholder that generates data instead
    fn load_dataset_points(&mut self, _filename: &str) {
        self.dataset_points.clear();
        // Generate some sample data for WASM
        self.dataset_points = make_circles(2000, Some(0.001), 0.1, Some(42));
    }
}

impl eframe::App for MyEguiApp {
   fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
    egui::Panel::left("control_panel")
        .show_inside(ui, |ui| {
            self.show_control_panel(ui);
        });

    egui::CentralPanel::default()
        .show_inside(ui, |ui| {
            ui.heading("Growing Neural Gas (Prototype)");

            // Correct allocation for painting area
            let available_size = ui.available_size();
            let (rect, response) = ui.allocate_exact_size(
                available_size,
                egui::Sense::hover()
            );

            // Fill background
            ui.painter()
                .rect_filled(rect, 0.0, egui::Color32::from_gray(20));

            self.draw_canvas(ui, rect);   // ← pass rect here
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

























//#[cfg(target_arch = "wasm32")]
//use wasm_bindgen::prelude::*;
//
//#[cfg(target_arch = "wasm32")]
//#[wasm_bindgen(start)]
//pub async fn start() -> Result<(), JsValue> {
//    // Better panic messages in the browser console
//    console_error_panic_hook::set_once();
//
//    let web_options = eframe::WebOptions::default();
//
//    eframe::WebRunner::new()
//        .start(
//            "the_canvas_id", // This should match your HTML canvas id
//            web_options,
//            Box::new(|cc| Ok(Box::new(MyEguiApp::new(cc)))),
//        )
//        .await?;
//
//    Ok(())
//}


//    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
//
//        // 2. Add a Side Panel for controls
//        egui::SidePanel::left("control_panel").show(ctx, |ui| {
//            ui.heading("Controls");
//            ui.separator();
//
//            // Button for "File Loading"
//            if ui.button("📁 Load File").clicked() {
//                // For now, we just update a label.
//                // Actual file picking in WASM requires an extra library (like rfd).
//                self.last_file_loaded = "example_data.json".to_owned();
//            }
//            ui.label(format!("Loaded: {}", self.last_file_loaded));
//
//            ui.add_space(20.0);
//
//            // Button for "Run Net"
//            if ui.button("🚀 Run Net").clicked() {
//                // Initialize GNG and set parameters directly
//                match self.initialize_gng() {
//                    Ok(_) => {
//                        self.last_file_loaded = "GNG initialized successfully".to_owned();
//                    }
//                    Err(e) => {
//                        self.last_file_loaded = format!("Error: {}", e);
//                    }
//                }
//            }
//
//            ui.add_space(20.0);
//
//            // Button to test GNG instance access
//            if ui.button("🔍 Test GNG Access").clicked() {
//                if let Some(ref gng) = self.gng {
//                    self.last_file_loaded = "GNG instance accessible".to_owned();
//                } else {
//                    self.last_file_loaded = "GNG not initialized".to_owned();
//                }
//            }
//
//            ui.add_space(20.0);
//
//            // Button for "Load Dataset" - simulated for WASM
//            if ui.button("📂 Load Dataset").clicked() {
//                if let Some(ref mut gng) = self.gng {
//                    // For WASM, we can't actually load files, but we can simulate the process
//                    self.last_file_loaded = "Dataset loading simulated".to_owned();
//                } else {
//                    self.last_file_loaded = "Initialize GNG first".to_owned();
//                }
//            }
//
//            // Button for "Fit Model" - simulated for WASM
//            if ui.button("🔧 Fit Model").clicked() {
//                if let Some(ref mut gng) = self.gng {
//                    // For WASM, we can't actually fit the model, but we can simulate it
//                    self.last_file_loaded = "Model fitting simulated".to_owned();
//                } else {
//                    self.last_file_loaded = "Initialize GNG first".to_owned();
//                }
//            }
//
//            ui.add_space(20.0);
//
//            // Slider for "Parameter Changing"
//            ui.label("Node Radius:");
//            ui.add(egui::Slider::new(&mut self.node_size, 2.0..=20.0));
//
//            if ui.button("Reset Graph").clicked() {
//                self.node_size = 6.0;
//                self.gng = None;
//                self.last_file_loaded = "None".to_owned();
//            }
//        });
//
//        // 3. The Central Panel remains for drawing
//        egui::CentralPanel::default().show(ctx, |ui| {
//            ui.heading("Growing Neural Gas (WASM)");
//
//            let (response, painter) =
//                ui.allocate_painter(ui.available_size(), egui::Sense::hover());
//
//            let rect = response.rect;
//            painter.rect_filled(rect, 0.0, egui::Color32::from_gray(20));
//
//            for edge in &self.edges {
//                let a = self.nodes[edge.a].pos + rect.min.to_vec2();
//                let b = self.nodes[edge.b].pos + rect.min.to_vec2();
//                painter.line_segment([a, b], egui::Stroke::new(2.0, egui::Color32::LIGHT_BLUE));
//            }
//
//            for node in &self.nodes {
//                let pos = node.pos + rect.min.to_vec2();
//                painter.circle_filled(
//                    pos,
//                    self.node_size, // Now using our state variable!
//                    egui::Color32::YELLOW,
//                );
//            }
//        });
//
//        ctx.request_repaint();
//    }
//}



//update
//
//        // 2. Add a Side Panel for controls
//        egui::SidePanel::left("control_panel").show(ctx, |ui| {
//            ui.heading("Controls");
//            ui.separator();
//
//            // Button for "File Loading"
//            if ui.button("📁 Load File").clicked() {
//                // For now, we just update a label.
//                // Actual file picking in WASM requires an extra library (like rfd).
//                self.last_file_loaded = "example_data.json".to_owned();
//            }
//            ui.label(format!("Loaded: {}", self.last_file_loaded));
//
//            ui.add_space(20.0);
//
//            // Button for "Run Net"
//            if ui.button("🚀 Run Net").clicked() {
//                // Initialize GNG and set parameters directly
//                match self.initialize_gng() {
//                    Ok(_) => {
//                        self.last_file_loaded = "GNG initialized successfully".to_owned();
//                    }
//                    Err(e) => {
//                        self.last_file_loaded = format!("Error: {}", e);
//                    }
//                }
//            }
//
//            ui.add_space(20.0);
//
//            // Button to test GNG instance access
//            if ui.button("🔍 Test GNG Access").clicked() {
//                if let Some(ref gng) = self.gng {
//                    self.last_file_loaded = "GNG instance accessible".to_owned();
//                } else {
//                    self.last_file_loaded = "GNG not initialized".to_owned();
//                }
//            }
//
//            ui.add_space(20.0);
//
//            // Button for "Load Dataset" - simulated for WASM
//            if ui.button("📂 Load Dataset").clicked() {
//                if let Some(ref mut gng) = self.gng {
//                    // For WASM, we can't actually load files, but we can simulate the process
//                    self.last_file_loaded = "Dataset loading simulated".to_owned();
//                } else {
//                    self.last_file_loaded = "Initialize GNG first".to_owned();
//                }
//            }
//
//            // Button for "Fit Model" - simulated for WASM
//            if ui.button("🔧 Fit Model").clicked() {
//                if let Some(ref mut gng) = self.gng {
//                    // For WASM, we can't actually fit the model, but we can simulate it
//                    self.last_file_loaded = "Model fitting simulated".to_owned();
//                } else {
//                    self.last_file_loaded = "Initialize GNG first".to_owned();
//                }
//            }
//
//            ui.add_space(20.0);
//
//            // Slider for "Parameter Changing"
//            ui.label("Node Radius:");
//            ui.add(egui::Slider::new(&mut self.node_size, 2.0..=20.0));
//
//            if ui.button("Reset Graph").clicked() {
//                self.node_size = 6.0;
//                self.gng = None;
//                self.last_file_loaded = "None".to_owned();
//            }
//        });
//
//        // 3. The Central Panel remains for drawing
//        egui::CentralPanel::default().show(ctx, |ui| {
//            ui.heading("Growing Neural Gas (WASM)");
//
//            let (response, painter) =
//                ui.allocate_painter(ui.available_size(), egui::Sense::hover());
//
//            let rect = response.rect;
//            painter.rect_filled(rect, 0.0, egui::Color32::from_gray(20));
//
//            for edge in &self.edges {
//                let a = self.nodes[edge.a].pos + rect.min.to_vec2();
//                let b = self.nodes[edge.b].pos + rect.min.to_vec2();
//                painter.line_segment([a, b], egui::Stroke::new(2.0, egui::Color32::LIGHT_BLUE));
//            }
//
//            for node in &self.nodes {
//                let pos = node.pos + rect.min.to_vec2();
//                painter.circle_filled(
//                    pos,
//                    self.node_size, // Now using our state variable!
//                    egui::Color32::YELLOW,
//                );
//            }
//        });
//
//        ctx.request_repaint();
//    }
//}
