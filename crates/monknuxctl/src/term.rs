use std::env;
use std::io::{self, IsTerminal};

/// Pure color policy evaluator honoring `NO_COLOR`, `CLICOLOR=0`, `CLICOLOR_FORCE`,
/// `TERM=dumb`, and TTY detection.
fn should_enable_color(
    no_color: bool,
    clicolor: Option<&str>,
    clicolor_force: Option<&str>,
    term: Option<&str>,
    is_tty: bool,
) -> bool {
    if no_color {
        return false;
    }
    if clicolor == Some("0") {
        return false;
    }
    if term == Some("dumb") {
        return false;
    }
    if let Some(force) = clicolor_force
        && !force.is_empty()
        && force != "0"
    {
        return true;
    }
    is_tty
}

/// Determine whether stdout should emit ANSI colors, honoring `NO_COLOR`,
/// `CLICOLOR=0`, `CLICOLOR_FORCE`, `TERM=dumb`, and TTY detection.
pub fn colors_enabled() -> bool {
    let no_color = env::var_os("NO_COLOR").is_some();
    let clicolor = env::var("CLICOLOR").ok();
    let clicolor_force = env::var("CLICOLOR_FORCE").ok();
    let term = env::var("TERM").ok();
    should_enable_color(
        no_color,
        clicolor.as_deref(),
        clicolor_force.as_deref(),
        term.as_deref(),
        io::stdout().is_terminal(),
    )
}

fn supports_256_color() -> bool {
    env::var("COLORTERM")
        .map(|v| !v.is_empty())
        .unwrap_or(false)
        || env::var("TERM")
            .map(|t| t.contains("256color") || t.contains("truecolor") || t.contains("kitty"))
            .unwrap_or(false)
}

fn paint_with(enabled: bool, code: &str, text: &str) -> String {
    if enabled {
        format!("\x1b[{}m{}\x1b[0m", code, text)
    } else {
        text.to_string()
    }
}

fn paint(code: &str, text: &str) -> String {
    paint_with(colors_enabled(), code, text)
}

pub fn brand(text: &str) -> String {
    let code = if supports_256_color() {
        "1;38;5;208"
    } else {
        "1;33"
    };
    paint(code, text)
}

pub fn ok(text: &str) -> String {
    paint("1;32", text)
}

pub fn warn(text: &str) -> String {
    paint("1;33", text)
}

pub fn fail(text: &str) -> String {
    paint("1;31", text)
}

pub fn key(text: &str) -> String {
    paint("36", text)
}

pub fn accent(text: &str) -> String {
    paint("1;36", text)
}

pub fn dim(text: &str) -> String {
    paint("2", text)
}

pub fn bold(text: &str) -> String {
    paint("1", text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_color_policy_and_formats_deterministically() {
        assert!(should_enable_color(
            false,
            None,
            None,
            Some("xterm-256color"),
            true
        ));
        assert!(!should_enable_color(
            false,
            None,
            None,
            Some("xterm-256color"),
            false
        ));
        assert!(!should_enable_color(
            true,
            None,
            Some("1"),
            Some("xterm-256color"),
            true
        ));
        assert!(!should_enable_color(
            false,
            Some("0"),
            None,
            Some("xterm-256color"),
            true
        ));
        assert!(!should_enable_color(false, None, None, Some("dumb"), true));
        assert!(should_enable_color(
            false,
            None,
            Some("1"),
            Some("xterm"),
            false
        ));

        assert_eq!(paint_with(false, "1;32", "[ OK ]"), "[ OK ]");
        assert_eq!(
            paint_with(true, "1;32", "[ OK ]"),
            "\x1b[1;32m[ OK ]\x1b[0m"
        );
    }
}
