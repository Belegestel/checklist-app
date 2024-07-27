use crate::checklists;
use crate::settings;
use egui;
use eframe;

pub fn run_pc_app(settings: &mut settings::Settings) {
    let clst = checklists::get_all_checklists("./checklists/");

    let mut selected_checklist: Option<&checklists::Checklist> = None;

    let _ = eframe::run_simple_native(
        "Simlpe checklists", 
        eframe::NativeOptions::default(), 
        move |ctx, _frame| {
            egui::SidePanel::left("Checklist list").show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for (idx, c) in clst.iter().enumerate() {
                        if ui.button(&c.path).clicked() {
                            println!("{} clicked!", c.path);
                            selected_checklist = Some(&c);
                        }
                    }
                });
            });
            egui::CentralPanel::default().show(ctx, |ui| {
                if let Some(chk) = selected_checklist {

                }
            });
        });
}
