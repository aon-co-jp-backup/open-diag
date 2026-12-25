//! Process priority: only one step above or below normal, never "realtime"
//! (which can itself break audio).

use std::process::Command;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Level {
    Below,
    Normal,
    Above,
}

#[cfg(windows)]
pub fn get(pid: u32) -> Option<Level> {
    let out = Command::new("powershell")
        .args(["-NoProfile", "-Command", &format!("(Get-Process -Id {pid}).PriorityClass")])
        .output()
        .ok()?;
    match String::from_utf8_lossy(&out.stdout).trim() {
        "BelowNormal" => Some(Level::Below),
        "Normal" => Some(Level::Normal),
        "AboveNormal" => Some(Level::Above),
        // Idle/High/RealTime were chosen by someone: leave them alone.
        _ => None,
    }
}

#[cfg(windows)]
pub fn set(pid: u32, level: Level) -> bool {
    let class = match level {
        Level::Below => "BelowNormal",
        Level::Normal => "Normal",
        Level::Above => "AboveNormal",
    };
    Command::new("powershell")
        .args(["-NoProfile", "-Command", &format!("(Get-Process -Id {pid} -ErrorAction Stop).PriorityClass='{class}'")])
        .status()
        .is_ok_and(|s| s.success())
}

#[cfg(unix)]
pub fn get(pid: u32) -> Option<Level> {
    let out = Command::new("ps").args(["-o", "ni=", "-p", &pid.to_string()]).output().ok()?;
    match String::from_utf8_lossy(&out.stdout).trim() {
        "5" => Some(Level::Below),
        "0" => Some(Level::Normal),
        "-5" => Some(Level::Above),
        _ => None,
    }
}

/// Raising priority (and restoring after lowering) needs root on Linux.
#[cfg(unix)]
pub fn set(pid: u32, level: Level) -> bool {
    let nice = match level {
        Level::Below => "5",
        Level::Normal => "0",
        Level::Above => "-5",
    };
    Command::new("renice")
        .args(["-n", nice, "-p", &pid.to_string()])
        .status()
        .is_ok_and(|s| s.success())
}
