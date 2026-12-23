use std::env;
use std::process::exit;
use std::io::Error;

#[repr(C)]
struct SockAddrIn {
    sin_family: u16,
    sin_port: u16,
    sin_addr: u32,
    sin_zero: [u8; 8]
}

// declare system function (in C)
unsafe extern "C" {
    fn socket(domain:i32, socket_type:i32, protocol:i32) -> i32;
    fn connect(sockfd:i32, addr: *const SockAddrIn, addrlen:u32) -> i32;
    fn close(fd:i32) -> i32;
}

// declare const
const AF_INET: i32 = 2;
const SOCK_STREAM: i32 = 1;
const ECONNREFUSED: i32 = 111;
const ETIMEDOUT: i32 = 110;

#[derive(Debug)]
enum PortState {
    Open,
    Closed,
    Filtered,
}

fn scan_port(ip: [u8; 4], port: u16) -> Result<PortState, Error>{
    let fd:i32 = unsafe { socket(AF_INET, SOCK_STREAM, 0) };

    if fd == -1 {
        return Err(Error::last_os_error());
    }

    let addr = SockAddrIn {
        sin_family: AF_INET as u16,
        sin_port: port.to_be(),
        sin_addr: u32::from_ne_bytes(ip),
        sin_zero: [0; 8]
        };

    // test connection (port open or not)
    let res_connect: i32 = unsafe { connect( fd, &addr, size_of::<SockAddrIn>() as u32) };
    
    let result = if res_connect == -1 {
        let err = Error::last_os_error();
        match err.raw_os_error() {
            Some(ECONNREFUSED) => Ok(PortState::Closed),
            Some(ETIMEDOUT) => Ok(PortState::Filtered),
            _ => Err(err)
        }
    } else {
        Ok(PortState::Open)
    };
    
    // close the connection
    unsafe {
        close(fd);
    }

    result
}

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

    match scan_port(ip, port) {
        Ok(state) => println!("{}.{}.{}.{} {}/tcp {:?}", ip[0], ip[1], ip[2], ip[3], port, state),
        Err(err) => eprintln!("{err}")
    }
}