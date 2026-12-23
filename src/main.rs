use std::env;
use std::process::exit;

fn main() {

    let args: Vec<String> = env::args().collect(); // inline command

    // check argument number
    if args.len() != 3 {
        eprintln!("this function takes 2 arguments...");
        exit(1);
    }

    // split the ip
    let ip_split: Vec<&str> = args[1].split(".").collect();
    // check ip format
    if ip_split.len() != 4 {
        eprintln!("wrong ip format...");
        exit(1);
    }

    // convert ip and port to usable int
    let mut ip: [u8; 4] = [0,0,0,0];
    for i in 0..4 {
        ip[i] = ip_split[i].parse::<u8>().expect("Invalid IP, each part should be between 0 and 255");
    }
    
    let port = args[2].parse::<u16>().expect("Invalid port number, expected between 0 and 65535");

    println!("ip : {:?}", ip);
    println!("port : {port}");
}