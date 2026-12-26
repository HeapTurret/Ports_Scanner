use std::io::Error;

use crate::sys::{
    SO_ERROR, SOL_SOCKET, POLLOUT, SOCK_NONBLOCK, EINPROGRESS, AF_INET, ECONNREFUSED, ETIMEDOUT, SOCK_STREAM, SockAddrIn, Pollfd,
    getsockopt, poll, close, connect, getsockname, socket,
};

#[derive(Debug)]
pub enum PortState {
    Open,
    Closed,
    Filtered,
}

fn check_ghost(addr: &SockAddrIn, sockfd:i32) -> Result <PortState, Error>{
    let mut local_addr = SockAddrIn {
        sin_family: 0,
        sin_port: 0,
        sin_addr: 0,
        sin_zero: [0; 8]
        };
    let mut addr_len: u32 = size_of::<SockAddrIn>() as u32;
    
    let res_local_addr = unsafe { getsockname(sockfd, &mut local_addr, &mut addr_len)};
        if res_local_addr == -1 {
            return Err(Error::last_os_error())
        }
        // TCP self-connect: the kernel picked the target port as our source port
        else if (local_addr.sin_addr == addr.sin_addr) && (local_addr.sin_port == addr.sin_port){
            return Ok(PortState::Closed)
        } else {
            return Ok(PortState::Open)
        }
}

pub fn scan_port(ip: [u8; 4], port: u16, timeout: i32) -> Result<PortState, Error>{
    
    let fd:i32 = unsafe { socket(AF_INET, SOCK_STREAM | SOCK_NONBLOCK, 0) };

    if fd == -1 {
        return Err(Error::last_os_error());
    }

    let addr = SockAddrIn {
        sin_family: AF_INET as u16,
        sin_port: port.to_be(),
        sin_addr: u32::from_ne_bytes(ip),
        sin_zero: [0; 8]
        };

    let mut poll_fd = Pollfd {
        fd: fd,
        events: POLLOUT,
        revents: 0
        };

    // test connection (port open or not)
    let res_connect: i32 = unsafe { connect( fd, &addr, size_of::<SockAddrIn>() as u32) };
    //let res_local_addr = unsafe { getsockname(fd, &mut local_addr, &mut addr_len)};
    
    let result = if res_connect == -1 {
        let err = Error::last_os_error();
        match err.raw_os_error() {
            Some(ECONNREFUSED) => Ok(PortState::Closed),
            Some(ETIMEDOUT) => Ok(PortState::Filtered),
            Some(EINPROGRESS) => {
                let poll_res: i32 = unsafe{ poll(&mut poll_fd,1,timeout)};
                match poll_res {
                    -1 => Err(Error::last_os_error()),
                    0 => Ok(PortState::Filtered),
                    _ =>  {
                        let mut answer: i32 = 0;
                        let mut optlen: u32 = size_of::<i32>() as u32;
                        let res: i32 = unsafe { getsockopt(fd, SOL_SOCKET, SO_ERROR, &mut answer, &mut optlen) };

                        if res == -1 {
                            Err(Error::last_os_error())
                        } else {
                            match answer {
                                0 => check_ghost(&addr, fd),
                                ECONNREFUSED => Ok(PortState::Closed),
                                _ => Err(Error::from_raw_os_error(answer))
                            }
                        }
                    }
                }
            }
            _ => Err(err)
        }
    } else {
        check_ghost(&addr, fd)
    };
    
    // close the connection
    unsafe {
        close(fd);
    }

    result
}