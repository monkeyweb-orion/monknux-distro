//! Commands of optional packages (`monknuxctl harden`, `monknuxctl backup`, `monknuxctl tunnel`).
//!
//! These packages have their own releases and are never part of the images. To add one, add it to
//! `Tool` and to `Commands`, once it can be installed from the APT repository.

use anyhow::{Context, Result};
use std::ffi::OsString;
use std::io;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const PROGRAM_DIR: &str = "/usr/libexec/monknux";

/// Same as a shell when a command is not found. The programs themselves use 0 to 3.
const NOT_INSTALLED: i32 = 127;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tool {
    Harden,
    Backup,
    Tunnel,
}

impl Tool {
    /// The package, and its program in `PROGRAM_DIR`
    fn package(self) -> &'static str {
        match self {
            Tool::Harden => "monknux-harden",
            Tool::Backup => "monknux-backup",
            Tool::Tunnel => "monknux-tunnel",
        }
    }

    /// Program name shown in the help of the tool
    fn command(self) -> &'static str {
        match self {
            Tool::Harden => "monknuxctl harden",
            Tool::Backup => "monknuxctl backup",
            Tool::Tunnel => "monknuxctl tunnel",
        }
    }
}

/// Replaces this process with the tool, so that signals, the terminal, and the exit status are its
/// own. Only returns on error.
pub fn run(tool: Tool, args: &[OsString]) -> Result<()> {
    let error = exec(Path::new(PROGRAM_DIR), tool, args);
    if error.kind() == io::ErrorKind::NotFound {
        eprintln!("{}", not_installed(tool));
        std::process::exit(NOT_INSTALLED);
    }
    Err(error).with_context(|| {
        format!(
            "Could not run {}",
            program(Path::new(PROGRAM_DIR), tool).display()
        )
    })
}

fn program(dir: &Path, tool: Tool) -> PathBuf {
    dir.join(tool.package())
}

fn exec(dir: &Path, tool: Tool, args: &[OsString]) -> io::Error {
    Command::new(program(dir, tool))
        .arg0(tool.command())
        .args(args)
        .exec()
}

fn not_installed(tool: Tool) -> String {
    let package = tool.package();
    format!(
        "`{}` needs the optional package {package}, which is not installed.\n\
         To install it: sudo apt update && sudo apt install {package}",
        tool.command()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_program_is_not_found() {
        let dir = Path::new("/nonexistent/monknux");
        for tool in [Tool::Harden, Tool::Backup, Tool::Tunnel] {
            assert_eq!(exec(dir, tool, &[]).kind(), io::ErrorKind::NotFound);
        }
    }

    #[test]
    fn message_says_how_to_install() {
        let message = not_installed(Tool::Harden);
        assert!(message.contains("`monknuxctl harden`"));
        assert!(message.ends_with("sudo apt install monknux-harden"));
    }
}
