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

    let used = total - available;
    println!("Your Total used RAM: {used}");
}
