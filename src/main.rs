fn main() {
    //mem
    let mem_info = std::fs::read_to_string("/proc/meminfo").expect("file not found");
    let mut mem_total_raw: u32 = 0;
    let mut mem_available_raw: u32 = 0;
    //swap is mem but built in ig
    let mut swap_total_raw: u32 = 0;
    let mut swap_free_raw: u32 = 0;

    for line in mem_info.lines() {
        if line.starts_with("MemTotal:") {
            mem_total_raw = get_value(line);
        }
        if line.starts_with("MemAvailable:") {
            mem_available_raw = get_value(line);
        }
        if line.starts_with("SwapTotal:") {
            swap_total_raw = get_value(line);
        }
        if line.starts_with("SwapFree:") {
            swap_free_raw = get_value(line);
        }
    }

    //after converision
    let mem_total = kb_to_gb(mem_total_raw);
    let mem_available = kb_to_gb(mem_available_raw);
    // let mem_used = (mem_total - mem_available).max(0.0);

    let swap_total = kb_to_gb(swap_total_raw);
    let swap_free = kb_to_gb(swap_free_raw);
    // let swap_used = (swap_total - swap_free).max(0.0);

    //cpu

    //final print
    println!(
        "MEM: {mem_available :.1}GB / {mem_total :.1}GB - SWAP: {swap_free :.1}GB / {swap_total :.1}GB"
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
