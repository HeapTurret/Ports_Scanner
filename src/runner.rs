use std::sync::{Arc, Mutex};
use std::thread;
use std::thread::JoinHandle;

use crate::args::Arguments;
use crate::scan::{PortState, scan_port};

pub struct ScanReport {
    pub closed: u32,
    pub filtered: u32,
    pub errors: u32,
    pub open: Vec<u16>,
}

pub fn run_scan(args: Arguments) -> ScanReport {
    let mut handle: Vec<JoinHandle<()>> = vec![];
    let current_port = Arc::new(Mutex::new(args.ports[0] as u32));

    let report = Arc::new(Mutex::new(ScanReport {
        closed: 0,
        filtered: 0,
        errors: 0,
        open: vec![],
    }));

    for _i in 0..args.threads {
        let current_port = Arc::clone(&current_port);
        let report = Arc::clone(&report);
        let _ = handle.push_mut(thread::spawn(move || {
            loop {
                let check_port = {
                    let mut num = { current_port.lock().unwrap() };
                    if *num > args.ports[1] as u32 {
                        break;
                    }
                    let temp = *num as u16;
                    *num += 1;
                    temp
                };

                let res_scan = scan_port(args.ip, check_port, args.timeout);

                {
                    let mut c = report.lock().unwrap();
                    match res_scan {
                        Ok(PortState::Open) => c.open.push(check_port),
                        Ok(PortState::Closed) => c.closed += 1,
                        Ok(PortState::Filtered) => c.filtered += 1,
                        Err(err) => match c.errors {
                            0 => {
                                eprintln!("{check_port}: {err}");
                                c.errors += 1
                            }
                            _ => c.errors += 1,
                        },
                    }
                }
            }
        }));
    }

    for j in handle {
        j.join().unwrap();
    }

    let c = Arc::into_inner(report).unwrap();

    let mut scan_report = c.into_inner().unwrap();
    scan_report.open.sort();
    scan_report
}
