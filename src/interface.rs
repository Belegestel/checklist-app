use crate::checklists;
use crate::settings;
use egui;
use eframe;
use evalexpr;
use itertools::Itertools;
use std::{ rc::Rc, cell::RefCell };
use std::collections::HashMap;

struct CurrentChecklist {
    chk_id: usize,
    name: String,
    responses: Vec<Response>,
    variables: HashMap<String, UserVariable>,
}
impl CurrentChecklist {
    fn from_checklist(chk_id: usize, chk_vec: &Vec<checklists::Checklist>) -> Self {
        let responses = chk_vec
            .get(chk_id)
            .unwrap()
            .commands.iter()
            .map(|_| Response::None)
            .collect();
        let name = chk_vec
            .get(chk_id)
            .unwrap()
            .path.split("/")
            .collect::<Vec<_>>()
            .last()
            .unwrap()
            .to_string();
        CurrentChecklist {  chk_id, name, responses, variables: HashMap::new() }
    }
}

enum UserVariable {
    SInt(i32),
    UInt(u32),
    Float(f32),
    String(String),
}

enum Response {
    Check, // For checks
    Defer, // For checks
    Cond(usize, Vec<Response>), // For conditionals
    None, // For comments and not yet done
}

enum ChecklistAction {
    Nothing,
    Pop(usize),
    Prepend(usize),
}

fn insert_variables_into_text(text: &str, user_variables: &HashMap<String, UserVariable>) -> String {
    let mut text = text.to_string();

    // Free variables in text
    for (key, value) in user_variables.iter() {
        let new_replace = match value {
            UserVariable::String(v) => v.to_string(),
            UserVariable::UInt(v) => v.to_string(),
            UserVariable::SInt(v) => v.to_string(),
            UserVariable::Float(v) => v.to_string(),
        };
        text = text.replace(&format!("@{}", key), &new_replace);
    }

    // Parsing expressions
    let expr_start: Vec<usize> = text.match_indices("@[").map(|x| x.0).collect();
    let expr_end: Vec<usize> = text.match_indices("]@").map(|x| x.0).collect();
    for (start_idx, end_idx) in expr_start.iter().zip(expr_end.iter()) {
        let expr_value = evalexpr::eval(&text[*start_idx + 2 .. *end_idx]);
        // text.replace_range
    }
    while let (Some(start_idx), Some(end_idx)) = (
        text.match_indices("@[").map(|x| x.0).next(),
        text.match_indices("]@").map(|x| x.0).next()
    ) {
        let expr_value = evalexpr::eval(&text[start_idx + 2 .. end_idx]).unwrap();
        text.replace_range(start_idx..end_idx + 2, &format!("{:.2}", &expr_value));
    }
    text
}

fn parse_text(ui: &mut egui::Ui, text: &str, checklist_name_map: &HashMap<String, usize>, enabled: bool) -> ChecklistAction {
    // Everything from outisde of indices into labels. Everything within the brackets into
    // hyperlinks with proper names and correct `ChecklistAction`s
    // Checklists in a vector have their paths encoded, so choosing the right one shouldn't be much
    // of a problem. It'd be best if we'd get a hashmap name -> index. It could be precomputed
    // before the main loop, as file changes during execution are not allowed.
    // Sources:
    // https://github.com/emilk/egui/discussions/1495
    // ui.link at
    // https://github.com/emilk/egui/blob/master/crates/egui_demo_lib/src/demo/widget_gallery.rs
    let opening: Vec<usize> = text.match_indices("[[").map(|x| x.0).collect();
    let closing: Vec<usize> = text.match_indices("]]").map(|x| x.0).collect();
    let label_color = if enabled { egui::Color32::WHITE } else { egui::Color32::DARK_GRAY };
    let link_color = if enabled { egui::Color32::LIGHT_BLUE } else { egui::Color32::DARK_GRAY };
    let mut res = ChecklistAction::Nothing;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let mut previous_end = 0;
        for (start, end) in opening.iter().zip(closing.iter()) {
            ui.label(egui::RichText::new(&text[previous_end..*start]).color(label_color));
            let mut path = text[*start + 2 .. *end].to_owned();
            if !path.starts_with("./") { path.insert_str(0, "./"); }
            if let Some(idx) = checklist_name_map.get(&path) {
                if enabled {
                    if ui.link(egui::RichText::new(path).color(link_color)).clicked() {
                        res = ChecklistAction::Prepend(*idx);
                    }
                }
                else {
                    ui.add_enabled(false, egui::Link::new(egui::RichText::new(path).color(link_color)));
                }
            }
            else {
                ui.label(egui::RichText::new(&text[*start..*end + 2]).color(label_color));
            }
            previous_end = end + 2;
        }
        if previous_end < text.len() { 
            ui.label(egui::RichText::new(&text[previous_end..text.len()]).color(label_color));
        }
    });
    res
}

fn display_checklist(ui: &mut egui::Ui, clst: &Vec<checklists::Command>, responses: &mut Vec<Response>, mut enabled: bool, clst_vec: &Rc<RefCell<Vec<CurrentChecklist>>>, clst_name_map: &HashMap<String, usize>, incomplete_tasks_no: &mut usize, deferred_tasks_no: &mut usize, complete_tasks_no: &mut usize, user_variables: &mut HashMap<String, UserVariable>) -> ChecklistAction {
    while responses.len() < clst.len() { responses.push(Response::None); }
    for (cmd, resp) in clst.iter().zip(responses) {
        match cmd {
            checklists::Command::Comment { content } => { 
                let with_vars = insert_variables_into_text(content, user_variables);
                let res = parse_text(ui, &with_vars, clst_name_map, enabled);
                if let ChecklistAction::Nothing = res {}
                else { return res }
            },
            checklists::Command::Check { content, responses } => {
                let content = insert_variables_into_text(content, user_variables);
                ui.horizontal(|ui| {
                    let content = egui::RichText::new(content).color(
                        if !enabled { egui::Color32::DARK_GRAY }
                        else { 
                            match resp {
                                Response::Check => egui::Color32::GREEN,
                                Response::Defer => egui::Color32::YELLOW,
                                _ => egui::Color32::WHITE,
                            }
                    });
                    if enabled {
                        match resp {
                            Response::Defer => *deferred_tasks_no += 1,
                            Response::None => *incomplete_tasks_no += 1,
                            Response::Check => *complete_tasks_no += 1,
                            _ => {}
                        };
                    }
                    ui.label(content);
                    ui.horizontal(|ui| {
                        if let Some(txt) = &responses.0 {
                            if enabled {
                                if ui.button(egui::RichText::new(txt).color(egui::Color32::GREEN)).clicked() {
                                    if let Response::Check = *resp { *resp = Response::None; }
                                    else { *resp = Response::Check; }
                                }
                            }
                            else {
                                ui.add_enabled(false, egui::Button::new(egui::RichText::new(txt).color(egui::Color32::DARK_GRAY)));
                            }
                        }
                        if let Some(txt) = &responses.1 {
                            if enabled {
                                if ui.button(egui::RichText::new(txt).color(egui::Color32::YELLOW)).clicked() {
                                    if let Response::Defer = *resp { *resp = Response::None; }
                                    else { *resp = Response::Defer; }
                                }
                            }
                            else {
                                ui.add_enabled(false, egui::Button::new(egui::RichText::new(txt).color(egui::Color32::DARK_GRAY)));
                            }
                        }
                    });
                });
            },
            checklists::Command::Box { content } => {
                let content = insert_variables_into_text(content, user_variables);
                let mut res = ChecklistAction::Nothing;
                ui.group(|ui| {
                    res = parse_text(ui, &content, clst_name_map, enabled);
                });
                if let ChecklistAction::Nothing = res {}
                else { return res }
            },
            checklists::Command::Conditional { condition, variants } => {
                let condition = insert_variables_into_text(condition, user_variables);
                if enabled {
                    if let Response::None = *resp { *incomplete_tasks_no += 1; }
                    else { *complete_tasks_no += 1 }
                }
                if let Response::None = *resp { 
                    let condition = egui::RichText::new(condition).color(
                        if enabled { egui::Color32::WHITE }
                        else { egui::Color32::DARK_GRAY }
                    );
                    ui.label(condition); 
                }
                else {
                    ui.label(egui::RichText::new(condition).color(
                            if enabled { egui::Color32::WHITE }
                            else { egui::Color32::DARK_GRAY }
                        )
                    ); 
                }
                ui.vertical(|ui| {
                    for chunk in &variants.iter().enumerate().chunks(3) {
                        ui.horizontal(|ui| {
                            for (idx, (i, subcom)) in chunk {// Choice display
                                let i = insert_variables_into_text(i, user_variables);
                                let col = {
                                    if let Response::Cond(val, _) = *resp {
                                        if !enabled || val != idx { egui::RichText::new(i).color(egui::Color32::DARK_GRAY) }
                                        else { egui::RichText::new(i).color(egui::Color32::GREEN) }
                                    }
                                    else { egui::RichText::new(i) }
                                };
                                if enabled {
                                        if ui.button(col).clicked() {
                                            if let Response::Cond(a, _) = *resp {
                                                if a == idx { *resp = Response::None; }
                                                else { *resp = Response::Cond(idx, subcom.iter().map(|_| Response::None).collect()); }
                                            }
                                            else { *resp = Response::Cond(idx, subcom.iter().map(|_| Response::None).collect()); }
                                        }
                                }
                                else {
                                    ui.add_enabled(false, egui::Button::new(col));
                                }
                            }
                        });
                    }
                });
                let mut ret_val = ChecklistAction::Nothing;
                ui.group(|ui| {
                    for (idx, (i, subcommands)) in variants.iter().enumerate() { // Subcommands
                        let display_i = insert_variables_into_text(i, user_variables);
                        let col = if enabled {
                            if let Response::Cond(i, _) = *resp {
                                if i == idx { egui::Color32::GREEN }
                                else { egui::Color32::DARK_GRAY }
                            }
                            else { egui::Color32::WHITE }
                        } else { egui::Color32::DARK_GRAY };
                        ui.label(egui::RichText::new(display_i).color(col));
                        if let Response::Cond(ridx, ref mut responses) = *resp {
                            ui.group(|ui| {
                                let val = display_checklist(ui, subcommands, responses, idx == ridx && enabled, clst_vec, clst_name_map, incomplete_tasks_no, deferred_tasks_no, complete_tasks_no, user_variables);
                                if let ChecklistAction::Nothing = val {}
                                else { ret_val = val; }
                            });
                        }
                        else {
                            ui.group(|ui| {
                                // Responses useless, creating dummy vec
                                let val = display_checklist(ui, subcommands, &mut vec![], false, clst_vec, clst_name_map, incomplete_tasks_no, deferred_tasks_no, complete_tasks_no, user_variables); 
                                if let ChecklistAction::Nothing = val {}
                                else { ret_val = val; }
                            });
                        }
                    }
                });
                if let ChecklistAction::Nothing = ret_val {}
                else { return ret_val; }
            },
            checklists::Command::Break => { ui.separator(); },
            checklists::Command::End => {
                let txt = egui::RichText::new("End of checklist").heading();
                if enabled {
                    let is_checklist_finished = *incomplete_tasks_no == 0 && *deferred_tasks_no == 0;
                    let color = if is_checklist_finished {
                        egui::Color32::WHITE
                    }
                    else {
                        egui::Color32::YELLOW
                    };
                    let btn = egui::Button::new(txt.color(color));
                    let btn = ui.add_enabled(
                        is_checklist_finished,
                        btn
                    );
                    if btn.clicked() && is_checklist_finished {
                        return ChecklistAction::Pop(0);
                    }
                    if !is_checklist_finished {
                        if *incomplete_tasks_no == 0 {
                            ui.label(format!("Deferred: {}", *deferred_tasks_no));
                        }
                        else if *deferred_tasks_no == 0 {
                            ui.label(format!("Incomplete: {}", *incomplete_tasks_no));
                        }
                        else {
                            ui.label(format!("Incomplete: {}, deferred: {}", *incomplete_tasks_no, *deferred_tasks_no));
                        }
                    }
                    enabled = false;
                }
                else {
                    ui.add_enabled(false, egui::Button::new(txt));
                }
            },
            checklists::Command::ProgressCheck => {
                if !enabled {
                    ui.label(
                        egui::RichText::new("Progress checked")
                        .heading()
                    );
                }
                else {
                    let is_checklist_finished = *incomplete_tasks_no == 0 && *deferred_tasks_no == 0;
                    if is_checklist_finished {
                        ui.label(
                            egui::RichText::new("Progress checked")
                                .color(egui::Color32::GREEN)
                                .heading()
                        );
                    }
                    else {
                        enabled = false;
                        ui.label(
                            egui::RichText::new("Progress checked")
                                .color(egui::Color32::YELLOW)
                                .heading()
                        );
                        if !is_checklist_finished {
                            if *incomplete_tasks_no == 0 {
                                ui.label(format!("Deferred: {}", *deferred_tasks_no));
                            }
                            else if *deferred_tasks_no == 0 {
                                ui.label(format!("Incomplete: {}", *incomplete_tasks_no));
                            }
                            else {
                                ui.label(format!("Incomplete: {}, deferred: {}", *incomplete_tasks_no, *deferred_tasks_no));
                            }
                        }
                    }
                }
            },
            checklists::Command::AcknowledgeCheck => {
                if !enabled {
                    ui.label(
                        egui::RichText::new("Checklists acknowledged")
                            .heading()
                    );
                }
                else {
                    ui.label(
                        egui::RichText::new("Checklists acknowledged")
                            .color(
                                if *incomplete_tasks_no == 0 { egui::Color32::GREEN }
                                else { egui::Color32::YELLOW }
                            )
                            .heading()
                    );
                    if *incomplete_tasks_no != 0 { enabled = false; }
                    if *incomplete_tasks_no == 0 && *deferred_tasks_no != 0 {
                        ui.label(format!("Deferred: {}", *deferred_tasks_no));
                    }
                    else if *incomplete_tasks_no != 0 {
                        if *deferred_tasks_no == 0 {
                            ui.label(format!("Incomplete: {}", *incomplete_tasks_no));
                        }
                        else {
                            ui.label(format!("Incomplete: {}, deferred: {}", *incomplete_tasks_no, *deferred_tasks_no));
                        }
                    }
                }
            },
            checklists::Command::VariableDefinition { name, type_id, question } => {
                if !user_variables.contains_key(name) {
                    let new_value = {
                        if type_id == "si" { UserVariable::SInt(0) }
                        else if type_id == "ui" { UserVariable::UInt(0) }
                        else if type_id == "fl" { UserVariable::Float(0.0) }
                        else if type_id == "str" { UserVariable::String(String::new()) }
                        else { panic!("Incorrect variable type provided: {}", type_id) }
                    };
                    user_variables.insert(name.clone(), new_value);
                }
                match user_variables.get(name).unwrap() {
                    UserVariable::Float(_) => { if type_id != "fl" { panic!("Variable shadowing not supported.") }},
                    UserVariable::SInt(_) => { if type_id != "si" { panic!("Variable shadowing not supported.") }},
                    UserVariable::UInt(_) => { if type_id != "ui" { panic!("Variable shadowing not supported.") }},
                    UserVariable::String(_) => { if type_id != "str" { panic!("Variable shadowing not supported.") }},
                }
                ui.horizontal(|ui| {
                    let question = egui::RichText::new(question)
                        .color(
                            if !enabled { egui::Color32::DARK_GRAY }
                            else if let Response::Check = *resp { egui::Color32::GREEN }
                            else { egui::Color32::YELLOW }
                        );
                    ui.label(question);
                    let response = match user_variables.get_mut(name).unwrap() {
                        UserVariable::SInt(ref mut v) => { ui.add_enabled(enabled, egui::DragValue::new(v).speed(0.1)) },
                        UserVariable::UInt(ref mut v) => { ui.add_enabled(enabled, egui::DragValue::new(v).speed(0.1)) },
                        UserVariable::Float(ref mut v) => { ui.add_enabled(enabled, egui::DragValue::new(v).speed(0.1)) },
                        UserVariable::String(ref mut v) => { ui.add_enabled(enabled, egui::TextEdit::singleline(v)) },
                        _ => panic!("How did we get here?"),
                    };
                    if response.clicked() || response.changed() { 
                        *resp = Response::Check;
                    }
                    if enabled {
                        match resp {
                            Response::Defer => *deferred_tasks_no += 1,
                            Response::None => *incomplete_tasks_no += 1,
                            Response::Check => *complete_tasks_no += 1,
                            _ => {}
                        };
                    }
                });
            },
            _ => panic!(),
        };
    }
    ChecklistAction::Nothing
}

pub fn run_pc_app(settings: &mut settings::Settings) {
    let clst = checklists::get_all_checklists(settings);

    let mut current_checklist: Vec<Rc<RefCell<Vec<CurrentChecklist>>>> = vec![];
    let mut current_checklist_index = 0;
    let mut checklist_name_map: HashMap<String, usize> = HashMap::new();
    for (idx, i) in clst.iter().enumerate() {
        let v = checklist_name_map.insert(i.path.clone(), idx);
        if let Some(_) = v { println!("Warning, duplicate name: {}!", i.path); }
    }

    let mut deferred: usize = 0;
    let mut incomplete: usize = 0;
    let mut complete: usize = 0;

    let mut want_to_end_checklist = false;

    let _ = eframe::run_simple_native(
        "Simlpe checklists",
        eframe::NativeOptions::default(),
        move |ctx, _frame| {
            egui::SidePanel::left("Checklist list").show(ctx, |ui| {
                ui.button("Settings").context_menu(|ui| {
                    ui.label("Checklist root directories:");
                    ui.horizontal(|ui| {
                        ui.label("Sorry, not working yet :(");
                    });
                });
                ui.separator();
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for (idx, c) in clst.iter().enumerate() {
                        ui.horizontal(|ui| {
                            let resp = ui.button(&c.path);
                            if resp.clicked() {
                                current_checklist.insert(0, Rc::new(RefCell::new(vec![CurrentChecklist::from_checklist(idx, &clst,)])));
                                current_checklist_index = 0;
                            }
                            resp.context_menu(|ui| {
                                if ui.button("Make current").clicked() {
                                    if current_checklist.len() == 0 {
                                        current_checklist.push(Rc::new(RefCell::new(vec![])));
                                    }
                                    current_checklist[current_checklist_index]
                                        .borrow_mut()
                                        .insert(0, CurrentChecklist::from_checklist(idx, &clst));
                                    ui.close_menu();
                                }
                                if ui.button("Make last").clicked() {
                                    current_checklist[current_checklist_index]
                                        .borrow_mut()
                                        .push(CurrentChecklist::from_checklist(idx, &clst));
                                    ui.close_menu();
                                }
                                if ui.button("Into new tab").clicked() {
                                    current_checklist.insert(0, Rc::new(RefCell::new(vec![CurrentChecklist::from_checklist(idx, &clst)])));
                                    ui.close_menu();
                                }
                            });
                            ui.label(c.tags.join(" "));
                        });
                    }
                });
            });
            if current_checklist.len() != 0 {
                egui::TopBottomPanel::top("open_tabs").show(ctx, |ui| {
                    egui::ScrollArea::horizontal()
                        .scroll_bar_visibility(
                            egui::containers::scroll_area::ScrollBarVisibility::AlwaysHidden,
                        )
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let mut remove_tab = None;
                                for (idx, tab) in current_checklist.iter().enumerate() {
                                    let btn = egui::Button::new(&tab.borrow()[0].name)
                                        .rounding(egui::Rounding::ZERO);
                                    let btn = if current_checklist_index != idx {
                                        btn.fill(egui::Color32::BLACK)
                                    } else {
                                        btn
                                    };
                                    let resp = ui.add(btn);
                                    if resp.clicked() {
                                        current_checklist_index = idx;
                                    };
                                    let mut up_btn = vec![];
                                    let mut down_btn = vec![];
                                    let mut del_btn = vec![];
                                    resp.context_menu(|ui| {
                                        egui::Grid::new("move_list_element_grid")
                                            .num_columns(4)
                                            .show(ui, |ui| {
                                                for clst in tab.borrow().iter() {
                                                    ui.label(&clst.name);
                                                    up_btn.push(ui.button("⏶"));
                                                    down_btn.push(ui.button("⏷"));
                                                    del_btn.push(ui.button("x"));
                                                    ui.end_row();
                                                }
                                            }
                                        );
                                    });
                                    for (idx, ((up, dn), del)) in up_btn
                                        .iter()
                                        .zip(down_btn.iter())
                                        .zip(del_btn.iter())
                                        .enumerate() {
                                            if up.clicked() {
                                                if idx != 0 {
                                                    current_checklist[current_checklist_index].borrow_mut().swap(idx, idx - 1);
                                                }
                                            }
                                            if dn.clicked() {
                                                if idx + 1 < current_checklist[current_checklist_index].borrow().len() {
                                                    current_checklist[current_checklist_index].borrow_mut().swap(idx, idx + 1);
                                                }
                                            }
                                            if del.clicked() {
                                                current_checklist[current_checklist_index].borrow_mut().remove(idx);
                                                if current_checklist[current_checklist_index].borrow().len() == 0 {
                                                    remove_tab = Some(idx);
                                                }
                                            }
                                        }
                                }
                                if let Some(idx) = remove_tab {
                                    current_checklist.remove(idx);
                                    current_checklist_index = 0;
                                }
                            });
                        });
                });
                egui::TopBottomPanel::bottom("bottom_progress_counter").show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        let total_tasks = complete + incomplete + deferred;
                        let compl_ratio = if total_tasks == 0 {
                            0
                        } else {
                            100 * complete / total_tasks
                        };
                        let incom_ratio = if total_tasks == 0 {
                            0
                        } else {
                            100 * incomplete / total_tasks
                        };
                        let defer_ratio = if total_tasks == 0 {
                            0
                        } else {
                            100 * deferred / total_tasks
                        };
                        ui.label(format!("Complete: {} ({:.1}%)", complete, compl_ratio));
                        ui.label(format!("Incomplete: {} ({:.1}%)", incomplete, incom_ratio));
                        ui.label(format!("Deferred: {} ({:.1}%)", deferred, defer_ratio));
                        let btn = egui::Button::new(egui::RichText::new("x").color(
                            if want_to_end_checklist {
                                egui::Color32::WHITE
                            } else {
                                egui::Color32::RED
                            },
                        ));
                        let btn = if want_to_end_checklist {
                            btn.fill(egui::Color32::RED)
                        } else {
                            btn
                        };
                        // if want_to_end_checklist { btn.fill(egui::Color32::RED); }
                        if ui.add(btn).clicked() {
                            want_to_end_checklist = !want_to_end_checklist;
                        }
                        if want_to_end_checklist {
                            if ui.button("End checklists now?").clicked() {
                                current_checklist.remove(current_checklist_index);
                                current_checklist_index = 0;
                                want_to_end_checklist = false;
                            }
                        }
                    });
                });
            }
            egui::CentralPanel::default().show(ctx, |ui| {
                let mut ret_val = ChecklistAction::Nothing;
                if current_checklist.len() > 0 {
                    let chk_data =
                        &mut (*current_checklist[current_checklist_index].borrow_mut())[0];
                    let chk_idx = chk_data.chk_id;
                    let chk = clst.get(chk_idx).unwrap();
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        deferred = 0;
                        incomplete = 0;
                        complete = 0;
                        ret_val = display_checklist(
                            ui,
                            &chk.commands,
                            &mut chk_data.responses,
                            true,
                            &current_checklist[current_checklist_index],
                            &checklist_name_map,
                            &mut incomplete,
                            &mut deferred,
                            &mut complete,
                            &mut chk_data.variables
                        );
                    });
                }
                if let ChecklistAction::Pop(idx) = ret_val {
                    current_checklist[current_checklist_index]
                        .borrow_mut()
                        .remove(idx);
                    if current_checklist[current_checklist_index].borrow().len() == 0 {
                        current_checklist.remove(current_checklist_index);
                        current_checklist_index = 0;
                    }
                } else if let ChecklistAction::Prepend(idx) = ret_val {
                    current_checklist[current_checklist_index]
                        .borrow_mut()
                        .insert(0, CurrentChecklist::from_checklist(idx, &clst));
                }
            });
        }
    );
}
