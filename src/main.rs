use eframe::egui::{self, Color32, Ui, Visuals};

fn main() -> eframe::Result<()> {

    let opts = eframe::NativeOptions::default();
    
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

       egui::CentralPanel::default()
           .frame(egui::Frame::NONE.fill(egui::Color32::from_rgb(255, 255, 255)))
           .show(ctx, |ui| {
           first_run(ui);
       });
   }
}

fn first_run(ui: &mut Ui) {
    // draw master key gen text box

}
