use anyhow::{bail, Result};
use clap::{Parser, Subcommand};
use std::path::PathBuf;

mod config;
mod detection;
mod env;
mod git;
mod magic_file;
mod overlay;
mod shell;
mod trust;

/// magic — zero-conf dynamic direnv using auto-detect voodoo.
///
/// Add the shell hook to your shell's rc file to enable automatic activation:
///
///   echo 'eval "$(magic hook bash)"' >> ~/.bashrc
///   echo 'eval "$(magic hook zsh)"' >> ~/.zshrc
///
/// Then cd into any git repository and magic will automatically apply the
/// correct Nix shell overlays for the project's tooling.
#[derive(Parser)]
#[command(
    name = "magic",
    about = "Zero-conf dynamic direnv using auto-detect voodoo",
    version
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Print the shell hook that activates magic for the current shell.
    ///
    /// Add the output to your shell rc file:
    ///   eval "$(magic hook bash)"
    Hook {
        /// Shell type: bash, zsh, or fish
        shell: String,
    },

    /// Export shell environment activation commands for the current directory.
    ///
    /// This is called by the shell hook automatically. Outputs the result of
    /// `nix print-dev-env` for each trusted overlay detected in the current
    /// git repository. The output should be evaluated by the shell:
    ///   eval "$(magic export bash)"
    Export {
        /// Shell type: bash, zsh, or fish
        shell: String,

        /// Override the directory to resolve overlays from (defaults to $PWD)
        #[arg(long)]
        dir: Option<PathBuf>,
    },

    /// Show status of detected overlays for the current directory.
    Status {
        /// Override the directory to show status for (defaults to $PWD)
        #[arg(long)]
        dir: Option<PathBuf>,
    },

    /// Trust an overlay so it will be activated automatically.
    ///
    /// Built-in overlays (from github:randymarsh77/magic) are trusted by
    /// default. Use this command to trust custom/external overlays, or to
    /// re-trust a built-in overlay that was previously denied.
    Allow {
        /// Flake reference URL to trust (e.g. "github:user/repo?dir=tool/1.0")
        flake_ref: String,
    },

    /// Deny an overlay so it will NOT be activated automatically.
    ///
    /// This can be used to block a specific built-in or custom overlay.
    Deny {
        /// Flake reference URL to deny (e.g. "github:randymarsh77/magic?dir=rust/stable")
        flake_ref: String,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Hook { shell } => cmd_hook(&shell),
        Commands::Export { shell, dir } => cmd_export(&shell, dir),
        Commands::Status { dir } => cmd_status(dir),
        Commands::Allow { flake_ref } => cmd_allow(&flake_ref),
        Commands::Deny { flake_ref } => cmd_deny(&flake_ref),
    }
}

fn cmd_hook(shell: &str) -> Result<()> {
    match shell::generate_hook(shell) {
        Some(hook) => {
            print!("{hook}");
            Ok(())
        }
        None => bail!(
            "Unsupported shell: '{}'. Supported shells: bash, zsh, fish",
            shell
        ),
    }
}

fn cmd_export(shell: &str, dir: Option<PathBuf>) -> Result<()> {
    let current_dir = resolve_dir(dir)?;
    let config = config::Config::load()?;
    let resolution = env::resolve_env(&current_dir, &config)?;

    if resolution.trusted_overlays.is_empty() {
        return Ok(());
    }

    let output = env::export_env(&resolution, shell)?;
    print!("{output}");
    Ok(())
}

fn cmd_status(dir: Option<PathBuf>) -> Result<()> {
    let current_dir = resolve_dir(dir)?;
    let config = config::Config::load()?;
    let resolution = env::resolve_env(&current_dir, &config)?;

    match &resolution.source_dir {
        Some(root) => println!("Git repository root: {}", root.display()),
        None => println!("Not in a git repository (no overlays will be applied)"),
    }

    if resolution.all_overlays.is_empty() {
        println!("No overlays detected.");
        return Ok(());
    }

    println!("\nDetected overlays:");
    for overlay in &resolution.all_overlays {
        let status = if resolution
            .trusted_overlays
            .iter()
            .any(|o| o.flake_ref == overlay.flake_ref)
        {
            "✓ trusted"
        } else {
            "✗ denied"
        };
        println!(
            "  [{status}] {} ({})",
            overlay.name, overlay.flake_ref
        );
    }

    Ok(())
}

fn cmd_allow(flake_ref: &str) -> Result<()> {
    let mut config = config::Config::load()?;
    trust::allow_overlay(flake_ref, &mut config);
    config.save()?;
    println!("Allowed: {flake_ref}");
    Ok(())
}

fn cmd_deny(flake_ref: &str) -> Result<()> {
    let mut config = config::Config::load()?;
    trust::deny_overlay(flake_ref, &mut config);
    config.save()?;
    println!("Denied: {flake_ref}");
    Ok(())
}

fn resolve_dir(dir: Option<PathBuf>) -> Result<PathBuf> {
    match dir {
        Some(d) => Ok(d),
        None => std::env::current_dir().map_err(Into::into),
    }
}
