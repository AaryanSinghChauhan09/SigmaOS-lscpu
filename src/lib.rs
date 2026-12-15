//! SigmaOS-lscpu — lscpu(1)-compatible CPU information reporter.
//!
//! Parses `/proc/cpuinfo` (parameterizable) plus `/sys/devices/system/cpu`
//! topology to report architecture, model, cores, threads, sockets,
//! NUMA, caches, and flags.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::Path;

/// Errors raised by this component.
#[derive(Debug, thiserror::Error)]
pub enum ComponentError {
    /// I/O failure.
    #[error("{0}")]
    Io(#[from] io::Error),
    /// Parse failure.
    #[error("{0}")]
    Parse(String),
}

/// Result alias.
pub type ComponentResult<T> = Result<T, ComponentError>;

/// Parsed CPU inventory.
#[derive(Debug, Clone, Default)]
pub struct CpuInfo {
    /// Architecture (`uname -m` style).
    pub architecture: String,
    /// CPU op-mode(s).
    pub op_modes: Vec<String>,
    /// Byte order.
    pub byte_order: String,
    /// CPU(s) count (threads).
    pub cpus: usize,
    /// Online CPUs.
    pub online_cpus: usize,
    /// Model name.
    pub model_name: String,
    /// Model family / model / stepping.
    pub model_family: String,
    /// Model number.
    pub model: String,
    /// Stepping.
    pub stepping: String,
    /// CPU MHz (max observed).
    pub mhz: String,
    /// CPU(s) scaling MHz.
    pub scaling_mhz: String,
    /// Cache sizes.
    pub l1d_cache: String,
    /// L1i cache size.
    pub l1i_cache: String,
    /// L2 cache size.
    pub l2_cache: String,
    /// L3 cache size.
    pub l3_cache: String,
    /// NUMA node count.
    pub numa_nodes: usize,
    /// NUMA node0 CPU(s).
    pub numa_node0_cpus: String,
    /// Socket count.
    pub sockets: usize,
    /// Core(s) per socket.
    pub cores_per_socket: usize,
    /// Thread(s) per core.
    pub threads_per_core: usize,
    /// CPU max/min MHz.
    pub cpu_max_mhz: String,
    /// CPU min MHz.
    pub cpu_min_mhz: String,
    /// Vulnerabilities list.
    pub vulnerabilities: Vec<String>,
    /// Flags set.
    pub flags: BTreeSet<String>,
    /// Hypervisor vendor.
    pub hypervisor_vendor: String,
    /// Virtualization type.
    pub virtualization: String,
}

fn read_trim(path: &Path) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn read_u64(path: &Path) -> Option<u64> {
    read_trim(path)?.parse().ok()
}

/// Parse `/proc/cpuinfo` text.
pub fn parse_cpuinfo(text: &str) -> CpuInfo {
    let mut info = CpuInfo::default();
    // Split into per-processor blocks on blank lines.
    let mut blocks: Vec<BTreeMap<String, String>> = Vec::new();
    let mut cur: BTreeMap<String, String> = BTreeMap::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            if !cur.is_empty() {
                blocks.push(std::mem::take(&mut cur));
            }
            continue;
        }
        if let Some((k, v)) = line.split_once(':') {
            cur.insert(k.trim().to_string(), v.trim().to_string());
        }
    }
    if !cur.is_empty() {
        blocks.push(cur);
    }
    info.cpus = blocks.len();
    // Aggregate fields (first non-empty wins, except MHz = max).
    let mut mhz_max = 0.0f64;
    let mut sockets = BTreeSet::new();
    let mut core_pairs = BTreeSet::new();
    let mut cpu_cores_field = BTreeSet::new();
    let mut threads_per_core = BTreeSet::new();
    let mut models = BTreeSet::new();
    let mut families = BTreeSet::new();
    let numa_sockets: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for b in &blocks {
        let processor = b.get("processor").cloned().unwrap_or_default();
        if let Some(v) = b.get("model name").or_else(|| b.get("Model")) {
            info.model_name = v.clone();
        }
        if let Some(v) = b.get("Hardware").or_else(|| b.get("model name")) {
            if info.model_name.is_empty() {
                info.model_name = v.clone();
            }
        }
        if let Some(v) = b.get("CPU implementer") {
            let _ = v;
        }
        if let Some(v) = b.get("CPU part") {
            let _ = v;
        }
        if let Some(f) = b.get("cpu family") {
            families.insert(f.clone());
        }
        if let Some(m) = b.get("model").or_else(|| b.get("CPU part")) {
            // x86 'model' is numeric stepping info; ARM 'CPU part' is hex
            if m.chars().all(|c| c.is_ascii_digit()) || m.starts_with("0x") {
                models.insert(m.clone());
            }
        }
        if let Some(s) = b.get("stepping") {
            info.stepping = s.clone();
        }
        if let Some(bogomips) = b.get("bogomips").or_else(|| b.get("BogoMIPS")) {
            let _ = bogomips;
        }
        for key in ["cpu MHz", "clock"] {
            if let Some(v) = b.get(key) {
                if let Ok(f) = v.parse::<f64>() {
                    if f > mhz_max {
                        mhz_max = f;
                    }
                }
            }
        }
        if let Some(v) = b.get("cpu_max_freq") {
            // kHz in sysfs cpuinfo variant
            let _ = v;
        }
        if let Some(v) = b.get("siblings") {
            if let Ok(n) = v.parse::<usize>() {
                threads_per_core.insert(n); // actually threads-per-socket
            }
        }
        if let Some(v) = b.get("cpu cores").or_else(|| b.get("Core(s) per cluster")) {
            if let Ok(n) = v.parse::<usize>() {
                cpu_cores_field.insert(n);
            }
        }
        if let Some(v) = b.get("physical id").or_else(|| b.get("socket")) {
            sockets.insert(v.clone());
        }
        if let Some(v) = b.get("core id") {
            let pid = b.get("physical id").cloned().unwrap_or_default();
            core_pairs.insert(format!("{pid}:{v}"));
        }
        if let Some(v) = b.get("flags").or_else(|| b.get("Features")) {
            for f in v.split_whitespace() {
                info.flags.insert(f.to_string());
            }
        }
        if let Some(v) = b.get("bugs") {
            for f in v.split_whitespace() {
                info.flags.insert(format!("bug:{}", f));
            }
        }
        if let Some(v) = b.get("Vulnerabilities") {
            for line in v.lines() {
                for item in line.split(';') {
                    let item = item.trim();
                    if !item.is_empty() {
                        info.vulnerabilities.push(item.to_string());
                    }
                }
            }
        }
        if let Some(v) = b.get("hypervisor vendor") {
            info.hypervisor_vendor = v.clone();
        }
        if let Some(v) = b.get("Features") {
            // ARM: Features line may contain virtualization hints
            let _ = v;
        }
        // NUMA: cpuinfo doesn't have it; handled via sysfs.
        let _ = processor;
    }
    if mhz_max > 0.0 {
        info.mhz = format!("{mhz_max:.0}");
    }
    info.model_family = families.into_iter().next().unwrap_or_default();
    info.model = models.into_iter().next().unwrap_or_default();
    info.sockets = sockets.len().max(1);
    // cores per socket: cpuinfo "cpu cores" field, else distinct core ids
    info.cores_per_socket = cpu_cores_field.iter().max().copied().unwrap_or_else(|| {
        if !core_pairs.is_empty() {
            core_pairs.len() / info.sockets.max(1)
        } else {
            0
        }
    });
    // threads per core = ceil(threads-per-socket / cores-per-socket)
    let tps = threads_per_core.iter().max().copied().unwrap_or(info.cpus);
    info.threads_per_core = if info.cores_per_socket > 0 {
        tps.div_ceil(info.cores_per_socket)
    } else {
        1
    };
    info.online_cpus = info.cpus;
    let _ = numa_sockets;
    info
}

/// Enrich with sysfs topology under `sys_cpu` (e.g. `/sys/devices/system/cpu`).
pub fn enrich_sysfs(info: &mut CpuInfo, sys_cpu: &Path) {
    // online/offline
    if let Some(online) = read_trim(&sys_cpu.join("online")) {
        info.online_cpus = online
            .split(',')
            .map(|r| {
                if let Some((a, b)) = r.split_once('-') {
                    b.parse::<usize>().unwrap_or(0) - a.parse::<usize>().unwrap_or(0) + 1
                } else {
                    1
                }
            })
            .sum();
    }
    // NUMA nodes
    let possible = sys_cpu.join("possible");
    if possible.exists() {
        if let Ok(rd) = fs::read_dir(sys_cpu) {
            let nodes: BTreeSet<String> = rd
                .flatten()
                .filter_map(|e| {
                    let n = e.file_name().to_string_lossy().to_string();
                    n.strip_prefix("node")
                        .and_then(|s| s.parse::<u32>().ok())
                        .map(|_| n)
                })
                .collect();
            info.numa_nodes = nodes.len().max(1);
        }
    }
    // cpu max/min freq (kHz → MHz)
    if let Some(f) = read_u64(&sys_cpu.join("cpu0/cpufreq/cpuinfo_max_freq")) {
        info.cpu_max_mhz = format!("{}", f / 1000);
    }
    if let Some(f) = read_u64(&sys_cpu.join("cpu0/cpufreq/cpuinfo_min_freq")) {
        info.cpu_min_mhz = format!("{}", f / 1000);
    }
    if let Some(f) = read_u64(&sys_cpu.join("cpu0/cpufreq/scaling_max_freq")) {
        if info.cpu_max_mhz.is_empty() {
            info.cpu_max_mhz = format!("{}", f / 1000);
        }
    }
    // caches: /sys/devices/system/cpu/cpu0/cache/index{0,1,2,3}
    for i in 0..4 {
        let base = sys_cpu.join(format!("cpu0/cache/index{i}"));
        let level = read_trim(&base.join("level"))
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(0);
        let size_s = read_trim(&base.join("size")).unwrap_or_default();
        let (num, suffix) = size_s.split_at(
            size_s
                .find(|c: char| !c.is_ascii_digit() && c != '.')
                .unwrap_or(size_s.len()),
        );
        let num: f64 = num.parse().unwrap_or(0.0);
        let kb = match suffix {
            "K" | "KiB" => num as u64,
            "M" | "MiB" => (num * 1024.0) as u64,
            "B" => (num / 1024.0) as u64,
            _ => num as u64,
        };
        // lscpu-style: exact MiB multiples display as M, else K
        let (disp, is_m) = if kb >= 1024 && kb % 1024 == 0 {
            (kb / 1024, true)
        } else {
            (kb, false)
        };
        let field = match level {
            1 if read_trim(&base.join("type")).as_deref() == Some("Data") => {
                Some(&mut info.l1d_cache)
            }
            1 => Some(&mut info.l1i_cache),
            2 => Some(&mut info.l2_cache),
            3 => Some(&mut info.l3_cache),
            _ => None,
        };
        if let Some(slot) = field {
            *slot = if is_m {
                format!("{disp}M")
            } else {
                format!("{disp}K")
            };
        }
        let _ = i;
    }
    // NUMA node0 CPU list
    if let Some(l) = read_trim(&sys_cpu.join("node0/cpulist")) {
        info.numa_node0_cpus = l;
    }

    // architecture + byte order (host constants; lscpu is a host tool)
    info.architecture = match std::env::consts::ARCH {
        "x86_64" => "x86_64".into(),
        "aarch64" => "aarch64".into(),
        other => other.to_string(),
    };
    info.byte_order = "Little Endian".into();
    if info.architecture == "x86_64" {
        info.op_modes = vec!["32-bit".into(), "64-bit".into()];
        if info.virtualization.is_empty() {
            if info.flags.contains("svm") {
                info.virtualization = "AMD-V".into();
            } else if info.flags.contains("vmx") {
                info.virtualization = "VT-x".into();
            } else if Path::new("/sys/hypervisor").exists() {
                info.virtualization = "full".into();
            }
        }
    }
}

/// Full scan: parse cpuinfo + enrich from sysfs.
pub fn scan(cpuinfo_path: &Path, sys_cpu: &Path) -> ComponentResult<CpuInfo> {
    let text = fs::read_to_string(cpuinfo_path)?;
    let mut info = parse_cpuinfo(&text);
    enrich_sysfs(&mut info, sys_cpu);
    // byte order / op modes heuristics from flags
    if info.flags.contains("vmx") || info.flags.contains("svm") {
        info.virtualization = if info.virtualization.is_empty() {
            "VT-x".into()
        } else {
            info.virtualization
        };
    }
    Ok(info)
}
