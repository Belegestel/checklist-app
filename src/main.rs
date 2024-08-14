use checklist_app::interface;
use checklist_app::settings;
fn main() {
    let mut settings = settings::Settings::read_settings();
    interface::run_pc_app(&mut settings);
    settings.write_settings();
}
