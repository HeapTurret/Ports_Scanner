use std::io::Error;

use crate::sys::{
    AF_INET, ECONNREFUSED, ETIMEDOUT, SOCK_STREAM, SockAddrIn,
    close, connect, getsockname, socket,
};

#[derive(Debug)]
pub enum PortState {
    Open,
    Closed,
    Filtered,
}

pub fn scan_port(ip: [u8; 4], port: u16) -> Result<PortState, Error>{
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