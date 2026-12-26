use ondine_vm::SignalValues;
use ondine_lang::ir::SignalId;

/// Busy fraction of the aggregate CPU line between two `/proc/stat` snapshots.
pub fn cpu_used_fraction(previous: &str, current: &str) -> Option<f64> {
    let (previous_total, previous_idle) = cpu_totals(previous)?;
    let (current_total, current_idle) = cpu_totals(current)?;
    let total_delta = current_total.checked_sub(previous_total)? as f64;
    let idle_delta = current_idle.checked_sub(previous_idle)? as f64;
    if total_delta <= 0.0 {
        return None;
    }
    Some((1.0 - idle_delta / total_delta).clamp(0.0, 1.0))
}

fn cpu_totals(text: &str) -> Option<(u64, u64)> {
    let line = text.lines().find(|line| line.starts_with("cpu "))?;
    let fields: Vec<u64> = line
        .split_whitespace()
        .skip(1)
        .filter_map(|field| field.parse().ok())
        .collect();
    if fields.len() < 4 {
        return None;
    }
    let total: u64 = fields.iter().sum();
    let idle = fields[3] + fields.get(4).copied().unwrap_or(0);
    Some((total, idle))
}

pub fn mem_used_fraction(meminfo: &str) -> Option<f64> {
    let field = |name: &str| -> Option<f64> {
        meminfo
            .lines()
            .find(|line| line.starts_with(name))?
            .split_whitespace()
            .nth(1)?
            .parse::<f64>()
            .ok()
    };
    let total = field("MemTotal:")?;
    let available = field("MemAvailable:")?;
    if total <= 0.0 {
        return None;
    }
    Some((1.0 - available / total).clamp(0.0, 1.0))
}

pub struct Sampler {
    previous_stat: Option<String>,
}

impl Sampler {
    pub fn new() -> Self {
        Self {
            previous_stat: None,
        }
    }

    pub fn poll(&mut self) -> SignalValues {
        let mut values = SignalValues::default();

        if let Ok(stat) = std::fs::read_to_string("/proc/stat") {
            if let Some(previous) = &self.previous_stat {
                if let Some(used) = cpu_used_fraction(previous, &stat) {
                    values.set(SignalId::CpuLoad, used);
                }
            }
            self.previous_stat = Some(stat);
        }

        if let Ok(meminfo) = std::fs::read_to_string("/proc/meminfo") {
            if let Some(used) = mem_used_fraction(&meminfo) {
                values.set(SignalId::RamUsed, used);
            }
        }

        values
    }
}

impl Default for Sampler {
    fn default() -> Self {
        Self::new()
    }
}
