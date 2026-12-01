# ip_sniffer

A multithreaded TCP port scanner written in Rust. Scans all TCP ports (`1`–`65535`) on an IPv4 or IPv6 address using a configurable thread pool and a `500ms` connection timeout per port.

## Build

```powershell
cargo build --release
```

The compiled binary will be at `target\release\ip_sniffer.exe`.

## Usage

```text
ip_sniffer.exe <IP_ADDR>
ip_sniffer.exe -j <THREADS> <IP_ADDR>
ip_sniffer.exe -h | --help
```

- `<IP_ADDR>`: Target IPv4 or IPv6 address (e.g. `127.0.0.1`, `::1`, `192.168.29.1`).
- `-j <THREADS>`: Number of worker threads to use (default: `4`, must be `> 0`).
- `-h`, `--help`: Display usage help.

## Examples

Scan a gateway/router on the local network using 1000 threads:

```powershell
ip_sniffer.exe -j 1000 192.168.29.1
```

Example output:

```text
........
53 is open
80 is open
443 is open
1900 is open
2872 is open
5068 is open
7443 is open
54321 is open
```

Scan the current machine (loopback):

```powershell
cargo run --release -- -j 1000 127.0.0.1
```

## Tests

```powershell
cargo test
```
