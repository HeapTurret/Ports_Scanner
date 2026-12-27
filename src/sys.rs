#[repr(C)]
pub struct SockAddrIn {
    pub sin_family: u16,
    pub sin_port: u16,
    pub sin_addr: u32,
    pub sin_zero: [u8; 8],
}

#[repr(C)]
pub struct Pollfd {
    pub fd: i32,
    pub events: i16,
    pub revents: i16,
}

// declare system function (in C)
unsafe extern "C" {
    pub fn socket(domain: i32, socket_type: i32, protocol: i32) -> i32;
    pub fn connect(sockfd: i32, addr: *const SockAddrIn, addrlen: u32) -> i32;
    pub fn close(fd: i32) -> i32;
    pub fn getsockname(sockfd: i32, addr: *mut SockAddrIn, addrlen: *mut u32) -> i32;
    pub fn poll(fds: *mut Pollfd, nfds: u64, timeout: i32) -> i32;
    pub fn getsockopt(
        sockfd: i32,
        level: i32,
        optname: i32,
        optval: *mut i32,
        optlen: *mut u32,
    ) -> i32;
    pub fn recv(sockfd: i32, buf: *mut u8, size: u64, flags: i32) -> i64;
    pub fn send(sockfd: i32, buf: *const u8, size: u64, flags: i32) -> i64;
}

// declare const
pub const AF_INET: i32 = 2;
pub const SOCK_STREAM: i32 = 1;
pub const ECONNREFUSED: i32 = 111;
pub const ETIMEDOUT: i32 = 110;
pub const SOCK_NONBLOCK: i32 = 2048;
pub const EINPROGRESS: i32 = 115;
pub const POLLOUT: i16 = 4;
pub const POLLIN: i16 = 1;
pub const SO_ERROR: i32 = 4;
pub const SOL_SOCKET: i32 = 1;
pub const BANNER_SIZE: u64 = 1024;
