fn main() {
    let contents = std::fs::read_to_string("/proc/meminfo").expect("file not loaded");
    let mut total: u32 = 0;
    let mut available: u32 = 0;
    for line in contents.lines() {
        if line.starts_with("MemTotal:") {
            total = line
                .split_whitespace()
                .nth(1)
                .unwrap()
                .parse::<u32>()
                .unwrap();
        }
        if line.starts_with("MemAvailable:") {
            available = line
                .split_whitespace()
                .nth(1)
                .unwrap()
                .parse::<u32>()
                .unwrap();
        }
    }

    let used_gb = kb_to_gb(total - available);
    let total_gb = kb_to_gb(total);
    println!("Used {:.1}GB/{:.1}GB", used_gb, total_gb);
}

fn kb_to_gb(kb: u32) -> f64 {
    let mut gb = kb as f64 / 1024.0;
    gb = gb / 1024.0;
    gb
}
