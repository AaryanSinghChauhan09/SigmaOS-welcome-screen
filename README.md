# SigmaOS-welcome-screen

First-run welcome screen

- **Category:** Utilities
- **Engine:** welcome
- **Language:** Rust

## Build & Test

```sh
cargo build
cargo test
```

Part of the SigmaOS multi-repository component ecosystem.

## Commands

```sh
usage: sigmaos-welcome-screen <command> [args]
commands:
  start                    begin the wizard
  next                     advance to the next step
  skip                     skip the current step
  language <lang>          select language
  theme <name>             select theme
  user <name>              set username
  host <name>              set hostname
  status                   current step, state, selections
  reset                    reset the wizard
```

Run `sigmaos-welcome-screen --help` (or with no arguments) for usage.
