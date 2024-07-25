use checklist_app::checklists;
fn main() {
    let clst = checklists::Checklist::from_file("./checklists/template.chk");
    println!("{:#?}", clst);
}
