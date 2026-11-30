//! sigmaos-librewolf — SigmaOS LibreWolf hardened profile CLI
#![forbid(unsafe_code)]
//! Backed by `sigmaos_librewolf` profile/hardening model.
//! Profiles persist as JSON under `$XDG_STATE_HOME/sigmaos/librewolf.json`.

use sigmaos_librewolf::{HardeningLevel, LibreWolfProfile};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::exit;

fn state_path() -> PathBuf {
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut p = env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"));
            p.push(".local/state");
            p
        });
    base.join("sigmaos/librewolf.json")
}

fn load() -> Vec<LibreWolfProfile> {
    if let Ok(text) = fs::read_to_string(state_path()) {
        if let Ok(v) = serde_json::from_str::<Vec<LibreWolfProfile>>(&text) {
            return v;
        }
    }
    Vec::new()
}

fn save(profiles: &[LibreWolfProfile]) -> Result<(), String> {
    let path = state_path();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(profiles).map_err(|e| e.to_string())?;
    fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn parse_level(s: &str) -> Result<HardeningLevel, String> {
    HardeningLevel::from_str_name(s).map_err(|e| e.to_string())
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-librewolf <command> [args]");
    eprintln!("commands:");
    eprintln!("  list                              list profiles");
    eprintln!("  add <name> <level>                add profile (standard|strict|paranoid)");
    eprintln!("  override <name> <key> <value>     set a custom override");
    eprintln!("  render <name>                     render librewolf.overrides.cfg");
    eprintln!("  audit <name>                      audit warnings for a profile");
    exit(2);
}

fn find<'a>(
    profiles: &'a mut [LibreWolfProfile],
    name: &str,
) -> Result<&'a mut LibreWolfProfile, String> {
    profiles
        .iter_mut()
        .find(|p| p.name == name)
        .ok_or_else(|| format!("profile '{name}' not found"))
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let mut profiles = load();
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "list" => {
                for p in &profiles {
                    println!(
                        "{} [{}] rfp={} webgl_off={} ipv6_off={} clear_on_exit={}",
                        p.name,
                        format!("{:?}", p.hardening),
                        p.resist_fingerprinting,
                        p.webgl_disabled,
                        p.ipv6_disabled,
                        p.clear_cookies_on_exit
                    );
                }
                if profiles.is_empty() {
                    println!("(no profiles)");
                }
            }
            "add" => {
                if args.len() != 3 {
                    return Err("usage: sigmaos-librewolf add <name> <level>".into());
                }
                let level = parse_level(&args[2])?;
                let p = LibreWolfProfile::from_level(&args[1], level).map_err(|e| e.to_string())?;
                profiles.push(p);
                save(&profiles)?;
                println!("added profile '{}' ({})", args[1], args[2]);
            }
            "override" => {
                if args.len() != 4 {
                    return Err("usage: sigmaos-librewolf override <name> <key> <value>".into());
                }
                find(&mut profiles, &args[1])?
                    .add_override(&args[2], &args[3])
                    .map_err(|e| e.to_string())?;
                save(&profiles)?;
                println!("set override {} = {}", args[2], args[3]);
            }
            "render" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-librewolf render <name>".into());
                }
                let p = profiles
                    .iter()
                    .find(|p| p.name == args[1])
                    .ok_or_else(|| format!("profile '{}' not found", args[1]))?;
                print!("{}", p.render_overrides_cfg());
            }
            "audit" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-librewolf audit <name>".into());
                }
                let p = profiles
                    .iter()
                    .find(|p| p.name == args[1])
                    .ok_or_else(|| format!("profile '{}' not found", args[1]))?;
                let warnings = p.audit_warnings();
                if warnings.is_empty() {
                    println!("no warnings");
                } else {
                    for w in warnings {
                        println!("warning: {w}");
                    }
                }
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-librewolf: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
