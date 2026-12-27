mod scan;
mod sys;

use std::cmp::min;
use std::env;
use std::process::exit;
use std::thread;
use std::thread::JoinHandle;
use std::sync::{Arc, Mutex};

use crate::scan::{PortState, scan_port};

struct Counter {
    closed: u32,
    filtered: u32,
    errors: u32,
    open: Vec<u16>
}

fn main() {

    let args: Vec<String> = env::args().collect(); // inline command

    // check argument number
    if args.len() < 3 {
        eprintln!("usage: ports_scanner <ip> <port_range> [--timeout <ms>] [--threads <n>]\nexample: ports_scanner 192.168.0.2 7990-8003 --timeout 1500 --threads 250");
        exit(1);
    }

    let arg_tab: [String; 2] = ["--timeout".to_string(),
                                "--threads".to_string()];

    let mut timeout: i32 = 1000;
    let mut timeout_status: bool = false;
    let mut n_thread: i32 = 100;
    let mut thread_status: bool = false;

    let mut data = args.iter().skip(3);
    while let Some(argument) = data.next() {
        if !arg_tab.contains(&argument) {
            eprintln!("Invalid argument\nusage: ports_scanner <ip> <port_range> [--timeout <ms>] [--threads <n>]\nexample: ports_scanner 192.168.0.2 7990-8003 --timeout 1500 --threads 250");
            exit(1);
        } else {
            let value = data.next().expect("Missing value").parse::<i32>().expect("Expected an integer");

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
    let mut ip: [u8; 4] = [0,0,0,0];
    for i in 0..4 {
        ip[i] = ip_split[i].parse::<u8>().expect("Invalid IP, each part should be between 0 and 255");
    }
    
    let mut port: [u16; 2] = [0,0];
    for i in 0..2 {
        port[i] = port_split[i].parse::<u16>().expect("Invalid port number, expected between 0 and 65535");
    }

    if port[0] > port[1] {
        eprintln!("Error : start port must be lower than or equal to end port");
        exit(1);
    } else {
        n_thread = min(port[1] as i32 -port[0] as i32 +1, n_thread);
    }

    println!("Scan report for {}.{}.{}.{}", ip[0], ip[1], ip[2], ip[3]);

    let mut handle: Vec<JoinHandle<()>>= vec![];
    let current_port = Arc::new(Mutex::new(port[0] as u32));

    let counter = Arc::new(Mutex::new(Counter {
        closed: 0,
        filtered: 0,
        errors:  0,
        open: vec![]
    }));

    for _i in 0..n_thread {
        let current_port = Arc::clone(&current_port);
        let counter = Arc::clone(&counter);
        let _ = handle.push_mut(thread::spawn(move || {
        loop {

            let check_port = {let mut num = {current_port.lock().unwrap()};
                if *num > port[1] as u32 {
                    break
                }
                let temp = *num as u16;
                *num += 1;
                temp
            };

        let res_scan = scan_port(ip, check_port, timeout);

        { let mut c = counter.lock().unwrap();
        match res_scan {
            Ok(PortState::Open) => c.open.push(check_port),
            Ok(PortState::Closed) => c.closed += 1,
            Ok(PortState::Filtered) => c.filtered +=1,
            Err(err) => {
                match c.errors {
                    0 => {
                        eprintln!("{check_port}: {err}");
                        c.errors += 1
                    },
                    _ => c.errors += 1
                }
            }
        }
        }
        }
        }));
    };

    for j in handle {
        j.join().unwrap();
    }

    let mut c = counter.lock().unwrap();
    c.open.sort();

    for open_port in &c.open {
        println!("{open_port}/tcp Open");
    }

    println!("{} closed, {} filtered, {} errors", c.closed, c.filtered, c.errors);
}
