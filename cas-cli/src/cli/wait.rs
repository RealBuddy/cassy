//! `cas wait` (cas-5495): block until a process exits or a log line appears.
//!
//! Supervisors hand-rolled `while pgrep -f X; do sleep 5; done`. `pgrep -f`
//! searches every command line, including the shell running the loop, so the
//! pattern matched its own loop and a build that finished at 11:47 AM was
//! reported "still compiling" for 90 minutes. This command names a process by
//! PID and a log by path. It never searches the process table, so it cannot
//! match itself.

use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use clap::Args;
use regex::Regex;

use crate::mcp::daemon::{pid_alive, read_pid_starttime};

const POLL: Duration = Duration::from_millis(250);

#[derive(Args, Debug, Clone)]
#[command(group(clap::ArgGroup::new("watch").required(true).args(["pid", "log"])))]
pub struct WaitArgs {
    /// Return when this process id has exited
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..=i32::MAX as i64))]
    pid: Option<u32>,
    /// Log file to read from its start; returns when a line matches --until
    #[arg(long, requires = "until")]
    log: Option<PathBuf>,
    /// Regex a log line must match; the first matching line is printed
    #[arg(long, requires = "log", value_parser = |pattern: &str| Regex::new(pattern))]
    until: Option<Regex>,
}

pub(crate) fn execute(args: &WaitArgs) -> Result<()> {
    match (args.pid, &args.log, &args.until) {
        (Some(pid), _, _) => wait_for_exit(pid),
        (None, Some(log), Some(until)) => wait_for_line(log, until),
        _ => bail!("give --pid, or --log with --until"),
    }
}

fn wait_for_exit(pid: u32) -> Result<()> {
    let Some(started) = running(pid) else {
        println!("pid {pid} is not running");
        return Ok(());
    };
    while running(pid) == Some(started) {
        std::thread::sleep(POLL);
    }
    println!("pid {pid} exited");
    Ok(())
}

/// The process's start time while it runs: `None` once it has exited, and a
/// different value if the kernel hands its PID to another process.
fn running(pid: u32) -> Option<u64> {
    (pid_alive(pid) && !zombie(pid)).then(|| read_pid_starttime(pid).unwrap_or(0))
}

/// A zombie has exited; its parent has only not collected it yet.
#[cfg(target_os = "linux")]
fn zombie(pid: u32) -> bool {
    std::fs::read_to_string(format!("/proc/{pid}/stat")).is_ok_and(|stat| {
        stat.rfind(')').and_then(|end| stat[end + 1..].trim_start().chars().next()) == Some('Z')
    })
}

#[cfg(not(target_os = "linux"))]
fn zombie(_pid: u32) -> bool {
    false
}

fn wait_for_line(log: &Path, until: &Regex) -> Result<()> {
    let mut offset = 0;
    loop {
        let mut file = std::fs::File::open(log)
            .with_context(|| format!("cannot read {}", log.display()))?;
        // A rewritten, shorter log starts over.
        if file.metadata()?.len() < offset {
            offset = 0;
        }
        file.seek(SeekFrom::Start(offset))?;
        let mut chunk = Vec::new();
        file.read_to_end(&mut chunk)?;
        // An unfinished last line is read again, whole, on the next poll.
        let complete = chunk.iter().rposition(|byte| *byte == b'\n').map_or(0, |end| end + 1);
        let text = String::from_utf8_lossy(&chunk[..complete]);
        if let Some(line) = text.lines().find(|line| until.is_match(line)) {
            println!("{line}");
            return Ok(());
        }
        offset += complete as u64;
        std::thread::sleep(POLL);
    }
}
