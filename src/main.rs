use eframe::{egui::{self, Color32, Pos2, Rect, Stroke, StrokeKind, Ui}, epaint::RectShape};

fn main() -> eframe::Result<()> {
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1250.0, 900.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Trust Password Manager",
        opts,
        Box::new(|_cc| {
            Ok(Box::new(TrustApp))
        }),
    )
}

#[derive(Default)]
struct TrustApp; 

impl eframe::App for TrustApp {
   fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
       egui::TopBottomPanel::top("Trust")
           .min_height(50.0)
           .show(ctx, |_ui| {
       });
       egui::CentralPanel::default()
           
           .frame(egui::Frame::NONE.fill(egui::Color32::from_rgb(50, 50, 70)))
           .show(ctx, |ui| {
               first_run(ui);
        });
   }
}

// returns the text box widget
fn draw_password_box(ui: &mut Ui, msg: String) -> Option<()> {
    // Draw rect 
    let center = ui.max_rect().center();
    let rect_size = egui::vec2(700.0, 300.0);
    let rect = egui::Rect::from_center_size(center, rect_size);
    ui.painter().rect_filled(rect, 5.0, egui::Color32::DARK_GRAY);
    ui.painter().rect_stroke(rect, 5.0, Stroke::new(3.0, egui::Color32::WHITE), StrokeKind::Outside);

    // Place msg on top of rect
    ui.painter().text(
        rect.left_top() + egui::vec2(125.0, -10.0),
        egui::Align2::CENTER_BOTTOM,
        msg,
        egui::FontId::proportional(18.0),
        egui::Color32::LIGHT_GRAY,
    );

    // Enter password into this box


    // on top of password box
    //ui.add(egui::Label::new("Enter password:"));

    None
}

fn first_run(ui: &mut Ui) {
    let textbox = draw_password_box(ui, String::from("Create a new master password"));
}
