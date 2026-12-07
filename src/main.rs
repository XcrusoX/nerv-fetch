use std::fs::File;
use std::io::{BufRead, BufReader};

fn get_cpu_model() -> String {
    if let Ok(file) = File::open("/proc/cpuinfo") {
        let reader = BufReader::new(file);
        for line in reader.lines() {
            if let Ok(l) = line {
                if l.starts_with("model name") {
                    let parts: Vec<&str> = l.split(':').collect();
                    if parts.len() > 1 {
                        return parts[1].trim().to_string();
                    }
                }
            }
        }
    }
    "RYZEN 9 5950X / KERNEL VIRTUAL".to_string()
}

fn main() {
    let cpu = get_cpu_model();

    println!("\x1b[1;36m┌────────────────────────────────────────┐\x1b[0m");
    println!(
        "\x1b[1;36m│\x1b[0m \x1b[1;31mNERV-01 // SYSTEM DIAGNOSTICS\x1b[0m         \x1b[1;36m│\x1b[0m"
    );
    println!("\x1b[1;36m├────────────────────────────────────────┤\x1b[0m");
    println!(
        "\x1b[1;36m│\x1b[0m \x1b[1;32mOS:\x1b[0m      CachyOS Linux x86_64           \x1b[1;36m│\x1b[0m"
    );
    println!(
        "\x1b[1;36m│\x1b[0m \x1b[1;33mSHELL:\x1b[0m   fish                           \x1b[1;36m│\x1b[0m"
    );
    println!(
        "\x1b[1;36m│\x1b[0m \x1b[1;34mCPU:\x1b[0m     {}                  \x1b[1;36m│\x1b[0m",
        &cpu[..std::cmp::min(cpu.len(), 20)]
    );
    println!(
        "\x1b[1;36m│\x1b[0m \x1b[1;35mMAGI:\x1b[0m    ONLINE                         \x1b[1;36m│\x1b[0m"
    );
    println!("\x1b[1;36m└────────────────────────────────────────┘\x1b[0m");
}
