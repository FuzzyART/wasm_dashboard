// graph_renderer.rs
use crate::common_api::MyEguiApp;
use eframe::egui; // This assumes your main app is in the same crate

impl MyEguiApp {
    pub fn calc_params(
        &self,
        rect: egui::Rect,
    ) -> (f32, f32, f32, f32, f32, f32, f32, f32, f32, f32) {
        if self.nodes.is_empty() && self.dataset_points.is_empty() {
            return (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0);
        }

        // Find bounds
        let (min_x, max_x, min_y, max_y) = if self.nodes.is_empty() {
            (
                self.dataset_points
                    .iter()
                    .step_by(2)
                    .copied()
                    .fold(f64::MAX, f64::min) as f32,
                self.dataset_points
                    .iter()
                    .step_by(2)
                    .copied()
                    .fold(f64::MIN, f64::max) as f32,
                self.dataset_points
                    .iter()
                    .skip(1)
                    .step_by(2)
                    .copied()
                    .fold(f64::MAX, f64::min) as f32,
                self.dataset_points
                    .iter()
                    .skip(1)
                    .step_by(2)
                    .copied()
                    .fold(f64::MIN, f64::max) as f32,
            )
        } else {
            (
                self.nodes.iter().map(|n| n.1[0]).fold(f64::MAX, f64::min) as f32,
                self.nodes.iter().map(|n| n.1[0]).fold(f64::MIN, f64::max) as f32,
                self.nodes.iter().map(|n| n.1[1]).fold(f64::MAX, f64::min) as f32,
                self.nodes.iter().map(|n| n.1[1]).fold(f64::MIN, f64::max) as f32,
            )
        };

        // Use user-defined boundaries if available
        let boundary_min_x = self.gng_params.weight_rng_min as f32;
        let boundary_max_x = self.gng_params.weight_rng_max as f32;
        let boundary_min_y = self.gng_params.weight_rng_min as f32;
        let boundary_max_y = self.gng_params.weight_rng_max as f32;

        // Adjust min/max based on data or boundaries
        let display_min_x = min_x.min(boundary_min_x);
        let display_max_x = max_x.max(boundary_max_x);
        let display_min_y = min_y.min(boundary_min_y);
        let display_max_y = max_y.max(boundary_max_y);

        let range_x = (display_max_x - display_min_x).max(1.0);
        let range_y = (display_max_y - display_min_y).max(1.0);

        // Scale to fit within canvas with padding
        let scale_x = (rect.width() as f32) / (range_x * 1.2);
        let scale_y = (rect.height() as f32) / (range_y * 1.2);
        let scale = scale_x.min(scale_y) * 0.8;

        // Calculate the offset to center the graph properly
        let center_x = (display_min_x + display_max_x) / 2.0;
        let center_y = (display_min_y + display_max_y) / 2.0;

        // Calculate offset correctly - this is the key fix
        let offset_x = rect.center().x - (center_x - display_min_x) * scale;
        let offset_y = rect.center().y - (center_y - display_min_y) * scale;

        (
            display_min_x,
            display_max_x,
            display_min_y,
            display_max_y,
            scale,
            offset_x,
            offset_y,
            range_x,
            range_y,
            center_x,
        )
    }

    pub fn draw_graph_elements(
        &mut self,
        ui: &mut egui::Ui,
        rect: egui::Rect,
        display_min_x: f32,
        _display_max_x: f32,
        display_min_y: f32,
        _display_max_y: f32,
        scale: f32,
        offset_x: f32,
        offset_y: f32,
    ) {
        if self.nodes.is_empty() && self.dataset_points.is_empty() {
            return;
        }

        if !self.nodes.is_empty() && !self.edges.is_empty() {
            // Create a mapping from neuron ID to array index for quick lookup
            let mut id_to_index = std::collections::HashMap::new();
            for (index, (id, _)) in self.nodes.iter().enumerate() {
                id_to_index.insert(*id, index);
            }

            // Draw edges
            for edge in &self.edges {
                if let (Some(start_index), Some(end_index)) =
                    (id_to_index.get(&edge.0), id_to_index.get(&edge.1))
                {
                    let a = egui::pos2(
                        self.nodes[*start_index].1[0] as f32,
                        self.nodes[*start_index].1[1] as f32,
                    );
                    let b = egui::pos2(
                        self.nodes[*end_index].1[0] as f32,
                        self.nodes[*end_index].1[1] as f32,
                    );

                    // Transform coordinates with proper Y flipping for egui
                    let a_scaled = egui::pos2(
                        (a.x - display_min_x) * scale + offset_x,
                        rect.height() - ((a.y - display_min_y) * scale + offset_y),
                    );
                    let b_scaled = egui::pos2(
                        (b.x - display_min_x) * scale + offset_x,
                        rect.height() - ((b.y - display_min_y) * scale + offset_y),
                    );

                    ui.painter().line_segment(
                        [a_scaled, b_scaled],
                        egui::Stroke::new(1.5, egui::Color32::GREEN),
                    );
                }
            }
        }

        // Draw nodes
        for node in &self.nodes {
            let pos = egui::pos2(node.1[0] as f32, node.1[1] as f32);

            // Transform coordinates with proper Y flipping for egui
            let pos_scaled = egui::pos2(
                (pos.x - display_min_x) * scale + offset_x,
                rect.height() - ((pos.y - display_min_y) * scale + offset_y),
            );

            ui.painter()
                .circle_filled(pos_scaled, self.node_size, egui::Color32::RED);
        }

        // Draw dataset points
        if !self.dataset_points.is_empty() {
            for i in (0..self.dataset_points.len()).step_by(2) {
                let x = self.dataset_points[i];
                let y = self.dataset_points[i + 1];
                let pos = egui::pos2(x as f32, y as f32);

                // Transform coordinates with proper Y flipping for egui
                let pos_scaled = egui::pos2(
                    (pos.x - display_min_x) * scale + offset_x,
                    rect.height() - ((pos.y - display_min_y) * scale + offset_y),
                );

                // Draw dataset points as small blue circles
                ui.painter()
                    .circle_filled(pos_scaled, 2.0, egui::Color32::BLUE);
            }
        }
    }

    pub fn draw_canvas(&mut self, ui: &mut egui::Ui, rect: egui::Rect) {
        // Calculate all parameters
        let (
            display_min_x,
            display_max_x,
            display_min_y,
            display_max_y,
            scale,
            offset_x,
            offset_y,
            _range_x,
            _range_y,
            _center_x,
        ) = self.calc_params(rect);

        // Draw all graph elements
        self.draw_graph_elements(
            ui,
            rect,
            display_min_x,
            display_max_x,
            display_min_y,
            display_max_y,
            scale,
            offset_x,
            offset_y,
        );
    }
}
