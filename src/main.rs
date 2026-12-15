//! seekr — a fast, friendly command-line search tool.
//!
//! Author: ballesteross
//! License: MIT

use std::io::{self, BufRead, Write};
use std::path::Path;
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::Parser;
use regex::{Regex, RegexBuilder};
use walkdir::WalkDir;

/// Simple ANSI colors. Disabled automatically when output is not a terminal
/// or when `--no-color` is passed.
mod paint {
    pub const RESET: &str = "\x1b[0m";
    pub const RED: &str = "\x1b[31;1m";
    pub const MAGENTA: &str = "\x1b[35m";
    pub const GREEN: &str = "\x1b[32m";
}

#[derive(Parser, Debug)]
#[command(
    name = "seekr",
    author = "ballesteross",
    version,
    about = "Fast recursive text search with colored output and regex",
    long_about = None
)]
struct Cli {
    /// Pattern to search for (treated as a regular expression)
    pattern: String,

    /// Files or directories to search. Omit to read from stdin.
    #[arg(value_name = "PATH")]
    paths: Vec<String>,

    /// Case-insensitive search
    #[arg(short, long)]
    ignore_case: bool,

    /// Treat the pattern as a fixed string, not a regex
    #[arg(short = 'F', long)]
    fixed_strings: bool,

    /// Print line numbers
    #[arg(short = 'n', long)]
    line_number: bool,

    /// Invert match: show lines that do NOT match
    #[arg(short = 'v', long)]
    invert_match: bool,

    /// Only print a count of matching lines per file
    #[arg(short = 'c', long)]
    count: bool,

    /// Disable colored output
    #[arg(long)]
    no_color: bool,

    /// Follow directories recursively (default when a path is a directory)
    #[arg(short = 'r', long, default_value_t = true)]
    recursive: bool,
}

struct Searcher {
    re: Regex,
    opts: Cli,
    use_color: bool,
    multi_source: bool,
}

impl Searcher {
    fn build(opts: Cli) -> Result<Self> {
        let pat = if opts.fixed_strings {
            regex::escape(&opts.pattern)
        } else {
            opts.pattern.clone()
        };

        let re = RegexBuilder::new(&pat)
            .case_insensitive(opts.ignore_case)
            .build()
            .with_context(|| format!("invalid pattern: {}", opts.pattern))?;

        // Color on only if stdout is a terminal and the user didn't opt out.
        let use_color = !opts.no_color && is_terminal();
        let multi_source = opts.paths.len() > 1 || opts.paths.iter().any(|p| Path::new(p).is_dir());

        Ok(Self {
            re,
            opts,
            use_color,
            multi_source,
        })
    }

    /// Returns true if any match was found across all sources.
    fn run(&self) -> Result<bool> {
        let mut found = false;
        let stdout = io::stdout();
        let mut out = stdout.lock();

        if self.opts.paths.is_empty() {
            let stdin = io::stdin();
            let reader = stdin.lock();
            found |= self.search_reader(reader, None, &mut out)?;
        } else {
            for path in &self.opts.paths {
                found |= self.search_path(Path::new(path), &mut out)?;
            }
        }
        Ok(found)
    }

    fn search_path(&self, path: &Path, out: &mut impl Write) -> Result<bool> {
        let mut found = false;
        if path.is_dir() {
            if !self.opts.recursive {
                eprintln!("seekr: {}: is a directory", path.display());
                return Ok(false);
            }
            for entry in WalkDir::new(path).into_iter().filter_map(|e| e.ok()) {
                if entry.file_type().is_file() {
                    found |= self.search_file(entry.path(), out)?;
                }
            }
        } else {
            found |= self.search_file(path, out)?;
        }
        Ok(found)
    }

    fn search_file(&self, path: &Path, out: &mut impl Write) -> Result<bool> {
        let file =
            std::fs::File::open(path).with_context(|| format!("cannot open {}", path.display()))?;
        let reader = io::BufReader::new(file);
        self.search_reader(reader, Some(&path.display().to_string()), out)
    }

    fn search_reader(
        &self,
        reader: impl BufRead,
        name: Option<&str>,
        out: &mut impl Write,
    ) -> Result<bool> {
        let mut count = 0usize;
        let mut any = false;

        for (idx, line) in reader.lines().enumerate() {
            // Skip lines that are not valid UTF-8 (binary files) gracefully.
            let line = match line {
                Ok(l) => l,
                Err(_) => continue,
            };
            let is_match = self.re.is_match(&line) ^ self.opts.invert_match;
            if !is_match {
                continue;
            }
            any = true;
            count += 1;

            if self.opts.count {
                continue;
            }
            self.print_line(out, name, idx + 1, &line)?;
        }

        if self.opts.count {
            self.print_count(out, name, count)?;
        }
        Ok(any)
    }

    fn print_count(&self, out: &mut impl Write, name: Option<&str>, n: usize) -> Result<()> {
        if let Some(name) = name {
            if self.multi_source {
                if self.use_color {
                    write!(out, "{}{}{}:", paint::MAGENTA, name, paint::RESET)?;
                } else {
                    write!(out, "{name}:")?;
                }
            }
        }
        writeln!(out, "{n}")?;
        Ok(())
    }

    fn print_line(
        &self,
        out: &mut impl Write,
        name: Option<&str>,
        lineno: usize,
        line: &str,
    ) -> Result<()> {
        if self.multi_source {
            if let Some(name) = name {
                if self.use_color {
                    write!(out, "{}{}{}:", paint::MAGENTA, name, paint::RESET)?;
                } else {
                    write!(out, "{name}:")?;
                }
            }
        }
        if self.opts.line_number {
            if self.use_color {
                write!(out, "{}{}{}:", paint::GREEN, lineno, paint::RESET)?;
            } else {
                write!(out, "{lineno}:")?;
            }
        }

        if self.use_color && !self.opts.invert_match {
            self.print_highlighted(out, line)?;
        } else {
            writeln!(out, "{line}")?;
        }
        Ok(())
    }

    /// Print a line with every match wrapped in red.
    fn print_highlighted(&self, out: &mut impl Write, line: &str) -> Result<()> {
        let mut last = 0;
        for m in self.re.find_iter(line) {
            write!(out, "{}", &line[last..m.start()])?;
            write!(
                out,
                "{}{}{}",
                paint::RED,
                &line[m.start()..m.end()],
                paint::RESET
            )?;
            last = m.end();
        }
        writeln!(out, "{}", &line[last..])?;
        Ok(())
    }
}

/// Minimal, dependency-free terminal detection for stdout.
#[cfg(windows)]
fn is_terminal() -> bool {
    use std::os::windows::io::AsRawHandle;
    // SAFETY: we only query the console mode of our own stdout handle.
    unsafe {
        let handle = io::stdout().as_raw_handle();
        let mut mode: u32 = 0;
        // GetConsoleMode returns nonzero on a real console.
        extern "system" {
            fn GetConsoleMode(h: *mut std::ffi::c_void, mode: *mut u32) -> i32;
        }
        GetConsoleMode(handle as *mut _, &mut mode) != 0
    }
}

#[cfg(not(windows))]
fn is_terminal() -> bool {
    // SAFETY: isatty just inspects a file descriptor.
    unsafe {
        extern "C" {
            fn isatty(fd: i32) -> i32;
        }
        isatty(1) == 1
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match Searcher::build(cli).and_then(|s| s.run()) {
        // grep convention: 0 = match found, 1 = no match, 2 = error
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("seekr: {e:#}");
            ExitCode::from(2)
        }
    }
}
