mod args;
mod scan;
mod sys;

use std::env;
use std::thread;
use std::thread::JoinHandle;
use std::sync::{Arc, Mutex};

use crate::args::{/*Arguments,*/ parse_arguments};
use crate::scan::{PortState, scan_port};

struct Counter {
    closed: u32,
    filtered: u32,
    errors: u32,
    open: Vec<u16>
}

fn main() {

    let args: Vec<String> = env::args().collect(); // inline command

    let arguments = parse_arguments(args);

    println!("Scan report for {}.{}.{}.{}", arguments.ip[0], arguments.ip[1], arguments.ip[2], arguments.ip[3]);

    let mut handle: Vec<JoinHandle<()>>= vec![];
    let current_port = Arc::new(Mutex::new(arguments.ports[0] as u32));

    let counter = Arc::new(Mutex::new(Counter {
        closed: 0,
        filtered: 0,
        errors:  0,
        open: vec![]
    }));

    for _i in 0..arguments.threads {
        let current_port = Arc::clone(&current_port);
        let counter = Arc::clone(&counter);
        let _ = handle.push_mut(thread::spawn(move || {
        loop {

            let check_port = {let mut num = {current_port.lock().unwrap()};
                if *num > arguments.ports[1] as u32 {
                    break
                }
                let temp = *num as u16;
                *num += 1;
                temp
            };

        let res_scan = scan_port(arguments.ip, check_port, arguments.timeout);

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
