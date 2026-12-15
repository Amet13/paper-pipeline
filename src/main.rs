use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use shipout::{
    Project, Venue, check_with,
    pack::{flat_text, pack},
};

/// Get a LaTeX paper ready to ship.
#[derive(Parser)]
#[command(
    version,
    about,
    after_help = "Exit codes: 0 nothing to report, 1 findings, 2 the tool could not run."
)]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Report what should not ship, and what a venue or arXiv will not build.
    Check {
        /// The main .tex file.
        main: PathBuf,
        /// Also report names, links, emails and acknowledgments (double-blind review).
        #[arg(long)]
        anonymous: bool,
        /// Also check the venue style switch (review vs camera-ready).
        #[arg(long, value_enum)]
        venue: Option<Venue>,
        /// Print findings as JSON.
        #[arg(long)]
        json: bool,
    },
    /// Inline \input and \include into one file and drop comments.
    Flatten {
        main: PathBuf,
        /// Write here instead of standard output.
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Keep comments.
        #[arg(long)]
        keep_comments: bool,
    },
    /// Write a clean bundle: flat source, graphics, .bbl and local style files.
    Pack {
        main: PathBuf,
        /// Output folder (must be new or empty).
        #[arg(short, long)]
        output: PathBuf,
    },
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("shipout: {e}");
            ExitCode::from(2)
        }
    }
}

fn run(cli: Cli) -> Result<ExitCode, String> {
    match cli.command {
        Cmd::Check {
            main,
            anonymous,
            venue,
            json,
        } => {
            let findings = check_with(&Project::open(&main)?, anonymous, venue)?;
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&findings).map_err(|e| e.to_string())?
                );
            } else if findings.is_empty() {
                println!("Nothing to report.");
            } else {
                for f in &findings {
                    println!(
                        "{}:{}  {}  {}",
                        f.file.display(),
                        f.line,
                        f.rule.id(),
                        f.message
                    );
                }
            }
            Ok(if findings.is_empty() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            })
        }
        Cmd::Flatten {
            main,
            output,
            keep_comments,
        } => {
            let text = flat_text(&Project::open(&main)?, keep_comments)?;
            match output {
                Some(p) => std::fs::write(&p, text).map_err(|e| format!("{}: {e}", p.display()))?,
                None => print!("{text}"),
            }
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Pack { main, output } => {
            let packed = pack(&Project::open(&main)?, &output)?;
            for p in &packed.written {
                println!("{}", p.display());
            }
            for m in &packed.missing {
                eprintln!("missing: {m}");
            }
            Ok(if packed.missing.is_empty() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            })
        }
    }
}
