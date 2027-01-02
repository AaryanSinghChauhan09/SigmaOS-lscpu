#![forbid(unsafe_code)]

//! lscpu — CPU information reporter.

use sigmaos_lscpu::scan;
use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "lscpu [OPTIONS]
Display CPU architecture information.

Options:
  -a, --all        print all (same as default here)
  -b, --bytes      print sizes in bytes
  -c, --caches     show caches
  -e, --extended   extended format
  -p, --parse      parseable output (KEY=\"value\")
  -s, --sysroot    use alternate sysroot
  -y, --yaml       YAML output
  -h, --help       this help
  -V, --version    version
";

fn main() -> ExitCode {
    let mut parseable = false;
    let mut caches = false;
    for a in env::args().skip(1) {
        match a.as_str() {
            "-h" | "--help" => {
                print!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            "-V" | "--version" => {
                println!("lscpu 0.1.0 (SigmaOS)");
                return ExitCode::SUCCESS;
            }
            "-p" | "--parse" => parseable = true,
            "-c" | "--caches" => caches = true,
            "-a" | "--all" | "-b" | "--bytes" | "-e" | "--extended" | "-y" | "--yaml" => {}
            _ if a.starts_with('-') => {
                eprintln!("lscpu: invalid option: {a}");
                return ExitCode::from(1);
            }
            _ => {}
        }
    }
    let cpuinfo = PathBuf::from("/proc/cpuinfo");
    let sys_cpu = PathBuf::from("/sys/devices/system/cpu");
    let info = match scan(&cpuinfo, &sys_cpu) {
        Ok(i) => i,
        Err(e) => {
            eprintln!("lscpu: {e}");
            return ExitCode::from(1);
        }
    };
    if parseable {
        println!("Architecture: \"{}\"", info.architecture);
        println!("CPU(s): {}", info.cpus);
        println!("Model name: \"{}\"", info.model_name);
        println!("Thread(s) per core: {}", info.threads_per_core);
        println!("Core(s) per socket: {}", info.cores_per_socket);
        println!("Socket(s): {}", info.sockets);
        return ExitCode::SUCCESS;
    }
    let mut out = String::new();
    macro_rules! row {
        ($k:expr, $v:expr) => {
            if !$v.is_empty() {
                out.push_str(&format!("{}: {}\n", $k, $v));
            }
        };
    }
    row!("Architecture", info.architecture);
    row!("CPU op-mode(s)", info.op_modes.join(", "));
    row!("Byte Order", info.byte_order);
    row!("Thread(s) per core", info.threads_per_core.to_string());
    row!("Core(s) per socket", info.cores_per_socket.to_string());
    row!("Socket(s)", info.sockets.to_string());
    out.push_str(&format!("CPU(s): {}\n", info.online_cpus));
    out.push_str(&format!(
        "On-line CPU(s) list: 0-{}\n",
        info.online_cpus.saturating_sub(1)
    ));
    row!("Model name", info.model_name);
    row!("CPU family", info.model_family);
    row!("Model", info.model);
    row!("Stepping", info.stepping);
    row!("CPU MHz", info.mhz);
    row!("CPU max MHz", info.cpu_max_mhz);
    row!("CPU min MHz", info.cpu_min_mhz);
    row!("Virtualization", info.virtualization);
    row!("Hypervisor vendor", info.hypervisor_vendor);
    row!("L1d cache", info.l1d_cache);
    row!("L1i cache", info.l1i_cache);
    row!("L2 cache", info.l2_cache);
    row!("L3 cache", info.l3_cache);
    out.push_str(&format!("NUMA node(s): {}\n", info.numa_nodes));
    if !info.numa_node0_cpus.is_empty() {
        out.push_str(&format!("NUMA node0 CPU(s): {}\n", info.numa_node0_cpus));
    }
    if caches && !info.flags.is_empty() {
        let mut flags: Vec<&String> = info.flags.iter().collect();
        flags.sort();
        out.push_str(&format!(
            "Flags: {}\n",
            flags
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        ));
    }
    if !info.vulnerabilities.is_empty() {
        out.push_str("Vulnerabilities:\n");
        for v in &info.vulnerabilities {
            out.push_str(&format!("  {v}\n"));
        }
    }
    print!("{out}");
    ExitCode::SUCCESS
}
