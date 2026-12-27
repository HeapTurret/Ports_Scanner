# Ports_Scanner

Ports_Scanner is a tool to scan the TCP ports of a machine using its IP and identify the services behind them. This tool works on Linux talking to the kernel using hand-declared system calls.
This tool does not use any external crate.
This project is written in Rust to learn the language and how a scanner like nmap works.

## Example

```
ports_scanner 127.0.0.1 0-65535 --timeout 1500 --threads 250

Scan report for 127.0.0.1
22/tcp Open SSH-2.0-OpenSSH_10.6
6463/tcp Open HTTP/1.1 404 Not Found
8000/tcp Open SimpleHTTP/0.6 Python/3.14.10
65533 closed, 0 filtered, 0 errors
```

## Installation

1. Prerequisites: 64-bit Linux, [Rust](https://rust-lang.org/)
2. Clone the repository: `git clone https://github.com/HeapTurret/Ports_Scanner.git`
3. Go into the repository: `cd ./Ports_Scanner`
4. Install: `cargo install --path .`
5. Run: `ports_scanner 127.0.0.1 0-65535 --timeout 1500 --threads 250`


If this does not work add `~/.cargo/bin` to your path :  
```
echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> ~/.bashrc
source ~/.bashrc
```

## Usage

```
ports_scanner <ip> <port_range> [--timeout <ms>] [--threads <n>]
```
Example:
```
ports_scanner 127.0.0.1 0-65535 --timeout 1500 --threads 250
```

| Argument | Spec |
| -------- | ---- |
| `<ip>`   | IPv4: 192.168.1.1|
| `<port_range>` | both bounds are included, to scan one port: `8000-8000`|
| `[--timeout <ms>]` | default: 1000ms, maximum wait per port |
| `[--threads <n>]`  | default: 100, maximum 1000 |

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
6. `recv`: Reads the banner sent by the program listening on the port
7. `send`: If the program does not speak first, sends an HTTP request then listens for the answer with `recv`
8. `close`: Closes the socket, without it, a complete scan would run out of file descriptors (check your own limit with `ulimit -n`)

### Scanning in parallel

Most of the time spent on a port is waiting for an answer, so several threads test different ports at the same time.

They share a single queue, like a ticket dispenser: each thread takes the next port, scans it, saves the result, then comes back for another one. A `Mutex` guarantees that no port is taken twice, and it is released before scanning so threads never wait for each other's ports.

With a fixed share per thread, one of them could get all the filtered ports while the others have nothing left to do. With a shared queue, the work balances itself.

### Service detection

When a port is open it means that there is a program listening on it. In order to know which program it is, the scanner needs to listen first because some programs speak spontaneously.  

Using `poll` the detection service waits and if there is no answer, it sends an HTTP request to ask "who is it". The scanner keeps the `Server` header if there is one, otherwise the first line.

A banner is chosen by the scanned machine, so it cannot be trusted: escape sequences could erase lines of the report or change the terminal's colors. Control characters are therefore removed before anything is displayed.


## Performance

Full scan (65536 ports) of a home router on a local network, average of 10 runs measured with [hyperfine](https://github.com/sharkdp/hyperfine):

| Threads | Time | Speedup | Memory |
| ------- | ---- | ------- | ------ |
| 4       | 28.3 s | 1x    | 3.5 MiB |
| 100 (default) | 2.08 s | 13.6x | 3.5 MiB |
| 250     | 1.26 s | 22.5x | 4.3 MiB |
| 500     | 0.86 s | 33.1x | 6.4 MiB |
| 1000    | 0.71 s | 39.9x | 11.0 MiB |

Almost every port answers here, so there is very little waiting.
>measured with v0.4.0, before service detection

## Ghost ports
When running on my own computer I encountered Open ports that shouldn't be.  
The kernel selects a temporary port as the source port and sometimes it is the port that is currently tested. The socket connects to itself. To fix that I compare the local address and the target address (for both IP and port), if they are the same we are on a "ghost port" and we count it as "Closed".    
- Before the fix: about 1 ghost port per complete scan
- After: No ghost port for 10 complete scans in a row

## Limits

This tool only works on IPv4 for TCP and on a 64-bit Linux kernel.  
A complete scan (65536 ports) takes up to 12 minutes with default settings if every port is filtered.  
Only services that speak first or understand HTTP can be identified: binary protocols like DNS or SMB are returned without a name. A non-responding service can cost up to 1s of waiting, other ports are not slowed down.  

>**Warning:** The scanner sends text to mute services, some printers just print what they get from port 9100. Ports 9100-9107 are not skipped yet.



## Warning

Only use this tool on authorized machines and environments.  
Do not use this tool to scan public, school or unknown networks or machines without permission.  
You can test this tool on your own hardware or network or on dedicated machines on [Root-Me](https://www.root-me.org) or [TryHackMe](https://tryhackme.com/).

## License

Copyright (C) 2026 Matthieu Cleyet-Merle

This project is licensed under the [GNU GPL v3.0 or later](LICENSE).
