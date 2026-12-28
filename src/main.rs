fn main() {
    let contents = std::fs::read_to_string("/proc/meminfo").expect("file not loaded");
    let mut total: u32 = 0;
    let mut available: u32 = 0;
    for line in contents.lines() {
        if line.starts_with("MemTotal:") {
            total = get_value(line);
        }
        if line.starts_with("MemAvailable:") {
            available = get_value(line);
        }
    }

    let used_gb = kb_to_gb(total - available);
    let total_gb = kb_to_gb(total);
    let used_percentage = used_gb / total_gb * 100.0;

    let percentage_status = percantage_status(used_percentage);
    println!(
        "Percantage Status: {percentage_status} - Percentage: {used_percentage:.1}% - Used: {used_gb :.1}GB/{total_gb :.1}GB"
    );
}

fn kb_to_gb(kb: u32) -> f64 {
    let mut gb = kb as f64 / 1024.0;
    gb = gb / 1024.0;
    gb
}

fn get_value(line: &str) -> u32 {
    line.split_whitespace()
        .nth(1)
        .unwrap()
        .parse::<u32>()
        .unwrap()
}

fn percantage_status(percantage: f64) -> &'static str {
    if percantage >= 90.0 {
        return "CRITICAL";
    } else if percantage >= 70.0 {
        return "WARNING";
    } else {
        return "OK";
    }
}
