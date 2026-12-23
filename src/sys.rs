#[repr(C)]
pub struct SockAddrIn {
    pub sin_family: u16,
    pub sin_port: u16,
    pub sin_addr: u32,
    pub sin_zero: [u8; 8]
}

// declare system function (in C)
unsafe extern "C" {
    pub fn socket(domain:i32, socket_type:i32, protocol:i32) -> i32;
    pub fn connect(sockfd:i32, addr: *const SockAddrIn, addrlen:u32) -> i32;
    pub fn close(fd:i32) -> i32;
    pub fn getsockname(sockfd:i32, addr: *mut SockAddrIn, addrlen: *mut u32) -> i32;
}

// declare const
pub const AF_INET: i32 = 2;
pub const SOCK_STREAM: i32 = 1;
pub const ECONNREFUSED: i32 = 111;
pub const ETIMEDOUT: i32 = 110;