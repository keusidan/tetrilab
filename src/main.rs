mod app;
mod assets;
mod fumen;
mod i18n;
mod model;
mod render;
mod ui;

use app::TetriLab;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("TetriLab")
            .with_inner_size([1580.0, 920.0])
            .with_min_inner_size([1180.0, 720.0]),
        ..Default::default()
    };

    eframe::run_native(
        "TetriLab",
        options,
        Box::new(|cc| Ok(Box::new(TetriLab::new(cc)))),
    )
}
