use crate::checklists;
use egui;
use eframe;

pub fn run_pc_app(checklists: Vec<checklists::Checklist>) {
    let _ = eframe::run_simple_native(
        "Simlpe checklists", 
        eframe::NativeOptions::default(), 
        move |ctx, _frame| {
            egui::SidePanel::left("Checklist list").show(ctx, |ui| {

            });
        });
}
