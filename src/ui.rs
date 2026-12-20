use eframe::egui;

pub struct MyApp {
    display: String,
}

impl Default for MyApp {
    fn default() -> Self {
        Self {
            display: "World".to_owned(),
        }
    }
}

impl MyApp {
    pub fn new() -> Self {
        Self::default()
    }

    /// Draws all of the UI.
    fn draw(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Rust Calculator");

            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.display)
                        .font(egui::FontId::proportional(24.0))
                        .interactive(false),
                );
            });

        });
    }
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.draw(ctx);
    }
}
