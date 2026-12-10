mod ui;

fn main() -> eframe::Result {
    eframe::run_native(
        "VeyraMC",
        eframe::NativeOptions {
            renderer: eframe::Renderer::Glow,
            ..Default::default()
        },
        Box::new(|_| Ok(Box::new(ui::VeyraMc))),
    )
}
