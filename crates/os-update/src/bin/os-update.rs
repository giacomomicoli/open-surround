//! os-update: checks for and installs open-surround updates (doc 12.15, "Updates").
//!
//! Usage:
//!   os-update check [--json]       compare the installation with the latest release on GitHub
//!   os-update apply [options]      download, verify (minisign signature, SHA-256) and install
//!       --dll-non-verificato       proceed even with a DLL of unknown hash
//!       --forza                    reinstall even if the version is not newer
//!   os-update dll <file>           copy the DLL into place (~/.local/share/open-surround/)
//!   os-update versione
//!
//! `apply` prints one `passo <n>/9 <text>` line per step. Exit codes: 0 done (or already up to
//! date), 3 DLL missing, 4 DLL not verified, 5 installation not from a release,
//! 6 new node did not start (previous version restored), 1 other errors.

use std::io::Write;

use anyhow::{bail, Result};
use os_update::dll::{self, DllState};
use os_update::{apply, check, ApplyOptions, Config, UpdateError};

fn usage() -> ! {
    let usage: Vec<&str> = include_str!("os-update.rs").lines().take_while(|l| l.starts_with("//!")).map(|l| l.trim_start_matches("//!")).collect();
    eprintln!("{}", usage.join("\n"));
    std::process::exit(2)
}

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e:#}");
        let code = e.downcast_ref::<UpdateError>().map_or(1, UpdateError::exit_code);
        std::process::exit(code);
    }
}

fn run() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["check", rest @ ..] => {
            let json = match rest {
                [] => false,
                ["--json"] => true,
                _ => usage(),
            };
            let r = check(&Config::from_env()?)?;
            if json {
                println!("{}", serde_json::to_string(&r)?);
            } else {
                println!("installed {} ({}), latest {}", r.installata, r.origine, r.ultima);
                if r.disponibile {
                    println!("update available: {}", r.pagina);
                    if r.dalla_finestra {
                        println!("to install it: os-update apply (or “Update” in the window)");
                    } else {
                        println!("installation not from a release: download it from the page and reinstall with install.sh");
                    }
                    if !r.note.is_empty() {
                        println!("\n{}", r.note);
                    }
                } else {
                    println!("already up to date");
                }
            }
        }
        ["apply", rest @ ..] => {
            let mut opts = ApplyOptions::default();
            for a in rest {
                match *a {
                    "--dll-non-verificato" => opts.accept_unknown_dll = true,
                    "--forza" => opts.force = true,
                    _ => usage(),
                }
            }
            let cfg = Config::from_env()?;
            let out = apply(&cfg, &opts, &mut |n, text| {
                println!("passo {n}/{} {text}", os_update::apply::STEPS);
                let _ = std::io::stdout().flush();
            })?;
            match out {
                Some(v) => println!("updated to {v}"),
                None => println!("already up to date"),
            }
        }
        ["dll", file] => {
            let dest = Config::from_env()?.paths.dll();
            match dll::install_copy(file.as_ref(), &dest)? {
                DllState::Verificato { versione, .. } => println!("copied to {}: {versione}, verified", dest.display()),
                DllState::NonVerificato { sha256 } => println!("copied to {}: unverified version (SHA-256 {sha256})", dest.display()),
                DllState::Mancante => bail!("copy failed"),
            }
        }
        ["versione" | "--version"] => println!("os-update {}", os_profiles::version::describe()),
        _ => usage(),
    }
    Ok(())
}
