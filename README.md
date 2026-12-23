# SigmaOS-wireguard

> SigmaOS WireGuard CLI — thin front-end over the `SigmaOS-wireguard` library

Manages WireGuard tunnels for SigmaOS: interface up/down, peer/status
inspection, and tunnel listing.

## Details

- **Kind:** binary + library (`SigmaOS-wireguard`)
- **Language:** Rust
- **Maturity:** implemented — see `COMPONENT.toml` (`status: consolidated`)
- **License:** GPL-3.0-or-later

## Build & Test

```sh
cargo build --release
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Usage

```sh
sigmaos-wireguard <status|version|show|down>
sigmaos-wireguard tunnels     # list configured tunnels
sigmaos-wireguard --help
```

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-openvpn](https://github.com/AaryanSinghChauhan09/SigmaOS-openvpn)
- [SigmaOS-tailscale](https://github.com/AaryanSinghChauhan09/SigmaOS-tailscale)
- [SigmaOS-network-config](https://github.com/AaryanSinghChauhan09/SigmaOS-network-config)
