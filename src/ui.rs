use console::Term;
use indicatif::{ProgressBar, ProgressStyle};
use owo_colors::OwoColorize;
use std::time::Duration;

/// Print a primary action step (e.g., Creating, Building).
pub fn step(verb: &str, detail: &str) {
    println!("  {} {}", verb.green().bold(), detail);
}

/// Print a success message with a checkmark.
pub fn success(message: &str) {
    println!("{} {}", "✓".green().bold(), message.bold());
}

/// Print a warning message.
pub fn warn(message: &str) {
    println!("{} {}", "!".yellow().bold(), message.bold());
}

/// Print an informational hint or next-step line.
pub fn hint(message: &str) {
    println!("  {} {}", "→".cyan(), message.dimmed());
}

/// Print a formatted error message to stderr.
pub fn error(message: &str) {
    let term = Term::stderr();
    let _ = term.write_line(&format!("{} {}", "error:".red().bold(), message));
}

/// Create a clean spinner for short operations.
pub fn spinner(message: &str) -> ProgressBar {
    let pb = ProgressBar::new_spinner();
    pb.set_style(
        ProgressStyle::with_template("  {spinner:.cyan} {msg}")
            .unwrap_or_else(|_| ProgressStyle::default_spinner()),
    );
    pb.set_message(message.to_string());
    pb.enable_steady_tick(Duration::from_millis(80));
    pb
}
