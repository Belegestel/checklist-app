use checklist_app::checklists;
use checklist_app::interface;
use checklist_app::settings;
fn main() {
    let mut settings = settings::Settings::read_settings();
    let clst = checklists::get_all_checklists("./checklists/");
    println!("{:#?}", clst);
    interface::run_pc_app(&mut settings);
}
