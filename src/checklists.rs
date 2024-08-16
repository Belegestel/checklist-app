use std::fs;
use walkdir;

#[derive(Debug, Clone)]
pub struct Checklist {
    pub commands: Vec<Command>,
    pub path: String,
    pub tags: Vec<String>
}
impl Checklist {
    pub fn from_file(path: &str, root: &str) -> Self {
        let mut contents = fs::read_to_string(path).expect("Not able to read from file");
        let tags = read_metadata(&mut contents); 
        let mut commands = parse_file_content(&contents, path);
        if !commands.ends_with(&[Command::End]) { commands.push(Command::End); }
        let mut path = path.to_string().trim_start_matches(root).to_string();
        path.insert_str(0, "./");
        Checklist { commands, path, tags }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Box { content: String, },
    Check { content: String, responses: (Option<String>, Option<String>), },
    Comment { content: String, },
    Conditional { condition: String, variants: Vec<(String, Vec<Command>)> },
    Break,
    End,
    ProgressCheck,
    AcknowledgeCheck,
    VariableDefinition { name: String, type_id: String, question: String },
}
impl Command {
    pub fn make_box(content: String) -> Self { Self::Box { content } }
    pub fn make_check(content: String, responses: (Option<String>, Option<String>)) -> Self { 
        let r1;
        let r2;
        if let (None, None) = responses {
            r1 = Some("Check".to_string());
            r2 = Some("Defer".to_string());
        }
        else {
            r1 = responses.0;
            r2 = responses.1;
        }
        Self::Check { content, responses: (r1, r2) } 
    }
    pub fn make_comment(content: String) -> Self { Self::Comment { content } }
    pub fn make_conditional(condition: String, variants: Vec<(String, Vec<Command>)>) -> Self { Self::Conditional { condition, variants } }
    pub fn make_break() -> Self { Self::Break }
    pub fn make_end() -> Self { Self::End }
    pub fn make_progcheck() -> Self { Self::ProgressCheck }
    pub fn make_ackcheck() -> Self { Self::AcknowledgeCheck }
    pub fn var_def(name: String, type_id: String, question: String) -> Self { Self::VariableDefinition { name, type_id: type_id.to_lowercase().to_string(), question } }
}

#[allow(unused_parens)] // more metadata possible in the future
fn read_metadata(content: &mut String) -> (Vec<String>) {
    let mut it = content.lines();
    let mut tags = vec![];
    loop {
        let line = it.next().expect("End of file without reaching the end of metadata section.");
        if line.starts_with("//") { continue; }
        if line.starts_with("tags: ") {
            tags = line.splitn(2, " ").skip(1).map(|x| x.to_string()).collect();
        }
        if line == "---" { break; }
    }
    *content = it.collect::<Vec<_>>().join("\n");
    (tags)
}

pub fn get_all_checklists(settings: &crate::settings::Settings) -> Vec<Checklist> {
    let mut res = vec![];
    for path in settings.checklist_roots.iter() {
        for entry in walkdir::WalkDir::new(path) {
            let e = entry.unwrap();
            let e = e.path().to_str().unwrap();
            if e.ends_with(".chk") {
                let cl = Checklist::from_file(e, &path);
                res.push(cl);
            }
        }
    }
    res
}

fn parse_file_content(file_content: &str, path: &str) -> Vec<Command> {
    let mut commands: Vec<Command> = vec![];

    let mut reading_to_buf = 0;
    let mut buffer = String::new();
    let mut buftype: &str = "";
    let mut condition = String::new();

    for line in file_content.lines() {
        let line = line.trim();
        if line.len() != 0 {
            if reading_to_buf != 0 {
                // Is not gonna work for </box> inside of <box> as intended, but idc
                if line == format!("</{}>", buftype) {
                    reading_to_buf -= 1;
                    // Handle after the reading finishes
                    if reading_to_buf == 0 {
                        if buftype == "box" {
                            commands.push(Command::make_box(buffer.trim().to_string()));
                            buffer = String::new();
                        }
                        else if buftype == "?" {
                            let mut local_commands: Vec<(String, Vec<Command>)> = vec![];
                            let biter = buffer.lines();
                            let mut variant = String::new();
                            let mut depth = 0;
                            let mut local_buf = String::new();
                            'local_loop: for line in biter {
                                let line = line.trim();
                                if line.len() == 0 { continue 'local_loop; }
                                if depth == 0 {
                                    if !line.starts_with("<") || !line.ends_with(">") { panic!("Incorrect conditional syntax in {}.", path); }
                                    depth += 1;
                                    variant = line[1 .. line.len() - 1].to_string();
                                }
                                else {
                                    if line == format!("<{}>", variant) { depth += 1; }
                                    else if line == format!("</{}>", variant) {
                                        depth -= 1;
                                    }
                                    if depth == 0 {
                                        let local_content = parse_file_content(&local_buf, path);
                                        local_commands.push((variant, local_content));
                                        variant = String::new();
                                        local_buf = String::new();
                                    }
                                    else {
                                        local_buf += line;
                                        local_buf += "\n";
                                    }
                                }
                            }
                            if depth != 0 { panic!("Variant in a conditional not closed in {}", path); }
                            commands.push(Command::make_conditional(condition, local_commands));
                            condition = "".to_string();
                        }

                    }
                    else {
                        buffer += line;
                        buffer += "\n";
                    }
                }
                else {
                    buffer += line;
                    buffer += "\n";
                    if line.starts_with(&format!("<{}>", buftype)) { 
                        reading_to_buf += 1; 
                    }
                }
            }
            else {
                if line.starts_with("//") { continue; }
                // Buffer - based
                if line == "<box>" { 
                    reading_to_buf = 1;
                    buftype = "box";
                    buffer = String::new();
                    continue;
                }
                else if line.starts_with("<?>") {
                    reading_to_buf = 1;
                    buftype = "?";
                    condition = line.splitn(2, " ").skip(1).collect();
                    buffer = String::new();
                    continue;
                }

                // Not buffered
                if line.starts_with("# ") {
                    commands.push(Command::make_comment(line.splitn(2, " ").skip(1).collect()));
                }
                else if line == "<break>" {
                    commands.push(Command::make_break());
                }
                else if line == "<end>" {
                    commands.push(Command::make_end());
                }
                else if line.to_lowercase() == "<progresscheck>" {
                    commands.push(Command::make_progcheck());
                }
                else if line.to_lowercase() == "<acknowledgecheck>" {
                    commands.push(Command::make_ackcheck());
                }
                else if line.starts_with("= ") {
                    let line = line.splitn(2, " ").collect::<String>().chars().skip(1).collect::<String>();
                    let mut line = line.splitn(2, "> ");
                    let mut variants = line.next().unwrap().splitn(2, ";");
                    let text = match line.next() { Some(v) => v, None => "", }.to_string();
                    let variants = (
                        match variants.next() { Some(v) => Some(v[1..].to_string()), None => None },
                        match variants.next() { Some(v) => Some(v.to_string()), None => None },
                    );
                    commands.push(Command::make_check(text, variants));
                }
                else if line.starts_with("@") {
                    let mut line = line[1..].splitn(3, char::is_whitespace);
                    let name = line.next().expect("Empty @ sign in file.").to_string();
                    let vartype = line.next().expect("No type designation provided for a variable").to_string();
                    let question = match line.next() {
                        Some(s) => s.to_string(),
                        None => String::new(),
                    };
                    commands.push(Command::var_def(name, vartype, question));
                }
                else { // Standard check with default
                    commands.push(Command::make_check(line.to_string(), (None, None)));
                }
            }
        }
    }
    if reading_to_buf != 0 {
        panic!("<{}> is not closed in {}", buftype, path);
    }
    commands
}
