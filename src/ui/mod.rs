use eframe::egui;

pub(super) struct VeyraMc;

impl eframe::App for VeyraMc {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("VeyraMC");
        });
    }
}
