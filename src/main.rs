//! sigmaos-welcome-screen — SigmaOS first-boot wizard CLI
#![forbid(unsafe_code)]
//! Backed by `sigmaos_welcome_screen::WelcomeWizard`.
//! Wizard state persists as JSON under `$XDG_STATE_HOME/sigmaos/welcome-screen.json`.

use sigmaos_welcome_screen::{OnboardingStep, WelcomeWizard, WizardSnapshot};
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
    base.join("sigmaos/welcome-screen.json")
}

fn load() -> WelcomeWizard {
    if let Ok(text) = fs::read_to_string(state_path()) {
        if let Ok(s) = serde_json::from_str::<WizardSnapshot>(&text) {
            return WelcomeWizard::restore(s);
        }
    }
    WelcomeWizard::new()
}

fn save(w: &WelcomeWizard) -> Result<(), String> {
    let path = state_path();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(&w.snapshot()).map_err(|e| e.to_string())?;
    fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn step_name(s: OnboardingStep) -> &'static str {
    match s {
        OnboardingStep::Welcome => "welcome",
        OnboardingStep::LanguageSelection => "language",
        OnboardingStep::ThemeSelection => "theme",
        OnboardingStep::DriverSetup => "drivers",
        OnboardingStep::UserAccount => "user-account",
        OnboardingStep::NetworkSetup => "network",
        OnboardingStep::Completed => "completed",
    }
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-welcome-screen <command> [args]");
    eprintln!("commands:");
    eprintln!("  start                    begin the wizard");
    eprintln!("  next                     advance to the next step");
    eprintln!("  skip                     skip the current step");
    eprintln!("  language <lang>          select language");
    eprintln!("  theme <name>             select theme");
    eprintln!("  user <name>              set username");
    eprintln!("  host <name>              set hostname");
    eprintln!("  status                   current step, state, selections");
    eprintln!("  reset                    reset the wizard");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let mut w = load();
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "start" => {
                w.start();
                save(&w)?;
                println!("wizard started at '{}'", step_name(w.current_step()));
            }
            "next" => {
                w.next_step();
                save(&w)?;
                println!(
                    "step: {} (completed={})",
                    step_name(w.current_step()),
                    w.is_completed()
                );
            }
            "skip" => {
                w.skip_step();
                save(&w)?;
                println!(
                    "step: {} (completed={})",
                    step_name(w.current_step()),
                    w.is_completed()
                );
            }
            "language" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-welcome-screen language <lang>".into());
                }
                w.select_language(&args[1]);
                save(&w)?;
                println!("language: {}", args[1]);
            }
            "theme" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-welcome-screen theme <name>".into());
                }
                w.select_theme(&args[1]);
                save(&w)?;
                println!("theme: {}", args[1]);
            }
            "user" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-welcome-screen user <name>".into());
                }
                w.set_username(&args[1]);
                save(&w)?;
                println!("username: {}", args[1]);
            }
            "host" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-welcome-screen host <name>".into());
                }
                w.set_hostname(&args[1]);
                save(&w)?;
                println!("hostname: {}", args[1]);
            }
            "status" => {
                println!("step: {}", step_name(w.current_step()));
                println!("state: {:?}", w.state());
                println!("completed: {}", w.is_completed());
                println!("steps done: {}", w.steps_completed());
                println!("language: {}", w.selected_language().unwrap_or("-"));
                println!("theme: {}", w.selected_theme().unwrap_or("-"));
                println!("user: {}", w.username().unwrap_or("-"));
                println!("host: {}", w.hostname().unwrap_or("-"));
                println!("state-file: {}", state_path().display());
            }
            "reset" => {
                w.reset();
                save(&w)?;
                println!("wizard reset");
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-welcome-screen: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
