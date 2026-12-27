use std::io::Error;

use crate::sys::{
    AF_INET, BANNER_SIZE, ECONNREFUSED, EINPROGRESS, ETIMEDOUT, POLLIN, POLLOUT, Pollfd, SO_ERROR,
    SOCK_NONBLOCK, SOCK_STREAM, SOL_SOCKET, SockAddrIn, close, connect, getsockname, getsockopt,
    poll, recv, send, socket,
};

#[derive(Debug)]
pub enum PortState {
    Open(Option<String>),
    Closed,
    Filtered,
}

const HTTP_PROBE: &[u8] = b"HEAD / HTTP/1.0\r\n\r\n";

fn check_ghost(addr: &SockAddrIn, sockfd: i32, port: u16) -> Result<PortState, Error> {
    let mut local_addr = SockAddrIn {
        sin_family: 0,
        sin_port: 0,
        sin_addr: 0,
        sin_zero: [0; 8],
    };
    let mut addr_len: u32 = size_of::<SockAddrIn>() as u32;

    let res_local_addr = unsafe { getsockname(sockfd, &mut local_addr, &mut addr_len) };
    if res_local_addr == -1 {
        Err(Error::last_os_error())
    }
    // TCP self-connect: the kernel picked the target port as our source port
    else if (local_addr.sin_addr == addr.sin_addr) && (local_addr.sin_port == addr.sin_port) {
        Ok(PortState::Closed)
    } else {
        Ok(PortState::Open(
            identify_service(sockfd, port).map(|n| clean_banner(&n)),
        ))
    }
}

fn read_banner(sockfd: i32) -> Option<String> {
    let timeout: i32 = 500;
    let mut buf = [0; BANNER_SIZE as usize];
    let size = BANNER_SIZE;

    let mut poll_fd = Pollfd {
        fd: sockfd,
        events: POLLIN,
        revents: 0,
    };
    let poll_res: i32 = unsafe { poll(&mut poll_fd, 1, timeout) };

    match poll_res {
        -1 => None,
        0 => None,
        _ => {
            let res = unsafe { recv(sockfd, buf.as_mut_ptr(), size, 0) };
            if res <= 0 {
                None
            } else {
                let res = res as usize;
                let banner = &buf[0..res];
                let banner_read = String::from_utf8_lossy(banner).to_string();
                Some(banner_read)
            }
        }
    }
}

fn identify_service(sockfd: i32, port: u16) -> Option<String> {
    let banner = read_banner(sockfd);

    if banner.is_some() {
        banner
    } else {
        if (port >= 9100) && (port <= 9107) {
            banner
        } else {
            unsafe { send(sockfd, HTTP_PROBE.as_ptr(), HTTP_PROBE.len() as u64, 0) };
            read_banner(sockfd)
        }
    }
}

fn clean_banner(banner: &str) -> String {
    let mut line = banner.lines();
    let mut choice = line.next().unwrap_or("");

    for line in banner.lines() {
        if let Some(current_line) = line.strip_prefix("Server: ") {
            choice = current_line;
            break;
        }
    }
    choice.chars().filter(|c| !c.is_control()).collect()
}

pub fn scan_port(ip: [u8; 4], port: u16, timeout: i32) -> Result<PortState, Error> {
    let fd: i32 = unsafe { socket(AF_INET, SOCK_STREAM | SOCK_NONBLOCK, 0) };

    if fd == -1 {
        return Err(Error::last_os_error());
    }

    let addr = SockAddrIn {
        sin_family: AF_INET as u16,
        sin_port: port.to_be(),
        sin_addr: u32::from_ne_bytes(ip),
        sin_zero: [0; 8],
    };

    let mut poll_fd = Pollfd {
        fd: fd,
        events: POLLOUT,
        revents: 0,
    };

    // test connection (port open or not)
    let res_connect: i32 = unsafe { connect(fd, &addr, size_of::<SockAddrIn>() as u32) };

    let result = if res_connect == -1 {
        let err = Error::last_os_error();
        match err.raw_os_error() {
            Some(ECONNREFUSED) => Ok(PortState::Closed),
            Some(ETIMEDOUT) => Ok(PortState::Filtered),
            Some(EINPROGRESS) => {
                // timeout management
                let poll_res: i32 = unsafe { poll(&mut poll_fd, 1, timeout) };
                match poll_res {
                    -1 => Err(Error::last_os_error()),
                    0 => Ok(PortState::Filtered),
                    _ => {
                        let mut answer: i32 = 0;
                        let mut optlen: u32 = size_of::<i32>() as u32;
                        let res: i32 = unsafe {
                            getsockopt(fd, SOL_SOCKET, SO_ERROR, &mut answer, &mut optlen)
                        };

                        if res == -1 {
                            Err(Error::last_os_error())
                        } else {
                            match answer {
                                0 => check_ghost(&addr, fd, port),
                                ECONNREFUSED => Ok(PortState::Closed),
                                _ => Err(Error::from_raw_os_error(answer)),
                            }
                        }
                    }
                }
            }
            _ => Err(err),
        }
    } else {
        check_ghost(&addr, fd, port)
    };

    // close the connection
    unsafe {
        close(fd);
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_banner_ssh() {
        let result = clean_banner("SSH-2.0-Test\r\n");
        assert_eq!(result, "SSH-2.0-Test");
    }

    #[test]
    fn clean_banner_server() {
        let result = clean_banner("HTTP/1.0 200 OK\r\nServer: nginx\r\nDate: x\r\n\r\n");
        assert_eq!(result, "nginx");
    }

    #[test]
    fn clean_banner_first_line() {
        let result = clean_banner("HTTP/1.0 200 OK\r\nDate: x\r\n\r\n");
        assert_eq!(result, "HTTP/1.0 200 OK");
    }

    #[test]
    fn removes_escape_sequences() {
        let result = clean_banner("\x1b[31mROUGE\r\n");
        assert_eq!(result, "[31mROUGE");
    }

    #[test]
    fn removes_escape_sequences_server() {
        let result = clean_banner("HTTP/1.0 200 OK\r\nServer: \x1b[31mnginx\r\n\r\n");
        assert_eq!(result, "[31mnginx")
    }

    #[test]
    fn clean_banner_empty() {
        let result = clean_banner("");
        assert_eq!(result, "");
    }
}
