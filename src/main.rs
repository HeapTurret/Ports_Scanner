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
    fn getsockname(sockfd:i32, addr: *mut SockAddrIn, addrlen: *mut u32) -> i32;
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
    let mut local_addr = SockAddrIn {
        sin_family: 0,
        sin_port: 0,
        sin_addr: 0,
        sin_zero: [0; 8]
        };
    let mut addr_len: u32 = size_of::<SockAddrIn>() as u32;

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
        let res_local_addr = unsafe { getsockname(fd, &mut local_addr, &mut addr_len)};
        if res_local_addr == -1 {
            Err(Error::last_os_error())
        } 
        // TCP self-connect: the kernel picked the target port as our source port
        else if (local_addr.sin_addr == addr.sin_addr) && (local_addr.sin_port == addr.sin_port){
            Ok(PortState::Closed)
        } else {
            Ok(PortState::Open)
        }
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
        match scan_port(ip, i) {
            Ok(PortState::Open) => println!("{i}/tcp Open"),
            Ok(PortState::Closed) => closed += 1,
            Ok(PortState::Filtered) => filtered +=1,
            Err(_err) => errors += 1
        }
    }

    println!("{closed} closed, {filtered} filtered, {errors} errors");
}