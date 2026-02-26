use std::io;
mod modules;
use modules::about::show_about;
use modules::skills::show_skills;
use modules::projects::show_projects;
use modules::contact::show_contact;
fn main() {
    print_banner();
    show_menu();
    take_command();
}

fn print_banner() {
    println!(
        "
================================
   👩‍💻 Rohit CLI Portfolio
================================
"
    );
}

fn show_menu() {
    println!(
        "
Available Commands:
--------------------------------
about      → About Me
skills     → Technical Skills
projects   → My Projects
contact    → Contact Info
help       → Show Commands
exit       → Quit Application
--------------------------------
"
    );
}

fn take_command() {
    loop {
        let mut command = String::new();

        print!("\nrohit@portfolio > ");
        io::Write::flush(&mut io::stdout()).unwrap();

        io::stdin()
            .read_line(&mut command)
            .expect("Failed to read line");

        let command = command.trim();

        match command {
            "about" => show_about(),
            "skills" => show_skills(),
            "projects" => show_projects(),
            "contact" => show_contact(),
            "help" => show_menu(),
            "exit" => {
                println!("Hare Krishna 🌺");
                break;
            }
            _ => println!("Invalid command ❌ (type 'help')"),
        }
    }
}
