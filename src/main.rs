mod open_diag;
mod priority;

use priority::Level;
use std::{path::PathBuf, process::Command, thread::sleep, time::Duration};
use sysinfo::{Disks, ProcessesToUpdate, System};

const USAGE: &str = "open-diag check               診断 (何も変更しない)
open-diag watch [秒]          繰り返し診断
open-diag boost <PID> [--calm] 再生アプリを優先。--calm は重い他プロセスを一段下げる。Enterで元に戻す
open-diag restore             異常終了後に優先度を元に戻す
open-diag run -- <コマンド>   優先度を一段上げて起動
open-diag noise               ノイズの確認項目";

/// Returns the snapshot and the processes using the most CPU (pid, name, % of the machine).
fn snapshot(sys: &mut System) -> (open_diag::Snapshot, Vec<(u32, String, f32)>) {
    sys.refresh_processes(ProcessesToUpdate::All, true);
    sys.refresh_cpu_usage();
    sleep(Duration::from_millis(800));
    sys.refresh_processes(ProcessesToUpdate::All, true);
    sys.refresh_cpu_usage();
    sys.refresh_memory();
    let cores = sys.cpus().len().max(1) as f32;
    let mut top: Vec<_> = sys
        .processes()
        .iter()
        .filter(|(_, p)| p.thread_kind().is_none())
        .map(|(id, p)| (id.as_u32(), p.name().to_string_lossy().into_owned(), p.cpu_usage() / cores))
        .filter(|p| p.0 != std::process::id() && p.0 > 4 && p.2 >= 5.0)
        .collect();
    top.sort_by(|a, b| b.2.total_cmp(&a.2));
    top.truncate(5);
    let s = open_diag::Snapshot {
        mem_total: sys.total_memory(),
        mem_available: sys.available_memory(),
        swap_total: sys.total_swap(),
        swap_used: sys.used_swap(),
        cpu_usage: sys.global_cpu_usage(),
        cpu_temp: x3mem::cpu::status().temp,
        gpu_temps: x3mem::power::list()
            .into_iter()
            .filter_map(|g| g.temp.map(|t| (g.name, t)))
            .collect(),
        disks: Disks::new_with_refreshed_list()
            .iter()
            .filter(|d| !d.is_removable())
            .map(|d| (d.mount_point().display().to_string(), d.total_space(), d.available_space()))
            .collect(),
        power_saver: power_saver(),
    };
    (s, top)
}

fn power_saver() -> bool {
    // The GUID of the built-in "power saver" plan is the same in every language.
    cfg!(windows)
        && Command::new("powercfg")
            .arg("/getactivescheme")
            .output()
            .is_ok_and(|o| String::from_utf8_lossy(&o.stdout).contains("a1841308-3541-4fab-bc81-f71556f20b4a"))
}

fn check(sys: &mut System) {
    let (s, top) = snapshot(sys);
    let gib = |b: u64| b as f64 / (1u64 << 30) as f64;
    println!("メモリ空き {:.1}/{:.1} GiB  CPU {:.0}%", gib(s.mem_available), gib(s.mem_total), s.cpu_usage);
    match s.cpu_temp {
        Some(t) => println!("CPU温度 {t:.0}°C"),
        None => println!("CPU温度 取得不可"),
    }
    for (n, t) in &s.gpu_temps {
        println!("GPU温度 {n} {t:.0}°C");
    }
    for (pid, name, cpu) in &top {
        println!("  重いプロセス {pid} {name} {cpu:.0}%");
    }
    let findings = open_diag::diagnose(&s);
    if findings.is_empty() {
        println!("カクツキの原因になりそうな状態は見つかりませんでした");
    }
    for f in findings {
        println!("! {}", f.message);
    }
}

fn journal() -> PathBuf {
    x3mem::power::state_dir().join("open-diag-priority.txt")
}

fn restore() {
    let Ok(text) = std::fs::read_to_string(journal()) else {
        return println!("元に戻すものはありません");
    };
    for line in text.lines() {
        let mut p = line.split(' ');
        let (Some(pid), Some(level)) = (p.next().and_then(|x| x.parse().ok()), p.next()) else {
            continue;
        };
        let level = match level {
            "Below" => Level::Below,
            "Above" => Level::Above,
            _ => Level::Normal,
        };
        if !priority::set(pid, level) {
            println!("PID {pid} は戻せませんでした (終了済みか権限不足)");
        }
    }
    let _ = std::fs::remove_file(journal());
    println!("優先度を元に戻しました");
}

fn boost(sys: &mut System, pid: u32, calm: bool) -> Result<(), String> {
    if journal().exists() {
        return Err("前回の変更が残っています。先に open-diag restore を実行してください".into());
    }
    let original = priority::get(pid).ok_or("このPIDは見つからないか、優先度が独自設定のため変更しません")?;
    let mut changes = vec![(pid, original, Level::Above)];
    if calm {
        for (other, _, _) in snapshot(sys).1 {
            if other != pid && priority::get(other) == Some(Level::Normal) {
                changes.push((other, Level::Normal, Level::Below));
            }
        }
    }
    // Written before any change, so a crash can always be undone.
    let saved: String = changes.iter().map(|c| format!("{} {:?}\n", c.0, c.1)).collect();
    std::fs::create_dir_all(x3mem::power::state_dir()).map_err(|e| e.to_string())?;
    std::fs::write(journal(), saved).map_err(|e| e.to_string())?;
    for (p, _, level) in &changes {
        let ok = priority::set(*p, *level);
        println!("PID {p} -> {level:?} {}", if ok { "OK" } else { "失敗 (権限不足の可能性)" });
    }
    println!("Enterで元に戻して終了します");
    let _ = std::io::stdin().read_line(&mut String::new());
    restore();
    Ok(())
}

fn run(cmd: &[String]) -> Result<(), String> {
    let (program, args) = cmd.split_first().ok_or(USAGE)?;
    let mut command = Command::new(program);
    command.args(args);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0000_8000);
    let child = command.spawn().map_err(|e| e.to_string())?;
    #[cfg(unix)]
    if !priority::set(child.id(), Level::Above) {
        println!("優先度は上げられませんでした (root権限が必要)");
    }
    println!("起動しました PID {}", child.id());
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut sys = System::new();
    let result = match args.first().map(String::as_str) {
        Some("check") => Ok(check(&mut sys)),
        Some("watch") => {
            let secs = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(10u64).max(2);
            loop {
                check(&mut sys);
                println!();
                sleep(Duration::from_secs(secs));
            }
        }
        Some("boost") => match args.get(1).and_then(|s| s.parse().ok()) {
            Some(pid) => boost(&mut sys, pid, args.iter().any(|a| a == "--calm")),
            None => Err(USAGE.into()),
        },
        Some("restore") => Ok(restore()),
        Some("run") => run(args.get(if args.get(1).is_some_and(|a| a == "--") { 2 } else { 1 }..).unwrap_or(&[])),
        Some("noise") => Ok(open_diag::NOISE_CHECKLIST.iter().for_each(|l| println!("- {l}"))),
        _ => Ok(println!("{USAGE}")),
    };
    if let Err(e) = result {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
