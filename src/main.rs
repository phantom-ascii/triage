use std::thread::available_parallelism;

use sysinfo::{Disks, Gpu, Gpus, System};

enum Status {
    Ok,
    Warn,
    Fail,
}

struct Check {
    status: Status,
    name: String,
    message: String,
}

fn check_memory() -> Check {
    let mut sys = System::new_all().expect("failed");
    sys.refresh_memory();

    let mem_total_raw: u64 = sys.total_memory();
    let mem_avaialable_raw: u64 = sys.available_memory();
    let mem_used_raw: u64 = (mem_total_raw - mem_avaialable_raw).max(0);

    let mem_total: f64 = b_to_gb(mem_total_raw);
    // let mem_available: f64 = b_to_gb(mem_avaialable_raw);
    let mem_used: f64 = b_to_gb(mem_used_raw);

    let mem_percent: f64 = mem_used / mem_total * 100.0;
    let mem_status = if mem_percent >= 80.0 {
        Status::Warn
    } else {
        Status::Ok
    };
    let mem_message: String =
        format!("{mem_used :.1}GiB / {mem_total :.1}GiB used ({mem_percent :.1}%)");
    Check {
        status: mem_status,
        name: ("MEMORY ").to_string(),
        message: (mem_message),
    }
}

fn check_cpu() -> Check {
    let cpu_load = System::load_average().expect("CPU Average not found!");
    let cpu_one = cpu_load.one;
    let cpu_cores = available_parallelism().expect("Cores not found").get() as f64;
    let cpu_status = if cpu_one >= cpu_cores * 0.7 {
        Status::Warn
    } else {
        Status::Ok
    };

    let mut cpu_message: String = format!("load {cpu_one :.2} ({cpu_cores :.0} cores)");

    if cpu_one >= cpu_cores * 0.7 {
        cpu_message.push_str(" - high 1m load");
    };
    Check {
        status: cpu_status,
        name: ("CPU ").to_string(),
        message: (cpu_message),
    }
}

fn check_gpu() -> Check {
    let (gpu_status, gpu_message) = match Gpus::new_with_refreshed_list() {
        Err(_) => (Status::Fail, "gpu info not found".to_string()),
        Ok(gpus) => match gpus.iter().next() {
            None => (Status::Fail, "gpu info not found".to_string()),
            Some(gpu) => (
                Status::Ok,
                format!(
                    "{} {}",
                    gpu.vendor().unwrap_or("Unknown"),
                    gpu.model().unwrap_or("Unknown")
                ),
            ),
        },
    };

    Check {
        status: gpu_status,
        name: ("GPU ").to_string(),
        message: (gpu_message),
    }
}

fn check_disk() -> Check {
    let (disk_status, disk_message) = match Disks::new_with_refreshed_list() {
        Err(_) => (Status::Fail, "disk not found".to_string()),
        Ok(disks) => match disks.iter().next() {
            None => (Status::Fail, "disk not found".to_string()),
            Some(disk) => {
                let total_raw = disk.total_space();
                let used_raw = total_raw - disk.available_space();
                let total = b_to_gb(total_raw);
                let used = b_to_gb(used_raw);
                let percent = used / total * 100.0;
                let status = if percent >= 80.0 {
                    Status::Warn
                } else {
                    Status::Ok
                };
                let mut message: String =
                    format!("{used :.1} / {total :.1} Gib used ({percent :.1}%)");
                (status, message)
            }
        },
    };

    Check {
        status: disk_status,
        name: ("DISKS ").to_string(),
        message: (disk_message),
    }
}

fn main() {
    //mem
    let mem = check_memory();
    let mem_label = match mem.status {
        Status::Ok => "OK",
        Status::Warn => "WARN",
        Status::Fail => "FAIL",
    };
    println!("[{}] {}- {}", mem_label, mem.name, mem.message);

    //cpu
    let cpu = check_cpu();
    let cpu_label = match cpu.status {
        Status::Ok => "OK",
        Status::Warn => "WARN",
        Status::Fail => "FAIL",
    };
    println!("[{}] {}- {}", cpu_label, cpu.name, cpu.message);

    //gpu
    let gpu = check_gpu();
    let gpu_label = match gpu.status {
        Status::Ok => "OK",
        Status::Warn => "WARN",
        Status::Fail => "FAIL",
    };
    println!("[{}] {}- {}", gpu_label, gpu.name, gpu.message);

    //disks
    let disk = check_disk();
    let disk_label = match disk.status {
        Status::Ok => "OK",
        Status::Warn => "WARN",
        Status::Fail => "FAIL",
    };
    println!("[{}] {}- {}", disk_label, disk.name, disk.message);
}

fn b_to_gb(kb: u64) -> f64 {
    let mut gb = kb as f64 / 1024.0;
    gb = gb / 1024.0 / 1024.0;
    gb
}

/*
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

*/
