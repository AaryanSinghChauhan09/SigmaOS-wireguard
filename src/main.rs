//! SigmaOS WireGuard CLI — thin front-end over the `SigmaOS-wireguard` library.
//!
//! Commands: version, status, tunnels, show [iface], up <iface>, down <iface>.
//! up/down delegate to `wg-quick` and require appropriate privileges.

use SigmaOS_wireguard::{WireGuard, WireGuardConfig};
use std::process::exit;

fn usage() -> ! {
    eprintln!("Usage: sigmaos-wireguard <command> [args]");
    eprintln!("Commands:");
    eprintln!("  version            Show wg version");
    eprintln!("  status             Show detection + tunnel dir");
    eprintln!("  tunnels            List /etc/wireguard/*.conf");
    eprintln!("  show [iface]       Show interface config (all if omitted)");
    eprintln!("  up <iface>         wg-quick up (needs root)");
    eprintln!("  down <iface>       wg-quick down (needs root)");
    exit(2);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }

    let wg = match WireGuard::detect() {
        Ok(w) => w,
        Err(e) => {
            eprintln!("wireguard: {e}");
            exit(1);
        }
    };
    let cfg = WireGuardConfig::new();

    match args[0].as_str() {
        "version" => println!("{}", wg.version().unwrap_or_else(|e| format!("error: {e}"))),
        "status" => {
            println!("wg:        {}", wg.wg_path().display());
            println!(
                "wg-quick:  {}",
                if wg.has_wg_quick() {
                    "found"
                } else {
                    "missing"
                }
            );
            println!("tunnels:   {}", cfg.config_path.display());
        }
        "tunnels" => match cfg.list_tunnels() {
            Ok(list) => {
                if list.is_empty() {
                    println!("(no tunnels in {})", cfg.config_path.display());
                }
                for p in list {
                    println!("{}", p.display());
                }
            }
            Err(e) => {
                eprintln!("error: {e}");
                exit(1);
            }
        },
        "show" => {
            let iface = args.get(1).map(String::as_str);
            match wg.show(iface) {
                Ok(out) => print!("{out}"),
                Err(e) => {
                    eprintln!("wireguard: {e}");
                    exit(1);
                }
            }
        }
        "up" | "down" => {
            let iface = args.get(1).unwrap_or_else(|| usage());
            let result = if args[0] == "up" {
                wg.up(iface)
            } else {
                wg.down(iface)
            };
            match result {
                Ok(out) => {
                    if !out.is_empty() {
                        print!("{out}");
                    }
                    println!("{} {}", args[0], iface);
                }
                Err(e) => {
                    eprintln!("wireguard: {e}");
                    exit(1);
                }
            }
        }
        _ => usage(),
    }
}
