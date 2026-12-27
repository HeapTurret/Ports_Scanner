use std::cmp::min;
use std::process::exit;

pub struct Arguments {
    pub ip: [u8; 4],
    pub ports: [u16; 2],
    pub timeout: i32,
    pub threads: i32,
}

pub fn parse_arguments(args: Vec<String>) -> Arguments {
    // check argument number
    if args.len() < 3 {
        eprintln!(
            "usage: ports_scanner <ip> <port_range> [--timeout <ms>] [--threads <n>]\nexample: ports_scanner 192.168.0.2 7990-8003 --timeout 1500 --threads 250"
        );
        exit(1);
    }

    // list all optional arguments
    let arg_tab: [String; 2] = ["--timeout".to_string(), "--threads".to_string()];

    let mut timeout: i32 = 1000; // default timeout value
    let mut timeout_status: bool = false; // status to verify doubles
    let mut n_thread: i32 = 100; // default thread number value
    let mut thread_status: bool = false; // status to verify doubles

    // check optional arguments
    let mut data = args.iter().skip(3);
    while let Some(argument) = data.next() {
        if !arg_tab.contains(&argument) {
            eprintln!(
                "Invalid argument\nusage: ports_scanner <ip> <port_range> [--timeout <ms>] [--threads <n>]\nexample: ports_scanner 192.168.0.2 7990-8003 --timeout 1500 --threads 250"
            );
            exit(1);
        } else {
            let value = data
                .next()
                .expect("Missing value")
                .parse::<i32>()
                .expect("Expected an integer");

            if *argument == arg_tab[0] {
                if value <= 0 {
                    eprintln!("Invalid timeout: expect a positive integer");
                    exit(1);
                } else if timeout_status {
                    eprintln!("--timeout given more than once");
                    exit(1);
                }
                timeout = value;
                timeout_status = true;
            } else if *argument == arg_tab[1] {
                if (value <= 0) || (value > 1000) {
                    eprintln!("Invalid thread number: expected a number between 1 and 1000");
                    exit(1);
                } else if thread_status {
                    eprintln!("--threads given more than once");
                    exit(1);
                }
                n_thread = value;
                thread_status = true;
            }
        }
    }

    // split the ip
    let ip_split: Vec<&str> = args[1].split(".").collect();
    // check ip format
    if ip_split.len() != 4 {
        eprintln!("wrong ip format...");
        exit(1);
    }

    // split port range
    let port_split: Vec<&str> = args[2].split("-").collect();
    // check the format
    if port_split.len() != 2 {
        eprintln!("Error : expected format : '7800-8001'");
        exit(1);
    }

    // convert ip and port to usable int
    let mut ip: [u8; 4] = [0, 0, 0, 0];
    for i in 0..4 {
        ip[i] = ip_split[i]
            .parse::<u8>()
            .expect("Invalid IP, each part should be between 0 and 255");
    }

    let mut port: [u16; 2] = [0, 0];
    for i in 0..2 {
        port[i] = port_split[i]
            .parse::<u16>()
            .expect("Invalid port number, expected between 0 and 65535");
    }

    if port[0] > port[1] {
        eprintln!("Error : start port must be lower than or equal to end port");
        exit(1);
    } else {
        n_thread = min(port[1] as i32 - port[0] as i32 + 1, n_thread);
    }

    Arguments {
        ip: ip,
        ports: port,
        timeout: timeout,
        threads: n_thread,
    }
}
