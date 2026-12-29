//! Lets an app run code it generates, by attaching the system debugger to it.
//!
//! On chips without TXM attaching is enough. On A15 and later with iOS 26, the app asks the
//! debugger to prepare each block of memory: it stops at `brk #0xf00d` with the order in x16.

use std::collections::HashMap;

use idevice::core_device::AppServiceClient;
use idevice::debug_proxy::DebugProxyClient;
use idevice::services::lockdown::LockdownClient;
use idevice::{IdeviceService, ReadWrite};
use serde_json::{json, Value};

use super::{failed, provider, Emit, Input, Result, Tunnel};
use crate::IosError;

const PAGE: u64 = 0x4000;
/// Packets sent before reading their answers.
const BURST: usize = 128;
const REQUEST: u32 = 0xf00d;

const X0: usize = 0;
const X1: usize = 1;
const X16: usize = 16;
const PC: usize = 32;

fn broken(what: impl std::fmt::Display) -> IosError {
    IosError::Protocol(format!("JIT: {what}"))
}

struct Debugger(DebugProxyClient<Box<dyn ReadWrite>>);

impl Debugger {
    async fn send(&mut self, packet: &str) -> Result<()> {
        let sum = packet.bytes().fold(0u8, u8::wrapping_add);
        self.0
            .send_raw(format!("${packet}#{sum:02x}").as_bytes())
            .await
            .map_err(failed("JIT"))
    }

    async fn answer(&mut self) -> Result<String> {
        self.0
            .read_response()
            .await
            .map_err(failed("JIT"))?
            .ok_or_else(|| broken("respuesta no válida"))
    }

    async fn ask(&mut self, packet: &str) -> Result<String> {
        self.send(packet).await?;
        self.answer().await
    }

    async fn order(&mut self, packet: &str) -> Result<()> {
        match self.ask(packet).await?.as_str() {
            "OK" => Ok(()),
            other => Err(broken(format!("{packet} → {other}"))),
        }
    }

    /// Rewrites the first byte of each page with itself, which makes iOS accept it as code.
    async fn prepare(&mut self, start: u64, len: u64) -> Result<()> {
        let pages: Vec<u64> = (start..start.saturating_add(len))
            .step_by(PAGE as usize)
            .collect();
        for pages in pages.chunks(BURST) {
            for page in pages {
                self.send(&format!("m{page:x},1")).await?;
            }
            let mut bytes = Vec::with_capacity(pages.len());
            for page in pages {
                let byte = self.answer().await?;
                if byte.len() != 2 {
                    return Err(broken(format!("no se pudo leer {page:x}: {byte}")));
                }
                bytes.push(byte);
            }
            for (page, byte) in pages.iter().zip(&bytes) {
                self.send(&format!("M{page:x},1:{byte}")).await?;
            }
            for page in pages {
                if self.answer().await? != "OK" {
                    return Err(broken(format!("no se pudo preparar {page:x}")));
                }
            }
        }
        Ok(())
    }
}

/// Why the app stopped, from a `T` packet.
#[derive(Debug, Default, PartialEq)]
struct Stop {
    signal: String,
    thread: String,
    registers: HashMap<usize, u64>,
}

impl Stop {
    fn parse(packet: &str) -> Option<Self> {
        let rest = packet.strip_prefix('T')?;
        let mut stop = Self {
            signal: rest.get(..2)?.into(),
            ..Self::default()
        };
        for (key, value) in rest[2..].split(';').filter_map(|p| p.split_once(':')) {
            if key == "thread" {
                stop.thread = value.into();
            } else if let (2, Ok(index)) = (key.len(), usize::from_str_radix(key, 16)) {
                stop.registers
                    .extend(little_endian(value).map(|v| (index, v)));
            }
        }
        Some(stop)
    }

    fn register(&self, index: usize) -> Result<u64> {
        self.registers
            .get(&index)
            .copied()
            .ok_or_else(|| broken(format!("falta el registro {index}")))
    }
}

fn little_endian(hex: &str) -> Option<u64> {
    u64::from_str_radix(hex, 16)
        .ok()
        .map(|n| n.swap_bytes() >> (64 - 4 * hex.len().clamp(2, 16)))
}

/// The number in a `brk` instruction.
fn breakpoint(instruction: u32) -> Option<u32> {
    (instruction & 0xFFE0_001F == 0xD420_0000).then_some((instruction >> 5) & 0xFFFF)
}

/// iPhone14,x is the A15, the first chip with TXM; iPads got it with iPad14,x.
fn needs_requests(product: &str, ios: &str) -> bool {
    let number = |s: &str| -> u32 {
        s.trim_start_matches(|c: char| c.is_ascii_alphabetic())
            .split([',', '.'])
            .next()
            .and_then(|n| n.parse().ok())
            .unwrap_or(0)
    };
    number(product) >= 14 && number(ios) >= 26
}

async fn uses_requests(udid: &str) -> Result<bool> {
    let provider = provider(udid).await?;
    let mut lockdown = LockdownClient::connect(&provider)
        .await
        .map_err(failed("JIT"))?;
    let mut value = async |key| {
        let value = lockdown.get_value(Some(key), None).await;
        value
            .map(|v| v.as_string().unwrap_or_default().to_string())
            .map_err(failed("JIT"))
    };
    Ok(needs_requests(
        &value("ProductType").await?,
        &value("ProductVersion").await?,
    ))
}

pub async fn run(udid: &str, id: &str, input: &mut Input, emit: Emit<'_>) -> Result<Value> {
    let requests = uses_requests(udid).await?;
    let mut tunnel = Tunnel::open(udid).await?;
    let mut service: AppServiceClient<Box<dyn ReadWrite>> = tunnel.connect().await?;
    let mut debugger = Debugger(tunnel.connect().await?);
    let app = service
        .launch_application(id, &[], true, true, None, None, None)
        .await
        .map_err(failed("No se pudo abrir"))?;

    let result = attach(&mut debugger, app.pid, requests, input, emit).await;
    if result.is_err() {
        // Left suspended, the app would sit there as a black screen.
        let _ = service.send_signal(app.pid, 9).await;
    }
    result
}

async fn attach(
    debugger: &mut Debugger,
    pid: u32,
    requests: bool,
    input: &mut Input,
    emit: Emit<'_>,
) -> Result<Value> {
    debugger.order("QStartNoAckMode").await?;
    debugger.0.set_ack_mode(false);
    let first = debugger.ask(&format!("vAttach;{pid:x}")).await?;
    if !first.starts_with('T') {
        return Err(broken(format!(
            "iOS no deja depurar esta app; tiene que estar instalada con tu cuenta de desarrollador ({first})"
        )));
    }
    if !requests {
        debugger.order("D").await?;
        return Ok(json!({ "message": "JIT activado" }));
    }

    emit(json!({ "message": "Abierta con JIT. La conexión sigue mientras la app lo necesite." }));
    let mut resume = "c".to_string();
    let mut blocks = 0;
    loop {
        debugger.send(&resume).await?;
        let packet = tokio::select! {
            packet = debugger.answer() => packet?,
            _ = input.recv() => {
                debugger.0.send_raw(&[3]).await.map_err(failed("JIT"))?;
                debugger.answer().await?;
                debugger.order("D").await?;
                return Ok(json!({ "message": "Depurador desconectado" }));
            }
        };
        if packet.starts_with(['W', 'X']) {
            return Ok(json!({ "message": "La app se cerró" }));
        }
        let stop = Stop::parse(&packet).ok_or_else(|| broken(&packet))?;
        let pc = stop.register(PC)?;
        let code = debugger.ask(&format!("m{pc:x},4")).await?;
        let number = little_endian(&code).and_then(|i| breakpoint(i as u32));
        if number != Some(REQUEST) {
            resume = format!("vCont;S{}:{}", stop.signal, stop.thread);
            continue;
        }
        let set = |register: usize, value: u64| {
            let value = value.swap_bytes();
            format!("P{register:x}={value:016x};thread:{};", stop.thread)
        };
        debugger.order(&set(PC, pc + 4)).await?;
        match stop.register(X16)? {
            0 => {
                debugger.order("D").await?;
                return Ok(json!({ "message": "JIT activado" }));
            }
            1 => {
                let len = stop.register(X1)?;
                let mut start = stop.register(X0)?;
                if start == 0 {
                    let address = debugger.ask(&format!("_M{len:x},rx")).await?;
                    start = u64::from_str_radix(&address, 16)
                        .map_err(|_| broken(format!("sin memoria: {address}")))?;
                }
                debugger.prepare(start, len).await?;
                debugger.order(&set(X0, start)).await?;
                blocks += 1;
                emit(json!({ "message": format!("JIT activado · {blocks} bloque(s) de memoria") }));
            }
            other => {
                return Err(broken(format!("la app pide algo no compatible ({other})")));
            }
        }
        resume = "c".into();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_stop_packet() {
        let stop = Stop::parse(
            "T05thread:1a2b;00:0040000001000000;01:0080000000000000;10:0100000000000000;20:1000000001000000;metype:6;",
        )
        .unwrap();
        assert_eq!((stop.signal.as_str(), stop.thread.as_str()), ("05", "1a2b"));
        assert_eq!(stop.register(X0).unwrap(), 0x1_0000_4000);
        assert_eq!(stop.register(X1).unwrap(), 0x8000);
        assert_eq!(stop.register(X16).unwrap(), 1);
        assert_eq!(stop.register(PC).unwrap(), 0x1_0000_0010);
        assert!(stop.register(5).is_err());
        assert_eq!(Stop::parse("W00"), None);
    }

    #[test]
    fn recognises_the_request() {
        // brk #0xf00d, as four bytes in memory order
        assert_eq!(little_endian("a0013ed4"), Some(0xD43E_01A0));
        assert_eq!(breakpoint(0xD43E_01A0), Some(REQUEST));
        assert_eq!(breakpoint(0xD503_201F), None);
    }

    #[test]
    fn knows_which_phones_need_requests() {
        assert!(needs_requests("iPhone18,1", "27.3"));
        assert!(needs_requests("iPhone14,2", "26.0"));
        assert!(!needs_requests("iPhone13,2", "27.0"));
        assert!(!needs_requests("iPhone18,1", "18.6"));
    }
}
