use crate::checklists;
use crate::settings;
use egui;
use eframe;

struct CurrentChecklist {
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
        CurrentChecklist {  chk_id, responses, previous: None }
    }
}

enum Response {
    Check, // For checks
    Defer, // For checks
    Cond(usize, Vec<Response>), // For conditionals
    None, // For comments and not yet done
}

fn display_checklist(ui: &mut egui::Ui, clst: &Vec<checklists::Command>, responses: &mut Vec<Response>, special_coloring: Option<egui::Color32>) {
    for (cmd, resp) in clst.iter().zip(responses) {
        match cmd {
            checklists::Command::Comment { content } => { 
                let content = egui::RichText::new(content).color({
                    if let Some(c) = special_coloring { c }
                    else { egui::Color32::WHITE }
                });
                ui.label(content);
                println!("LINKS NOT IMPLEMENTED");
            },
            checklists::Command::Check { content, responses } => {
                ui.horizontal(|ui| {
                    let content = egui::RichText::new(content).color(
                        if let Some(c) = special_coloring { c }
                        else { 
                        match resp {
                            Response::Check => egui::Color32::GREEN,
                            Response::Defer => egui::Color32::YELLOW,
                            _ => egui::Color32::WHITE,
                        }
                    });
                    ui.label(content);
                    ui.horizontal(|ui| {
                        if let Some(txt) = &responses.0 {
                            if ui.button(egui::RichText::new(txt).color(egui::Color32::GREEN)).clicked() {
                                if let Response::Check = *resp { *resp = Response::None; }
                                else { *resp = Response::Check; }
                            }
                        }
                        if let Some(txt) = &responses.1 {
                            if ui.button(egui::RichText::new(txt).color(egui::Color32::YELLOW)).clicked() {
                                if let Response::Defer = *resp { *resp = Response::None; }
                                else { *resp = Response::Defer; }
                            }
                        }
                    });
                });
            },
            checklists::Command::Box { content } => {
                let content = egui::RichText::new(content).color({
                    match special_coloring {
                        Some(c) => c,
                        None => egui::Color32::WHITE,
                    }
                });
                ui.group(|ui| {
                    ui.label(content);
                });
            },
            checklists::Command::Conditional { condition, variants } => {
                if let Response::None = *resp { 
                    let condition = egui::RichText::new(condition).color(match special_coloring {
                        Some(c) => c,
                        None => egui::Color32::WHITE,
                    });
                    ui.label(condition); 
                }
                else {
                    ui.label(egui::RichText::new(condition).color(
                        match special_coloring {
                            Some(c) => c,
                            None => egui::Color32::GREEN,
                        })
                    ); 
                }
                for (idx, (i, subcom)) in variants.iter().enumerate() {// Choice display
                    let col = {
                        if let Response::Cond(val, _) = *resp {
                            if let Some(c) = special_coloring { egui::RichText::new(i).color(c) }
                            else if val == idx { egui::RichText::new(i).color(egui::Color32::GREEN) }
                            else { egui::RichText::new(i).color(egui::Color32::DARK_GRAY) }
                        }
                        else { egui::RichText::new(i) }
                    };
                    if ui.button(col).clicked() {
                        if let Response::Cond(a, _) = *resp {
                            if a == idx { *resp = Response::None; }
                            else { *resp = Response::Cond(idx, subcom.iter().map(|_| Response::None).collect()); }
                        }
                        else { *resp = Response::Cond(idx, subcom.iter().map(|_| Response::None).collect()); }
                    }
                }
                for (idx, (i, subcommands)) in variants.iter().enumerate() { // Subcommands
                    let col = {
                        if let Response::Cond(i, _) = *resp {
                            if i == idx { egui::Color32::GREEN }
                            else { egui::Color32::DARK_GRAY }
                        }
                        else { egui::Color32::WHITE }
                    };
                    ui.label(egui::RichText::new(i).color(col));
                    if let Response::Cond(ridx, ref mut responses) = *resp {
                        let col = if idx == ridx { None } else { Some(egui::Color32::DARK_GRAY) };
                        ui.group(|ui| {
                            display_checklist(ui, subcommands, responses, col);
                        });
                    }
                    //todo!(); // Display when none selected
                }
            },
            checklists::Command::Break => { ui.separator(); },
            checklists::Command::End => {},
            _ => panic!(),
        };
    }
}

pub fn run_pc_app(settings: &mut settings::Settings) {
    let clst = checklists::get_all_checklists("./checklists/");

    let mut current_checklist: Option<CurrentChecklist> = None;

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
                                current_checklist = Some(CurrentChecklist::from_checklist(idx, &clst));
                            }
                            ui.label(c.tags.join(" "));
                        });
                    }
                });
            });
            egui::CentralPanel::default().show(ctx, |ui| {
                if let Some(ref mut chk_data) = &mut current_checklist {
                    let chk_idx = chk_data.chk_id;
                    let chk = clst.get(chk_idx).unwrap();
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        display_checklist(ui, &chk.commands, &mut chk_data.responses, None);
                    });
                }
            });
        });
}
