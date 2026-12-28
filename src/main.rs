fn main() {
    let contents = std::fs::read_to_string("/proc/meminfo").expect("file not loaded");
    for line in contents.lines() {
        if line.starts_with("MemTotal") || line.starts_with("MemFree") {
            println!("{line}")
        }
    }
}
