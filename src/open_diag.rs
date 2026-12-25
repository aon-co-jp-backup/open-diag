//! Pure judgement: a snapshot in, findings out.

#[derive(Debug, Default, Clone)]
pub struct Snapshot {
    pub mem_total: u64,
    pub mem_available: u64,
    pub swap_total: u64,
    pub swap_used: u64,
    pub cpu_usage: f32,
    pub cpu_temp: Option<f64>,
    pub gpu_temps: Vec<(String, f64)>,
    /// (mount point, total, available)
    pub disks: Vec<(String, u64, u64)>,
    /// Windows only: name of the active power plan is "power saver"
    pub power_saver: bool,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Kind {
    Memory,
    Swap,
    CpuBusy,
    CpuHot,
    GpuHot,
    Disk,
    PowerPlan,
}

#[derive(Debug)]
pub struct Finding {
    #[cfg_attr(not(test), allow(dead_code))]
    pub kind: Kind,
    pub message: String,
}

pub fn diagnose(s: &Snapshot) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut add = |kind, message: String| out.push(Finding { kind, message });
    if s.mem_total > 0 && s.mem_available * 100 / s.mem_total < 10 {
        add(Kind::Memory, "空きメモリが10%未満: コマ落ち・音切れの原因になります。使わないアプリを閉じてください".into());
    }
    if s.swap_total > 0 && s.swap_used * 100 / s.swap_total > 50 {
        add(Kind::Swap, "スワップを半分以上使用中: 読み戻しで引っかかることがあります".into());
    }
    if s.cpu_usage > 85.0 {
        add(Kind::CpuBusy, format!("CPU使用率 {:.0}%: 下の一覧の重いプロセスを確認してください", s.cpu_usage));
    }
    if let Some(t) = s.cpu_temp.filter(|t| *t >= 90.0) {
        add(Kind::CpuHot, format!("CPU {t:.0}°C: 熱による速度低下の恐れ。冷却と埃を確認してください"));
    }
    for (name, t) in s.gpu_temps.iter().filter(|g| g.1 >= 83.0) {
        add(Kind::GpuHot, format!("GPU {name} {t:.0}°C: 熱による速度低下の恐れ"));
    }
    for (mount, total, free) in &s.disks {
        if *total > 0 && free * 100 / total < 5 {
            add(Kind::Disk, format!("{mount} の空きが5%未満: 録画やキャッシュが詰まることがあります"));
        }
    }
    if s.power_saver {
        add(Kind::PowerPlan, "電源プランが省電力: 再生中は「バランス」以上を推奨".into());
    }
    out
}

/// Software cannot remove electrical noise; these are things to check by hand.
pub const NOISE_CHECKLIST: &[&str] = &[
    "ノイズがヘッドホンだけか、録音データにも入るかを切り分ける",
    "USB DAC/オーディオI/Fは、GPUや外付けHDDと別のUSB系統に挿す",
    "音声ケーブルを電源ケーブルから離し、同じ電源タップから取る (グランドループ対策)",
    "プツプツ音は、サウンド設定の「オーディオ拡張」をオフにし、ドライバを更新する",
    "Bluetoothの途切れは、2.4GHz Wi-Fi や USB3 機器から離す",
];

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(s: &Snapshot) -> Vec<Kind> {
        diagnose(s).into_iter().map(|f| f.kind).collect()
    }

    #[test]
    fn healthy_and_unknown_give_nothing() {
        assert!(kinds(&Snapshot::default()).is_empty());
    }

    #[test]
    fn each_cause_is_reported() {
        let s = Snapshot {
            mem_total: 100,
            mem_available: 5,
            swap_total: 100,
            swap_used: 60,
            cpu_usage: 99.0,
            cpu_temp: Some(95.0),
            gpu_temps: vec![("a".into(), 90.0), ("b".into(), 40.0)],
            disks: vec![("C:".into(), 100, 2)],
            power_saver: true,
        };
        use Kind::*;
        assert_eq!(kinds(&s), [Memory, Swap, CpuBusy, CpuHot, GpuHot, Disk, PowerPlan]);
    }
}
