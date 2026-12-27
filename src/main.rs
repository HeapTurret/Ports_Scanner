mod args;
mod runner;
mod scan;
mod sys;

use std::env;

use crate::args::parse_arguments;
use crate::runner::run_scan;

fn main() {
    let args: Vec<String> = env::args().collect(); // inline command

    let arguments = parse_arguments(args);

    println!(
        "Scan report for {}.{}.{}.{}",
        arguments.ip[0], arguments.ip[1], arguments.ip[2], arguments.ip[3]
    );

    let scan_report = run_scan(arguments);

    for (open_port, banner) in &scan_report.open {
        match banner {
            None => println!("{open_port}/tcp Open"),
            Some(banner) => println!("{open_port}/tcp Open {banner}"),
        }
    }

    println!(
        "{} closed, {} filtered, {} errors",
        scan_report.closed, scan_report.filtered, scan_report.errors
    );
}
