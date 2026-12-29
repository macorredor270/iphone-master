//! Which servers each app talks to. Only addresses and names are read, never contents.

use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::time::{Duration, Instant};

use idevice::pcapd::PcapdClient;
use idevice::IdeviceService;
use serde_json::{json, Value};

use super::{done, failed, provider, Emit, Input, Result};

const ETHERNET: usize = 14;
const TCP: u8 = 6;
const UDP: u8 = 17;
const DNS: u16 = 53;
/// A greeting longer than this is not one.
const MAX_HELLO: usize = 16 << 10;
const MAX_ROWS: usize = 300;

type Flow = (IpAddr, u16, IpAddr, u16);

struct Packet<'a> {
    protocol: u8,
    flow: Flow,
    payload: &'a [u8],
}

fn be16(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes(data.get(at..at + 2)?.try_into().ok()?))
}

impl<'a> Packet<'a> {
    fn parse(ip: &'a [u8]) -> Option<Self> {
        let (protocol, from, to, rest) = match ip.first()? >> 4 {
            4 => {
                let from: [u8; 4] = ip.get(12..16)?.try_into().ok()?;
                let to: [u8; 4] = ip.get(16..20)?.try_into().ok()?;
                let header = usize::from(ip[0] & 15) * 4;
                let ips = (Ipv4Addr::from(from).into(), Ipv4Addr::from(to).into());
                (ip[9], ips.0, ips.1, ip.get(header..)?)
            }
            6 => {
                let from: [u8; 16] = ip.get(8..24)?.try_into().ok()?;
                let to: [u8; 16] = ip.get(24..40)?.try_into().ok()?;
                let ips = (Ipv6Addr::from(from).into(), Ipv6Addr::from(to).into());
                (ip[6], ips.0, ips.1, ip.get(40..)?)
            }
            _ => return None,
        };
        let header = match protocol {
            TCP => usize::from(rest.get(12)? >> 4) * 4,
            UDP => 8,
            _ => return None,
        };
        Some(Self {
            protocol,
            flow: (from, be16(rest, 0)?, to, be16(rest, 2)?),
            payload: rest.get(header..)?,
        })
    }
}

/// The server name in a TLS greeting.
fn server_name(tls: &[u8]) -> Option<String> {
    if tls.first() != Some(&0x16) || tls.get(5) != Some(&1) {
        return None;
    }
    let mut at = 5 + 4 + 2 + 32;
    at += 1 + usize::from(*tls.get(at)?);
    at += 2 + usize::from(be16(tls, at)?);
    at += 1 + usize::from(*tls.get(at)?);
    at += 2;
    loop {
        let (kind, len) = (be16(tls, at)?, usize::from(be16(tls, at + 2)?));
        if kind == 0 {
            let len = usize::from(be16(tls, at + 7)?);
            let name = std::str::from_utf8(tls.get(at + 9..at + 9 + len)?).ok()?;
            return Some(name.to_string());
        }
        at += 4 + len;
    }
}

/// The name asked for and the addresses in a DNS answer.
fn dns_answer(data: &[u8]) -> Option<(String, Vec<IpAddr>)> {
    let (questions, answers) = (be16(data, 4)?, be16(data, 6)?);
    if questions != 1 {
        return None;
    }
    let mut at = 12;
    let mut name = String::new();
    loop {
        let len = usize::from(*data.get(at)?);
        at += 1;
        if len == 0 {
            break;
        }
        if !name.is_empty() {
            name.push('.');
        }
        name.push_str(std::str::from_utf8(data.get(at..at + len)?).ok()?);
        at += len;
    }
    at += 4;
    let mut ips = Vec::new();
    for _ in 0..answers {
        while *data.get(at)? != 0 && data[at] < 0xC0 {
            at += 1 + usize::from(data[at]);
        }
        at += if data[at] == 0 { 1 } else { 2 };
        let (kind, len) = (be16(data, at)?, usize::from(be16(data, at + 8)?));
        let value = data.get(at + 10..at + 10 + len)?;
        match (kind, len) {
            (1, 4) => ips.push(Ipv4Addr::from(<[u8; 4]>::try_from(value).ok()?).into()),
            (28, 16) => ips.push(Ipv6Addr::from(<[u8; 16]>::try_from(value).ok()?).into()),
            _ => {}
        }
        at += 10 + len;
    }
    Some((name, ips))
}

struct Row {
    bytes: u64,
    seen: u64,
}

#[derive(Default)]
struct Traffic {
    names: HashMap<IpAddr, String>,
    greetings: HashMap<Flow, Vec<u8>>,
    rows: HashMap<(String, IpAddr), Row>,
    packets: u64,
}

impl Traffic {
    fn add(&mut self, process: &str, ip: &[u8]) {
        let Some(packet) = Packet::parse(ip) else {
            return;
        };
        let (from, from_port, to, to_port) = packet.flow;
        if packet.protocol == UDP && from_port == DNS {
            if let Some((name, ips)) = dns_answer(packet.payload) {
                self.names
                    .extend(ips.into_iter().map(|ip| (ip, name.clone())));
            }
        }
        // The app's side uses a high port; the server's, a known one.
        let server = if to_port <= from_port { to } else { from };
        if server.is_loopback() || server.is_multicast() || server.is_unspecified() {
            return;
        }
        if packet.protocol == TCP && to == server {
            self.greeting(packet.flow, packet.payload);
        }
        self.packets += 1;
        let row = self
            .rows
            .entry((process.to_string(), server))
            .or_insert(Row { bytes: 0, seen: 0 });
        row.bytes += ip.len() as u64;
        row.seen = self.packets;
    }

    /// Greetings are often split over several packets.
    fn greeting(&mut self, flow: Flow, payload: &[u8]) {
        if payload.first() == Some(&0x16) && payload.get(5) == Some(&1) {
            self.greetings.insert(flow, Vec::new());
        }
        let Some(hello) = self.greetings.get_mut(&flow) else {
            return;
        };
        hello.extend_from_slice(payload);
        let name = server_name(hello);
        if name.is_some() || hello.len() > MAX_HELLO {
            self.greetings.remove(&flow);
        }
        if let Some(name) = name {
            self.names.insert(flow.2, name);
        }
    }

    /// The servers of each app, the most recent first.
    fn report(&self) -> Value {
        let mut merged: HashMap<(&str, String), Row> = HashMap::new();
        for ((process, ip), row) in &self.rows {
            let host = self.names.get(ip).cloned();
            let total = merged
                .entry((process, host.unwrap_or_else(|| ip.to_string())))
                .or_insert(Row { bytes: 0, seen: 0 });
            total.bytes += row.bytes;
            total.seen = total.seen.max(row.seen);
        }
        let mut rows: Vec<_> = merged.into_iter().collect();
        rows.sort_by_key(|(_, row)| std::cmp::Reverse(row.seen));
        rows.truncate(MAX_ROWS);
        rows.iter()
            .map(|((process, host), row)| {
                json!({ "process": process, "host": host, "bytes": row.bytes })
            })
            .collect()
    }
}

pub async fn watch(udid: &str, input: &mut Input, emit: Emit<'_>) -> Result<Value> {
    let failed = failed("Vigilante de red");
    let provider = provider(udid).await?;
    let mut client = PcapdClient::connect(&provider).await.map_err(&failed)?;
    let mut traffic = Traffic::default();
    let mut shown = Instant::now();
    loop {
        let packet = tokio::select! {
            packet = client.next_packet() => packet.map_err(&failed)?,
            _ = input.recv() => return Ok(done()),
        };
        // `ecomm` is the app a system process works for.
        let process = [&packet.ecomm, &packet.comm]
            .map(|name| name.trim_end_matches('\0'))
            .into_iter()
            .find(|name| !name.is_empty())
            .unwrap_or("Sistema");
        // idevice puts an Ethernet header on what lacks one, but not on VPN packets.
        let vpn = packet.frame_pre_length != 0 && !packet.interface_name.starts_with("pdp_ip");
        let header = if vpn {
            packet.frame_pre_length as usize
        } else {
            ETHERNET
        };
        if let Some(ip) = packet.data.get(header..) {
            traffic.add(process, ip);
        }
        if shown.elapsed() > Duration::from_secs(1) {
            emit(json!({ "rows": traffic.report() }));
            shown = Instant::now();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hello(name: &str) -> Vec<u8> {
        let len = name.len() as u16;
        let mut tls = vec![0x16, 3, 1, 0, 0, 1, 0, 0, 0, 3, 3];
        tls.extend([7; 32]);
        tls.extend([0, 0, 2, 0x13, 1, 1, 0, 0, 0]);
        tls.extend([0, 43, 0, 2, 3, 4]);
        tls.extend([0, 0]);
        tls.extend((len + 5).to_be_bytes());
        tls.extend((len + 3).to_be_bytes());
        tls.push(0);
        tls.extend(len.to_be_bytes());
        tls.extend(name.as_bytes());
        tls
    }

    fn tcp(payload: &[u8]) -> Vec<u8> {
        let mut ip = vec![0x45, 0, 0, 0, 0, 0, 0, 0, 64, TCP, 0, 0];
        ip.extend([10, 0, 0, 2, 1, 2, 3, 4]);
        ip.extend(50_000u16.to_be_bytes());
        ip.extend(443u16.to_be_bytes());
        ip.extend([0; 8]);
        ip.extend([5 << 4, 0, 0, 0, 0, 0, 0, 0]);
        ip.extend(payload);
        ip
    }

    #[test]
    fn names_a_server_from_a_split_greeting() {
        let hello = hello("example.com");
        let mut traffic = Traffic::default();
        for part in hello.chunks(hello.len() - 4) {
            traffic.add("Safari", &tcp(part));
        }
        let rows = traffic.report();
        assert_eq!(rows[0]["host"], "example.com");
        assert_eq!(rows[0]["process"], "Safari");
        assert!(traffic.greetings.is_empty());
    }

    #[test]
    fn reads_dns_answers() {
        let mut data = vec![0, 1, 0x81, 0x80, 0, 1, 0, 1, 0, 0, 0, 0];
        data.extend(b"\x07example\x03com\x00\x00\x01\x00\x01");
        data.extend([0xC0, 12, 0, 1, 0, 1, 0, 0, 0, 60, 0, 4, 1, 2, 3, 4]);
        let (name, ips) = dns_answer(&data).unwrap();
        assert_eq!(name, "example.com");
        assert_eq!(ips, [IpAddr::from([1, 2, 3, 4])]);
    }

    #[test]
    fn survives_cut_packets() {
        let whole = tcp(&hello("example.com"));
        for end in 0..whole.len() {
            Traffic::default().add("x", &whole[..end]);
            dns_answer(&whole[..end]);
            server_name(&whole[..end]);
        }
    }
}
