// control_panel.rs
use crate::ControlPanelState;
use crate::MyEguiApp;
use eframe::egui;

impl MyEguiApp {
    pub fn show_control_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading("Controls");
        ui.separator();

        // Top buttons to switch layout
        ui.horizontal(|ui| {
            if ui.button("📂 Datasets").clicked() {
                self.control_panel_state = ControlPanelState::Datasets;
            }
            if ui.button("🛠 Parameters").clicked() {
                self.control_panel_state = ControlPanelState::Parameters;
            }
            if ui.button("🚀 Run").clicked() {
                self.control_panel_state = ControlPanelState::Run;
            }
        });

        ui.add_space(10.0);

        // Render lower part based on state
        match self.control_panel_state {
            ControlPanelState::Parameters => {
                self.show_parameters(ui);
            }
            ControlPanelState::Run => {
                self.show_run_controls(ui);
            }
            ControlPanelState::Datasets => {
                self.show_dataset_controls(ui);
            }
        }

        ui.add_space(20.0);

        // Common reset button
      //  if ui.button("Reset Graph").clicked() {
      //      self.node_size = 6.0;
      //      self.last_file_loaded = "None".to_owned();
      //      self.dataset_points.clear();
      //  }
    }

    fn show_parameters(&mut self, ui: &mut egui::Ui) {
        ui.heading("GNG Parameters");
        ui.separator();

        ui.label("Input Width:");
        ui.add(egui::Slider::new(&mut self.gng_params.input_width, 1..=10).show_value(false));
        ui.label(self.gng_params.input_width.to_string());

        ui.label("Weight Range Min:");
        ui.add(
            egui::Slider::new(&mut self.gng_params.weight_rng_min, -2.0..=0.0)
                .show_value(false),
        );
        ui.label(format!("{:.2}", self.gng_params.weight_rng_min));

        ui.label("Weight Range Max:");
        ui.add(
            egui::Slider::new(&mut self.gng_params.weight_rng_max, 0.0..=2.0)
                .show_value(false),
        );
        ui.label(format!("{:.2}", self.gng_params.weight_rng_max));

        ui.label("Edge Removal Age:");
        ui.add(egui::Slider::new(&mut self.gng_params.edge_removal_age, 1..=100).show_value(false));
        ui.label(self.gng_params.edge_removal_age.to_string());

        ui.label("Neuron Creation Interval:");
        ui.add(
            egui::Slider::new(&mut self.gng_params.neuron_creation_interval, 1..=500)
                .show_value(false),
        );
        ui.label(self.gng_params.neuron_creation_interval.to_string());

        ui.label("Max Train Epochs:");
        ui.add(egui::Slider::new(&mut self.gng_params.max_epochs, 1..=1000).show_value(false));
        ui.label(self.gng_params.max_epochs.to_string());

        ui.label("Max Neurons:");
        ui.add(egui::Slider::new(&mut self.gng_params.max_neurons, 2..=200).show_value(false));
        ui.label(self.gng_params.max_neurons.to_string());

        ui.label("Target Error:");
        ui.add(
            egui::Slider::new(&mut self.gng_params.target_error, 0.0..=0.5)
                .show_value(false),
        );
        ui.label(format!("{:.3}", self.gng_params.target_error));

        ui.label("Epsilon W:");
        ui.add(egui::Slider::new(&mut self.gng_params.epsilon_w, 0.0..=1.0).show_value(false));
        ui.label(format!("{:.3}", self.gng_params.epsilon_w));

        ui.label("Epsilon N:");
        ui.add(egui::Slider::new(&mut self.gng_params.epsilon_n, 0.0..=0.1).show_value(false));
        ui.label(format!("{:.4}", self.gng_params.epsilon_n));

        ui.label("Alpha:");
        ui.add(egui::Slider::new(&mut self.gng_params.alpha, 0.0..=1.0).show_value(false));
        ui.label(format!("{:.2}", self.gng_params.alpha));

        ui.label("Beta:");
        ui.add(egui::Slider::new(&mut self.gng_params.beta, 0.0..=1.0).show_value(false));
        ui.label(format!("{:.3}", self.gng_params.beta));

        ui.add_space(20.0);

        ui.label("Node Radius:");
        ui.add(egui::Slider::new(&mut self.node_size, 2.0..=20.0));
    }

    fn show_run_controls(&mut self, ui: &mut egui::Ui) {
        ui.label("Run Controls:");
        if ui.button("🚀 Run Net").clicked() {
            self.run_gng();
        }

        if ui.button("🔍 Init GNG").clicked() {
            self.init_step_gng();
        }

        if ui.button("📂 Run Steps").clicked() {
            self.fit_step();
        }
    }

    fn show_dataset_controls(&mut self, ui: &mut egui::Ui) {
        ui.label("Dataset Controls:");
        #[cfg(not(target_arch = "wasm32"))]
        if ui.button("📁 Load Dataset File").clicked() {
            self.load_dataset_file();
        }
        if ui.button("🔍 Set Circle Dataset").clicked() {
            self.set_dataset_1();
        }
        if ui.button("🔍 Set Blob Dataset").clicked() {
            self.set_dataset_2();
        }
        #[cfg(not(target_arch = "wasm32"))]
        ui.label(format!("Loaded: {}", self.last_file_loaded));
    }
}
