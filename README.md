# Ports_Scanner

Ports_Scanner is a tool to scan the TCP ports of a machine using its IP. This tool works on Linux talking to the kernel using hand-declared system calls.
This tool does not use any external crate.
This project is written in Rust to learn the language and how a scanner like nmap works.

## Example

```
ports_scanner 127.0.0.1 0-65535 1500

Scan report for 127.0.0.1
6463/tcp Open
8000/tcp Open
65534 closed, 0 filtered, 0 errors
```

## Installation

1. Prerequisites: 64-bit Linux, [Rust](https://rust-lang.org/)
2. Clone the repository: `git clone https://github.com/HeapTurret/Ports_Scanner.git`
3. Go into the repository: `cd ./Ports_Scanner`
4. Install: `cargo install --path .`
5. Run: `ports_scanner 127.0.0.1 0-65535 1500`


If this does not work add `~/.cargo/bin` to your path :  
```
echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> ~/.bashrc
source ~/.bashrc
```

## Usage

```
ports_scanner <ip> <port_range> [timeout_ms]
```
Example:
```
ports_scanner 127.0.0.1 0-65535 1500
```

| Argument | Spec |
| -------- | ---- |
| `<ip>`   | IPv4: 192.168.1.1|
| `<port_range>` | both bounds are included, to scan one port: `8000-8000`|
| `[timeout_ms]` | default: 1000ms, maximum wait per port |

## States

Open: a program is listening on the port  
Closed: nothing is listening on the port  
Filtered: no answer, the port might be protected (firewall)

## How it works

1. `socket`: Creates an IPv4/TCP socket, it is non-blocking so we can set a timeout
2. `connect`: Requests a connection to the target port (a `SYN` packet) and does not wait for a response
3. `poll`: Waits for the target's response (good or bad) or a timeout (`Filtered`)
4. `getsockopt`: If there's a response, tells whether the connection succeeded or why it failed
5. `getsockname`: Gives the address (IP and port) used by the socket to communicate with the target, helps find [ghost ports](#ghost-ports)
6. `close`: Closes the socket, without it, a complete scan would run out of file descriptors (check your own limit with `ulimit -n`)

## Ghost ports
When running on my own computer I encountered Open ports that shouldn't be.  
The kernel selects a temporary port as the source port and sometimes it is the port that is currently tested. The socket connects to itself. To fix that I compare the local address and the target address (for both IP and port), if they are the same we are on a "ghost port" and we count it as "Closed".    
- Before the fix: about 1 ghost port per complete scan
- After: No ghost port for 10 complete scans in a row

## Limits

This tool only works on IPv4 for TCP and on a 64-bit Linux kernel. It tests the ports one by one so it can be quite long to scan an entire machine (with a timeout of 1000ms it takes 18 hours and 12 minutes if all ports are behind a firewall).
Currently developing a way to test several ports at one time.

## Warning

Only use this tool on authorized machines and environments.  
Do not use this tool to scan public, school or unknown networks or machines without permission.  
You can test this tool on your own hardware or network or on dedicated machines on [Root-Me](https://www.root-me.org) or [TryHackMe](https://tryhackme.com/).

## License

Copyright (C) 2026 Matthieu Cleyet-Merle

This project is licensed under the [GNU GPL v3.0 or later](LICENSE).
