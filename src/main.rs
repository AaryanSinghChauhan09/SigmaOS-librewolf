use sigmaos_librewolf::{HardeningLevel, LibreWolfProfile};
use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    let cmd = args.get(1).map(String::as_str).unwrap_or("help");

    match cmd {
        "overrides" => {
            let level_str = args.get(2).map(String::as_str).unwrap_or("strict");
            let level = HardeningLevel::from_str_name(level_str).unwrap_or_else(|e| {
                eprintln!("Error: {}", e);
                process::exit(1);
            });
            let prof = LibreWolfProfile::from_level("default", level).unwrap_or_else(|e| {
                eprintln!("Error: {}", e);
                process::exit(1);
            });
            print!("{}", prof.render_overrides_cfg());
        }
        _ => {
            println!("sigmaos-librewolf - Hardened LibreWolf Profile Manager");
            println!("Usage: sigmaos-librewolf overrides <standard|strict|paranoid>");
        }
    }
}
