use crate::checklists;
use crate::settings;
use egui;
use eframe;

struct CurrentChecklist {
    step: usize,
    chk_id: usize,
    responses: Vec<Response>,
    previous: Option<Box<CurrentChecklist>>,
}
impl CurrentChecklist {
    fn from_checklist(chk_id: usize, chk_vec: &Vec<checklists::Checklist>) -> Self {
        let responses = chk_vec
            .get(chk_id)
            .unwrap()
            .commands.iter()
            .map(|_| Response::None)
            .collect();
        CurrentChecklist { step: 0, chk_id, responses, previous: None }
    }
}

enum Response {
    Check, // For checks
    Defer, // For checks
    Cond(usize), // For conditionals
    None, // For comments and not yet done
}

fn display_checklist(ui: &mut egui::Ui, clst: &checklists::Checklist) {
    egui::ScrollArea::vertical().show(ui, |ui| {
        for cmd in clst.commands.iter() {
            match cmd {
                checklists::Command::Comment { content } => { ui.label(content); },
                checklists::Command::Check { content, responses } => {
                    todo!();
                },
                checklists::Command::Box { content } => {
                    ui.group(|ui| {
                        ui.label(content);
                    });
                },
                checklists::Command::Conditional { condition, variants } => {

                },
                checklists::Command::Break => { ui.separator(); },
                checklists::Command::End => todo!(),
                 _ => panic!(),
            };
        }
    });
}

pub fn run_pc_app(settings: &mut settings::Settings) {
    let clst = checklists::get_all_checklists("./checklists/");

    let mut selected_checklist: Option<usize> = None;

    let _ = eframe::run_simple_native(
        "Simlpe checklists", 
        eframe::NativeOptions::default(), 
        move |ctx, _frame| {
            egui::SidePanel::left("Checklist list").show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for (idx, c) in clst.iter().enumerate() {
                        ui.horizontal(|ui| {
                            if ui.button(&c.path).clicked() {
                                println!("{} clicked!", c.path);
                                selected_checklist = Some(idx);
                            }
                            ui.label(c.tags.join(" "));
                        });
                    }
                });
            });
            egui::CentralPanel::default().show(ctx, |ui| {
                if let Some(chk_idx) = selected_checklist {
                    let chk = clst.get(chk_idx).unwrap();
                    display_checklist(ui, chk);
                }
            });
        });
}
