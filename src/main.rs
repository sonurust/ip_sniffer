use std::{env, process, thread};
use std::io::{self, Write};
use std::net::{IpAddr, SocketAddr, TcpStream};
use std::str::FromStr;
use std::sync::mpsc::{self, Sender};
use std::time::Duration;

const CONNECT_TIMEOUT: Duration = Duration::from_millis(500);

#[derive(Debug, PartialEq)]
struct Arguments {
    ipaddr: IpAddr,
    threads: u16,
}

impl Arguments {
    fn new(args: &[String]) -> Result<Arguments, &'static str> {
        if args.len() < 2 {
            return Err("not enough arguments");
        } else if args.len() > 4 {
            return Err("too many arguments");
        }

        let f = &args[1];
        if let Ok(ipaddr) = IpAddr::from_str(f) {
            if args.len() != 2 {
                return Err("too many arguments");
            }
            return Ok(Arguments { ipaddr, threads: 4 });
        }

        if f == "-h" || f == "--help" {
            if args.len() == 2 {
                println!(
                    "Usage: -j to select how many threads you want \
                    \r\n -h or --help to show this help message"
                );
                Err("help")
            } else {
                Err("too many arguments")
            }
        } else if f == "-j" {
            if args.len() != 4 {
                return Err("not enough arguments");
            }
            let threads = args[2]
                .parse::<u16>()
                .map_err(|_| "Failed to parse thread number")?;
            if threads == 0 {
                return Err("thread count must be greater than 0");
            }
            let ipaddr = IpAddr::from_str(&args[3])
                .map_err(|_| "not a valid IPAddr: must be IPv4 or IPv6")?;
            Ok(Arguments { threads, ipaddr })
        } else {
            Err("invalid arguments")
        }
    }
}

fn scan(tx: Sender<u16>, start_port: u16, addr: IpAddr, num_threads: u16) {
    let mut port = match start_port.checked_add(1) {
        Some(p) => p,
        None => return,
    };

    loop {
        let socket = SocketAddr::new(addr, port);
        if TcpStream::connect_timeout(&socket, CONNECT_TIMEOUT).is_ok() {
            print!(".");
            io::stdout().flush().unwrap();
            tx.send(port).unwrap();
        }

        match port.checked_add(num_threads) {
            Some(next_port) => port = next_port,
            None => break,
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let program = args[0].clone();
    let arguments = Arguments::new(&args).unwrap_or_else(|err| {
        if err == "help" {
            process::exit(0);
        } else {
            eprintln!("{} problem parsing arguments: {}", program, err);
            process::exit(1);
        }
    });

    let num_threads = arguments.threads;
    let addr = arguments.ipaddr;
    let (tx, rx) = mpsc::channel();
    for i in 0..num_threads {
        let tx = tx.clone();
        thread::spawn(move || {
            scan(tx, i, addr, num_threads);
        });
    }

    let mut out = vec![];
    drop(tx);
    for p in rx {
        out.push(p);
    }

    println!();
    out.sort();
    for v in out {
        println!("{} is open", v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn parse_bare_ip() {
        let parsed = Arguments::new(&args(&["ip_sniffer", "192.168.29.156"])).unwrap();
        assert_eq!(
            parsed,
            Arguments {
                ipaddr: IpAddr::from_str("192.168.29.156").unwrap(),
                threads: 4,
            }
        );
    }

    #[test]
    fn parse_threads_and_ip() {
        let parsed = Arguments::new(&args(&["ip_sniffer", "-j", "100", "192.168.29.156"])).unwrap();
        assert_eq!(
            parsed,
            Arguments {
                ipaddr: IpAddr::from_str("192.168.29.156").unwrap(),
                threads: 100,
            }
        );
    }

    #[test]
    fn parse_rejects_missing_args_for_j() {
        assert_eq!(
            Arguments::new(&args(&["ip_sniffer", "-j"])),
            Err("not enough arguments")
        );
        assert_eq!(
            Arguments::new(&args(&["ip_sniffer", "-j", "100"])),
            Err("not enough arguments")
        );
    }

    #[test]
    fn parse_rejects_zero_threads() {
        assert_eq!(
            Arguments::new(&args(&["ip_sniffer", "-j", "0", "127.0.0.1"])),
            Err("thread count must be greater than 0")
        );
    }

    #[test]
    fn parse_rejects_extra_args() {
        assert_eq!(
            Arguments::new(&args(&["ip_sniffer", "127.0.0.1", "extra"])),
            Err("too many arguments")
        );
        assert_eq!(
            Arguments::new(&args(&["ip_sniffer", "-h", "extra"])),
            Err("too many arguments")
        );
    }

    #[test]
    fn parse_help_flag() {
        assert_eq!(Arguments::new(&args(&["ip_sniffer", "-h"])), Err("help"));
        assert_eq!(Arguments::new(&args(&["ip_sniffer", "--help"])), Err("help"));
    }

    #[test]
    fn scan_detects_open_port_and_reaches_max_without_overflow() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let open_port = listener.local_addr().unwrap().port();

        let (tx, rx) = mpsc::channel();
        // Start directly at open_port - 1 with step u16::MAX so this single call only probes open_port.
        scan(tx, open_port - 1, IpAddr::from_str("127.0.0.1").unwrap(), u16::MAX);
        let found: Vec<u16> = rx.into_iter().collect();
        assert_eq!(found, vec![open_port]);
    }
}
