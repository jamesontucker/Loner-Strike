//! This computer's address on the local network: the one friends in the same house or LAN party
//! type to join a server here, the phone page's address, HLTV's "network" address, and the
//! address the router forwards to (connect.rs).
//!
//! It used to be whatever address a UDP socket picked for 10.255.255.255, which on a machine with
//! Docker, a VPN or a VM network could be that bridge or tunnel, and a server on "This network"
//! showed 127.0.0.1 because nothing asked at all (linuxfix2-120). Now every OS reads its network
//! adapters (if-addrs: getifaddrs on Linux and macOS, GetAdaptersAddresses on Windows), drops
//! loopback, link-local, tunnels and virtual bridges, and prefers the adapter the internet goes
//! through; with no internet (an offline LAN party) a private address on a real adapter. None when
//! there's no such adapter, and the app says so instead of showing a wrong address.

use std::net::{IpAddr, Ipv4Addr};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// One adapter's IPv4 address, as the OS reports it.
#[derive(Clone, Debug)]
pub(crate) struct Adapter {
    pub name: String,
    pub ip: Ipv4Addr,
    pub up: bool,
    /// point-to-point: a VPN or dial-up tunnel
    pub p2p: bool,
}

/// Adapter names that are virtual networks, not the LAN: matched at the start of the name
/// (Linux and macOS interface names).
const VIRTUAL_PREFIXES: &[&str] = &[
    "docker", "br-", "veth", "virbr", "lxcbr", "lxdbr", "incusbr", "cni", "flannel", "cali", "weave", "podman", "kube", "vmnet", "vboxnet",
    "utun", "tun", "tap", "wg", "zt", "ppp", "ipsec", "gif", "stf", "awdl", "llw", "anpi", "bridge1", "vnic", "vmenet", "ham",
];

/// Words in an adapter's name that mean a virtual network or a VPN (Windows' friendly names:
/// "vEthernet (WSL)", "VirtualBox Host-Only Network", "VMware Network Adapter VMnet8", "Tailscale").
const VIRTUAL_WORDS: &[&str] = &[
    "virtualbox", "vmware", "hyper-v", "vethernet", "wsl", "docker", "tailscale", "zerotier", "wireguard", "vpn", "nord", "proton", "mullvad",
    "expressvpn", "surfshark", "openvpn", "cisco", "fortinet", "anyconnect", "globalprotect", "hamachi", "radmin", "loopback", "bluetooth",
    "tunnel", "pseudo",
];

fn virtual_name(name: &str) -> bool {
    let n = name.to_lowercase();
    VIRTUAL_PREFIXES.iter().any(|p| n.starts_with(p)) || VIRTUAL_WORDS.iter().any(|w| n.contains(w))
}

/// 100.64/10: carrier-grade NAT, and Tailscale's addresses
fn cgnat(ip: Ipv4Addr) -> bool {
    let o = ip.octets();
    o[0] == 100 && (64..128).contains(&o[1])
}

/// An address friends on the LAN could reach this computer on.
fn usable(a: &Adapter) -> bool {
    a.up && !a.p2p && !a.ip.is_loopback() && !a.ip.is_link_local() && !a.ip.is_unspecified() && !a.ip.is_multicast() && !a.ip.is_broadcast() && !cgnat(a.ip) && !virtual_name(&a.name)
}

/// Home networks first (192.168, then 10, then 172.16/12), then any other address on a real adapter.
fn rank(ip: Ipv4Addr) -> u8 {
    match ip.octets() {
        [192, 168, ..] => 0,
        [10, ..] => 1,
        [172, b, ..] if (16..32).contains(&b) => 2,
        _ => 3,
    }
}

/// The LAN address from the adapters and the address the internet route leaves from (None
/// offline): that one when it's on a real adapter, else the best private address on one.
pub(crate) fn pick(adapters: &[Adapter], route: Option<Ipv4Addr>) -> Option<Ipv4Addr> {
    let usable: Vec<&Adapter> = adapters.iter().filter(|a| usable(a)).collect();
    if let Some(r) = route {
        if usable.iter().any(|a| a.ip == r) {
            return Some(r);
        }
    }
    // (stable: the OS's adapter order breaks ties)
    usable.iter().min_by_key(|a| rank(a.ip)).map(|a| a.ip)
}

/// The address the internet route leaves from. Nothing is sent: a UDP socket only picks its
/// route on connect.
fn route_v4() -> Option<Ipv4Addr> {
    let s = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("1.1.1.1:53").ok()?;
    match s.local_addr().ok()?.ip() {
        IpAddr::V4(ip) => Some(ip),
        IpAddr::V6(_) => None,
    }
}

fn adapters() -> Vec<Adapter> {
    if_addrs::get_if_addrs()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|i| {
            let (up, p2p) = (i.is_oper_up(), i.is_p2p());
            match i.ip() {
                IpAddr::V4(ip) => Some(Adapter { up, p2p, name: i.name, ip }),
                IpAddr::V6(_) => None,
            }
        })
        .collect()
}

/// (the servers list and status pages ask often; adapters rarely change)
static CACHE: Mutex<Option<(Instant, Option<Ipv4Addr>)>> = Mutex::new(None);

/// This computer's address on the local network, or None when it can't tell (no network, or
/// only tunnels and virtual bridges).
pub fn lan_ipv4() -> Option<Ipv4Addr> {
    let mut c = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((at, ip)) = *c {
        if at.elapsed() < Duration::from_secs(5) {
            return ip;
        }
    }
    let ip = pick(&adapters(), route_v4());
    *c = Some((Instant::now(), ip));
    ip
}

/// lan_ipv4 as text
pub fn lan_ip() -> Option<String> {
    lan_ipv4().map(|ip| ip.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(name: &str, ip: &str) -> Adapter {
        Adapter { name: name.into(), ip: ip.parse().unwrap(), up: true, p2p: false }
    }

    #[test]
    fn picks_the_real_lan_adapter() {
        // Linux with Docker and a WireGuard VPN carrying the internet
        let linux = [a("lo", "127.0.0.1"), a("docker0", "172.17.0.1"), a("br-1a2b3c", "172.18.0.1"), a("enp3s0", "192.168.1.20"), a("wg0", "10.66.0.2")];
        assert_eq!(pick(&linux, Some("10.66.0.2".parse().unwrap())), Some("192.168.1.20".parse().unwrap()), "the VPN isn't the LAN");
        assert_eq!(pick(&linux, Some("192.168.1.20".parse().unwrap())), Some("192.168.1.20".parse().unwrap()));
        assert_eq!(pick(&linux, None), Some("192.168.1.20".parse().unwrap()), "offline LAN party: the private address on a real adapter");
        // a home server whose LAN adapter is a bridge (br0 on Unraid, Proxmox's vmbr0) is still the LAN
        let bridge = [a("lo", "127.0.0.1"), a("br0", "10.0.0.60"), a("virbr0", "192.168.122.1")];
        assert_eq!(pick(&bridge, Some("10.0.0.60".parse().unwrap())), Some("10.0.0.60".parse().unwrap()));
        // macOS: Wi-Fi, a VPN's utun, Internet Sharing's bridge100, Tailscale's CGNAT address
        let mac = [a("lo0", "127.0.0.1"), a("en0", "192.168.0.14"), a("utun4", "10.8.0.3"), a("bridge100", "192.168.64.1"), a("utun7", "100.101.102.103")];
        assert_eq!(pick(&mac, Some("10.8.0.3".parse().unwrap())), Some("192.168.0.14".parse().unwrap()));
        assert_eq!(pick(&mac, None), Some("192.168.0.14".parse().unwrap()));
        // Windows' friendly names: WSL and Hyper-V's switch, VirtualBox, and the real Ethernet
        let win = [
            a("vEthernet (WSL (Hyper-V firewall))", "172.25.144.1"),
            a("VirtualBox Host-Only Network", "192.168.56.1"),
            a("Ethernet", "10.0.0.31"),
            a("Loopback Pseudo-Interface 1", "127.0.0.1"),
        ];
        assert_eq!(pick(&win, Some("10.0.0.31".parse().unwrap())), Some("10.0.0.31".parse().unwrap()));
        assert_eq!(pick(&win, None), Some("10.0.0.31".parse().unwrap()), "VirtualBox's 192.168.56.1 isn't the LAN");
    }

    #[test]
    fn says_none_when_it_cant_tell() {
        assert_eq!(pick(&[], None), None);
        let only_virtual = [a("lo", "127.0.0.1"), a("docker0", "172.17.0.1"), a("tailscale0", "100.90.1.2"), a("eth0", "169.254.10.3")];
        assert_eq!(pick(&only_virtual, None), None, "loopback, a bridge, a tunnel and a link-local address aren't the LAN");
        let mut down = a("eth0", "192.168.1.5");
        down.up = false;
        assert_eq!(pick(&[down], None), None, "an adapter that's down");
        let mut p2p = a("vpn-office", "192.168.200.4");
        p2p.p2p = true;
        p2p.name = "ppp-office".into();
        assert_eq!(pick(&[p2p], None), None, "a point-to-point tunnel");
    }

    #[test]
    fn this_computer_is_never_loopback() {
        // whatever this machine has: never an address friends can't use
        if let Some(ip) = lan_ipv4() {
            assert!(!ip.is_loopback() && !ip.is_link_local() && !ip.is_unspecified(), "{ip}");
        }
    }
}
