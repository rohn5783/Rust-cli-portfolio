use std::io;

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

fn show_about() {
    let separator = "=".repeat(40);

    println!("\n{}", separator);
    println!("👩‍💻 ABOUT ME");
    println!("{}", separator);

    println!("Hi, I'm Rohit.");
    println!("Rust & JavaScript Developer.");
    println!("I love building CLI tools and full-stack applications.");

    println!("{}", separator);
}

fn show_skills() {
    let separator = "=".repeat(40);

    println!("\n{}", separator);
    println!("🚀 TECHNICAL SKILLS");
    println!("{}", separator);

    println!("🦀 Rust");
    println!("⚡ JavaScript");
    println!("🌐 HTML & CSS");
    println!("🟢 Node.js");
    println!("⚛ React");

    println!("{}", separator);
}

fn show_projects() {
    let separator = "=".repeat(50);

    println!("\n{}", separator);
    println!("📂 PROJECTS");
    println!("{}", separator);

    println!("1️⃣ CLI Calculator");
    println!("   - Built using Rust");
    println!("   - Performs basic arithmetic operations");

    println!("\n2️⃣ Notes App");
    println!("   - Full-stack CRUD app using Node.js");

    println!("\n3️⃣ Portfolio Website");
    println!("   - Built using React");
    println!("   - Responsive modern UI");

    println!("{}", separator);
}

fn show_contact() {
    let separator = "=".repeat(45);

    println!("\n{}", separator);
    println!("📞 CONTACT INFORMATION");
    println!("{}", separator);

    println!("📧 Email     : web3developer.rohit@gmail.com");
    println!("🔗 LinkedIn  : https://www.linkedin.com/in/rohit-pandey-bb9468355/");
    println!("🐙 GitHub    : github.com/rohn5783");
    println!("🌐 Portfolio : https://portfolio-main-lovat-rho.vercel.app/");

    println!("{}", separator);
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
                println!("Goodbye 👋");
                break;
            }
            _ => println!("Invalid command ❌ (type 'help')"),
        }
    }
}