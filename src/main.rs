use eframe::egui;

struct VeyraMc;

impl eframe::App for VeyraMc {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("VeyraMC");
        });
    }
}

fn main() -> eframe::Result {
    eframe::run_native(
        "VeyraMC",
        eframe::NativeOptions {
            renderer: eframe::Renderer::Glow,
            ..Default::default()
        },
        Box::new(|_| Ok(Box::new(VeyraMc))),
    )
}
