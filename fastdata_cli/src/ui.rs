//! Terminal presentation: colors, SQL highlighting and progress spinner.
//!
//! Decoration is emitted only to interactive terminals and honors `NO_COLOR`,
//! so piped output stays plain text.
use std::{
    env,
    io::{self, IsTerminal, Write},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::Duration,
};

const BOLD: &str = "1";
const RED: &str = "31";
const GREEN: &str = "32";
const YELLOW: &str = "33";
const MAGENTA: &str = "35";
const CYAN: &str = "36";

const KEYWORDS: &[&str] = &[
    "ADD",
    "ALTER",
    "ANY",
    "AUTOINCREMENT",
    "BLOB",
    "CHECK",
    "COLUMN",
    "CREATE",
    "DROP",
    "FROM",
    "IN",
    "INSERT",
    "INTEGER",
    "INTO",
    "KEY",
    "NOT",
    "NULL",
    "PRIMARY",
    "REAL",
    "RENAME",
    "SELECT",
    "STRICT",
    "TABLE",
    "TEXT",
    "TO",
    "UNIQUE",
];

/// Whether ANSI sequences should be written to a stream.
fn decorated(stream: &impl IsTerminal) -> bool {
    let plain = env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty())
        || env::var("TERM").is_ok_and(|t| t == "dumb");
    // The classic Windows console prints escape codes literally.
    let capable = !cfg!(windows)
        || ["WT_SESSION", "TERM", "ANSICON"]
            .iter()
            .any(|name| env::var_os(name).is_some());
    stream.is_terminal() && !plain && capable
}

fn wrap(enabled: bool, code: &str, text: &str) -> String {
    if enabled {
        format!("\x1b[{code}m{text}\x1b[0m")
    } else {
        text.to_owned()
    }
}

/// Removes control characters, so file contents cannot drive the terminal.
fn clean(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
        .collect()
}

fn out(code: &str, text: &str) -> String {
    wrap(decorated(&io::stdout()), code, &clean(text))
}

pub fn title(text: &str) {
    println!("{}", out(BOLD, text));
}

pub fn entry(name: &str, value: &str) {
    println!("  {}  {}", out(CYAN, name), clean(value));
}

pub fn success(message: &str) {
    println!("{} {}", out(GREEN, "✔"), clean(message));
}

pub fn warning(message: &str) {
    println!("{} {}", out(YELLOW, "AVISO:"), clean(message));
}

pub fn error(message: &str) {
    let label = wrap(decorated(&io::stderr()), RED, "fastdata:");
    eprintln!("{label} {}", clean(message));
}

/// Prints a SQL script with syntax highlighting.
pub fn sql(script: &str) {
    println!(
        "{}",
        highlight(&clean(script), decorated(&io::stdout())).trim_end()
    );
}

/// Colors keywords, quoted identifiers, literals and numbers; the text itself is unchanged.
fn highlight(script: &str, enabled: bool) -> String {
    let mut result = String::with_capacity(script.len() * 2);
    let mut rest = script;
    while let Some(first) = rest.chars().next() {
        let (length, code) = if first == '"' || first == '\'' {
            // Doubled quotes read as two adjacent tokens of the same color.
            let end = rest[1..].find(first).map_or(rest.len(), |i| i + 2);
            (end, Some(if first == '"' { CYAN } else { GREEN }))
        } else if first.is_ascii_alphanumeric() || first == '_' {
            let end = rest
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .unwrap_or(rest.len());
            let word = &rest[..end];
            let code = if KEYWORDS.contains(&word) {
                Some(MAGENTA)
            } else {
                first.is_ascii_digit().then_some(YELLOW)
            };
            (end, code)
        } else {
            (first.len_utf8(), None)
        };
        let token = &rest[..length];
        match code {
            Some(code) => result.push_str(&wrap(enabled, code, token)),
            None => result.push_str(token),
        }
        rest = &rest[length..];
    }
    result
}

/// Runs `work` while animating a spinner on stderr.
/// - `label`: What is being done.
/// - `work`: The operation; it runs on the calling thread.
/// - Returns: The closure result.
/// - Panics/Errors: Propagates panics from `work` after stopping the animation.
pub fn spinner<T>(label: &str, work: impl FnOnce() -> T) -> T {
    const FRAMES: [char; 10] = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];
    if !decorated(&io::stderr()) {
        return work();
    }

    /// Stops the animation even if `work` panics.
    struct Stop<'a>(&'a AtomicBool, thread::Thread);
    impl Drop for Stop<'_> {
        fn drop(&mut self) {
            self.0.store(true, Ordering::Release);
            self.1.unpark();
        }
    }

    let done = AtomicBool::new(false);
    thread::scope(|scope| {
        let animation = scope.spawn(|| {
            for frame in FRAMES.iter().cycle() {
                // Fast operations finish before anything is drawn, avoiding flicker.
                thread::park_timeout(Duration::from_millis(80));
                if done.load(Ordering::Acquire) {
                    break;
                }
                eprint!("\r{} {label}…", wrap(true, CYAN, &frame.to_string()));
                let _ = io::stderr().flush();
            }
            eprint!("\r\x1b[2K");
            let _ = io::stderr().flush();
        });
        let _stop = Stop(&done, animation.thread().clone());
        work()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highlighting_keeps_the_text_intact() {
        let sql = "CREATE TABLE \"año\" (\"id\" INTEGER CHECK (\"id\" IN (0, 1)));";
        assert_eq!(highlight(sql, false), sql);
        let colored = highlight(sql, true);
        assert!(colored.contains("\x1b[35mCREATE\x1b[0m"));
        assert!(colored.contains("\x1b[36m\"año\"\x1b[0m"));
    }

    #[test]
    fn control_characters_are_removed() {
        assert_eq!(clean("a\x1b[2Jb\r\nc"), "a[2Jb\nc");
    }
}
