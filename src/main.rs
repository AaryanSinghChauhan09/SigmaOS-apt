#![forbid(unsafe_code)]
#![deny(clippy::all)]

use sigmaos_apt::AptManager;
use std::path::PathBuf;
use std::process;

fn state_path() -> PathBuf {
    dirs::state_dir()
        .map(|p| p.join("sigmaos/apt.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/apt.json"))
}

fn print_usage(prog: &str) {
    println!("Usage: {prog} <command> [args]");
    println!("Commands:");
    println!("  install <package>...         Install packages");
    println!("  install-local <file.deb>...  Install local .deb packages");
    println!("  inspect <file.deb>           Show .deb control metadata");
    println!("  remove <package>...          Remove packages");
    println!("  search <query>               Search for packages");
    println!("  update                       Update package lists");
    println!("  info <package>               Show package info");
    println!("  list [query]                 List installed packages");
    println!("  check [package]              Check system consistency");
    println!("  files <package>              List package files");
    println!("  clean                        Clean package cache");
    println!("  upgrade                      Upgrade system");
    println!("  autoremove                   Remove unused dependencies");
    println!("  sources [dir]                List configured apt sources (default /etc/apt)");
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        print_usage(&args[0]);
        process::exit(1);
    }
    if matches!(args[1].as_str(), "-h" | "--help") {
        print_usage(&args[0]);
        return Ok(());
    }
    if matches!(args[1].as_str(), "-V" | "--version") {
        println!("sigmaos-apt {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    let mut mgr = AptManager::new(state_path())?;

    match args[1].as_str() {
        "install" => {
            if args.len() < 3 {
                eprintln!("Usage: {} install <package>...", args[0]);
                process::exit(1);
            }
            let packages: Vec<String> = args[2..].to_vec();
            println!("Installing: {}", packages.join(" "));
            mgr.install(&packages)?;
            mgr.save()?;
            println!("Installed: {}", packages.join(" "));
        }
        "install-local" => {
            if args.len() < 3 {
                eprintln!("Usage: {} install-local <file.deb>...", args[0]);
                process::exit(1);
            }
            for deb in &args[2..] {
                println!("Installing local package: {deb}");
                let pkg = mgr.install_local(deb)?;
                println!(
                    "Installed: {} {}",
                    pkg.name,
                    pkg.version.unwrap_or_default()
                );
            }
            mgr.save()?;
        }
        "inspect" => {
            if args.len() < 3 {
                eprintln!("Usage: {} inspect <file.deb>", args[0]);
                process::exit(1);
            }
            let control = mgr.inspect_local(&args[2])?;
            for (k, v) in &control.fields {
                println!("{k}: {v}");
            }
        }
        "remove" => {
            if args.len() < 3 {
                eprintln!("Usage: {} remove <package>...", args[0]);
                process::exit(1);
            }
            let packages: Vec<String> = args[2..].to_vec();
            println!("Removing: {}", packages.join(" "));
            mgr.remove(&packages)?;
            mgr.save()?;
            println!("Removed: {}", packages.join(" "));
        }
        "search" => {
            if args.len() < 3 {
                eprintln!("Usage: {} search <query>", args[0]);
                process::exit(1);
            }
            let output = mgr.search(&args[2])?;
            print!("{}", output);
        }
        "update" => {
            println!("Updating system");
            mgr.update()?;
            println!("System updated");
        }
        "info" => {
            if args.len() < 3 {
                eprintln!("Usage: {} info <package>", args[0]);
                process::exit(1);
            }
            let output = mgr.info(&args[2])?;
            print!("{}", output);
        }
        "list" => {
            let query = args.get(2).map(|s| s.as_str());
            let output = mgr.list(query)?;
            print!("{}", output);
        }
        "check" => {
            let query = args.get(2).map(|s| s.as_str());
            let output = mgr.check(query)?;
            print!("{}", output);
        }
        "policy" => {
            if args.len() < 3 {
                eprintln!("Usage: {} policy <package>", args[0]);
                process::exit(1);
            }
            let info = mgr.policy(&args[2])?;
            println!("{}:", info.package);
            println!(
                "  Installed: {}",
                info.installed.as_deref().unwrap_or("(none)")
            );
            println!(
                "  Candidate: {}",
                info.candidate.as_deref().unwrap_or("(none)")
            );
            for v in &info.versions {
                println!("  {} {}", v.version, v.priority.as_deref().unwrap_or(""));
            }
        }
        "files" => {
            if args.len() < 3 {
                eprintln!("Usage: {} files <package>", args[0]);
                process::exit(1);
            }
            let output = mgr.files(&args[2])?;
            print!("{}", output);
        }
        "clean" => {
            println!("Cleaning package cache");
            mgr.clean()?;
            println!("Package cache cleaned");
        }
        "upgrade" => {
            println!("Upgrading system");
            mgr.upgrade()?;
            println!("System upgraded");
        }
        "autoremove" => {
            println!("Removing unused dependencies");
            mgr.autoremove()?;
            println!("Unused dependencies removed");
        }
        "sources" => {
            let dir = args
                .get(2)
                .map_or_else(|| "/etc/apt".into(), std::path::PathBuf::from);
            let entries = sigmaos_apt::sources::load_dir(&dir)?;
            for e in &entries {
                let kind = match e.kind {
                    sigmaos_apt::sources::SourceKind::Deb => "deb",
                    sigmaos_apt::sources::SourceKind::DebSrc => "deb-src",
                };
                println!("{kind} {} {} {}", e.uri, e.suite, e.components.join(" "));
            }
            println!("{} source(s) configured", entries.len());
        }
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            process::exit(1);
        }
    }
    Ok(())
}
