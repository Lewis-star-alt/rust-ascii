use colored::*;
use clap::Parser;

#[derive(Parser)]
#[command(about = "Красивый ASCII-арт Rust с разными цветами")]
struct Cli {
    /// Красная цветовая схема
    #[arg(short = 'r', long)]
    red: bool,
    
    /// Синяя цветовая схема
    #[arg(short = 'b', long)]
    blue: bool,
    
    /// Зелёная цветовая схема
    #[arg(short = 'g', long)]
    green: bool,
    
    /// Радужная цветовая схема
    #[arg(short = 'a', long)]
    rainbow: bool,
    
    /// Фиолетовая цветовая схема
    #[arg(short = 'p', long)]
    purple: bool,
    
    /// Оранжевая цветовая схема  
    #[arg(short = 'o', long)]
    orange: bool,

    /// Термальная огненная тема (для тёмно-оранжевого терминала)
    #[arg(short = 't', long)]
    thermal: bool,
}

fn main() {
    let args = Cli::parse();
    
    let rust_art = get_rust_art();
    
    if args.red {
        print_red_theme(&rust_art);
    } else if args.blue {
        print_blue_theme(&rust_art);
    } else if args.green {
        print_green_theme(&rust_art);
    } else if args.rainbow {
        print_rainbow_theme(&rust_art);
    } else if args.purple {
        print_purple_theme(&rust_art);
    } else if args.orange {
        print_orange_theme(&rust_art);
    } else if args.thermal {
        print_thermal_theme(&rust_art);
    } else {
        print_default_theme(&rust_art);
    }
}

fn get_rust_art() -> Vec<&'static str> {
    vec![
        "RRRRRRRRRRRRRRRR   UUUUUUUU     UUUUUUUU     SSSSSSSSSSSSSSS    TTTTTTTTTTTTTTTTTTTTTTT",
        "R:::::::::::::::R  U::::::U     U::::::U   SS:::::::::::::::S    T:::::::::::::::::::::T",
        "R::::::RRRRRR::::R U::::::U     U::::::U S:::::SSSSSS::::::S    T:::::::::::::::::::::T",
        "RR:::::R     R::::RU::::::U     U::::::U S:::::S     SSSSSSS    T:::::TT:::::::TT:::::T",
        "  R::::R     R::::R U:::::U     U:::::U  S:::::S                TTTTTT  T:::::T  TTTTTT",
        "  R::::R     R::::R U:::::U     U:::::U  S:::::S                        T:::::T          ",
        "  R::::RRRRRR::::R  U:::::U     U:::::U   S::::SSSS                     T:::::T          ",
        "  R:::::::::::::R   U:::::U     U:::::U    SS::::::SSSSS                T:::::T          ",
        "  R::::RRRRRR::::R  U:::::U     U:::::U      SSS::::::::SS              T:::::T          ",
        "  R::::R     R::::R U:::::U     U:::::U         SSSSSS::::S             T:::::T          ",
        "  R::::R     R::::R U:::::U     U:::::U              S:::::S            T:::::T          ",
        "  R::::R     R::::R U::::::U   U::::::U              S:::::S            T:::::T          ",
        "RR:::::R     R::::R U:::::::UUU:::::::U  SSSSSSS     S:::::S          TT:::::::TT        ",
        "R::::::R     R::::R  UU:::::::::::::UU   S::::::SSSSSS:::::S          T:::::::::T        ",
        "R::::::R     R::::R    UU:::::::::UU     S:::::::::::::::SS           T:::::::::T        ",
        "RRRRRRRR     RRRRRR      UUUUUUUUU        SSSSSSSSSSSSSSS             TTTTTTTTTTT        ",
    ]
}
    

// Исправлено: убраны лишние отступы и добавлены недостающие функции

fn print_red_theme(art: &[&str]) {
    println!("{}", "========= КРАСНАЯ ТЕМА RUST =========".red().bold());
    println!();
    for line in art {
        println!("{}", line.red());
    }
    println!();
    println!("{}", "🔥 Горячо и мощно! 🔥".bright_red());
}

fn print_blue_theme(art: &[&str]) {
    println!("{}", "========= СИНЯЯ ТЕМА RUST =========".blue().bold());
    println!();
    for line in art {
        println!("{}", line.blue());
    }
    println!();
    println!("{}", "💧 Надёжно и стабильно! 💧".bright_blue());
}

fn print_green_theme(art: &[&str]) {
    println!("{}", "========= ЗЕЛЁНАЯ ТЕМА RUST =========".green().bold());
    println!();
    for line in art {
        println!("{}", line.green());
    }
    println!();
    println!("{}", "🌿 Безопасно и эффективно! 🌿".bright_green());
}

fn print_rainbow_theme(art: &[&str]) {
    println!("{}", "========= РАДУЖНАЯ ТЕМА RUST =========".magenta().bold());
    println!();
    
    let colors = ["red", "yellow", "green", "cyan", "blue", "magenta"];
    
    for (i, line) in art.iter().enumerate() {
        let color = colors[i % colors.len()];
        match color {
            "red" => println!("{}", line.red()),
            "yellow" => println!("{}", line.yellow()),
            "green" => println!("{}", line.green()),
            "cyan" => println!("{}", line.cyan()),
            "blue" => println!("{}", line.blue()),
            "magenta" => println!("{}", line.magenta()),
            _ => println!("{}", line),
        }
    }
    println!();
    println!("{}", "🌈 Ярко и современно! 🌈".cyan());
}

fn print_purple_theme(art: &[&str]) {
    println!("{}", "========= ФИОЛЕТОВАЯ ТЕМА RUST =========".magenta().bold());
    println!();
    for line in art {
        println!("{}", line.magenta());
    }
    println!();
    println!("{}", "💜 Инновационно и элегантно! 💜".bright_magenta());
}

fn print_orange_theme(art: &[&str]) {
    println!("{}", "========= ОРАНЖЕВАЯ ТЕМА RUST =========".yellow().bold());
    println!();
    for line in art {
        println!("{}", line.yellow());
    }
    println!();
    println!("{}", "🎃 Энергично и производительно! 🎃".bright_yellow());
}


// НОВАЯ ФУНКЦИЯ: Термальная огненная тема для тёмно-оранжевого терминала
fn print_thermal_theme(art: &[&str]) {
    println!("{}", "========= ТЕРМАЛЬНАЯ ОГНЕННАЯ ТЕМА RUST =========".truecolor(255, 140, 0).bold());
    println!();
    
    // Градиент от тёмно-оранжевого через оранжевый к ярко-жёлтому
    let thermal_gradient = [
        (139, 69, 19),    // тёмно-оранжевый
        (160, 82, 45),    // перу
        (205, 133, 63),   // тёмный золотистый
        (210, 105, 30),   // шоколадный
        (255, 140, 0),    // тёмно-оранжевый
        (255, 165, 0),    // оранжевый
        (255, 140, 0),    // тёмно-оранжевый
        (255, 165, 0),    // оранжевый
        (255, 215, 0),    // золотой
        (255, 165, 0),    // оранжевый
        (255, 140, 0),    // тёмно-оранжевый
        (255, 165, 0),    // оранжевый
        (255, 215, 0),    // золотой
        (255, 165, 0),    // оранжевый
        (255, 140, 0),    // тёмно-оранжевый
        (255, 215, 0),    // золотой
    ];
    
    for (i, line) in art.iter().enumerate() {
        if i < thermal_gradient.len() {
            let (r, g, b) = thermal_gradient[i];
            println!("{}", line.truecolor(r, g, b));
        } else {
            println!("{}", line.truecolor(255, 165, 0)); // оранжевый по умолчанию
        }
    }
    println!();
    println!("{}", "🔥 Горячий код на Rust! 🔥".truecolor(255, 215, 0).bold());
}


fn print_default_theme(art: &[&str]) {
    println!("{}", "========= ASCII ART RUST =========".cyan().bold());
    println!();
    
    let default_colors = ["red", "yellow", "green", "blue", "magenta", "cyan"];
    
    for (i, line) in art.iter().enumerate() {
        let color = default_colors[i % default_colors.len()];
        match color {
            "red" => println!("{}", line.red()),
            "yellow" => println!("{}", line.yellow()),
            "green" => println!("{}", line.green()),
            "blue" => println!("{}", line.blue()),
            "magenta" => println!("{}", line.magenta()),
            "cyan" => println!("{}", line.cyan()),
            _ => println!("{}", line),
        }
    }
    println!();
    println!("{}", "🚀 Добро пожаловать в мир Rust! 🚀".bright_cyan());
}