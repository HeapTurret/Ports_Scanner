mod scan;
mod sys;

use std::env;
use std::process::exit;

use crate::scan::{PortState, scan_port};

fn main() {

    let args: Vec<String> = env::args().collect(); // inline command

    // check argument number
    if args.len() != 3 && args.len() != 4 {
        eprintln!("usage: ports_scanner <ip> <port_range> [timeout_ms]\nexample: ports_scanner 192.168.0.2 7990-8003 2000");
        exit(1);
    }

    let mut timeout: i32 = 1000;

    if args.len() == 4 {
        timeout = args[3].parse::<i32>().expect("Invalid timeout, expected an int");
        if timeout <= 0 {
            eprintln!("Expected a positive integer (timeout should be greater than 0)");
            exit(1);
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
    }

    println!("Scan report for {}.{}.{}.{}", ip[0], ip[1], ip[2], ip[3]);

    let mut closed: u32 = 0;
    let mut filtered: u32 = 0;
    let mut errors: u32 = 0;

    for i in port[0]..=port[1] {
        match scan_port(ip, i, timeout) {
            Ok(PortState::Open) => println!("{i}/tcp Open"),
            Ok(PortState::Closed) => closed += 1,
            Ok(PortState::Filtered) => filtered +=1,
            Err(err) => {
                match errors {
                    0 => {
                        eprintln!("{i}: {err}");
                        errors += 1
                    },
                    _ => errors += 1
                }
            }
        }
    }

    println!("{closed} closed, {filtered} filtered, {errors} errors");
}