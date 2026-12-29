//! Tools of Instruments that work while their connection stays open: position, simulated
//! conditions and performance.

use idevice::dvt::condition_inducer::ConditionInducerClient;
use idevice::dvt::graphics::GraphicsClient;
use idevice::dvt::location_simulation::LocationSimulationClient;
use idevice::dvt::message::AuxValue;
use idevice::dvt::remote_server::RemoteServerClient;
use idevice::ReadWrite;
use serde_json::{json, Value};

use super::{done, failed, text, to_plist, Emit, Input, Result, Tunnel};
use crate::IosError;

type Instruments = RemoteServerClient<Box<dyn ReadWrite>>;

/// Keeps the phone at the last position received, and gives back the real one at the end.
pub async fn gps(udid: &str, first: Value, input: &mut Input, emit: Emit<'_>) -> Result<Value> {
    let failed = failed("Ubicación");
    let mut server: Instruments = Tunnel::open(udid).await?.connect().await?;
    let mut location = LocationSimulationClient::new(&mut server)
        .await
        .map_err(&failed)?;
    let mut order = Some(first);
    while let Some(place) = order {
        let (Some(lat), Some(lon)) = (place["lat"].as_f64(), place["lon"].as_f64()) else {
            return Err(IosError::Protocol("Coordenadas no válidas".into()));
        };
        if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) {
            return Err(IosError::Protocol("Coordenadas no válidas".into()));
        }
        location.set(lat, lon).await.map_err(&failed)?;
        emit(json!({ "lat": lat, "lon": lon }));
        order = input.recv().await;
    }
    location.clear().await.map_err(&failed)?;
    Ok(done())
}

/// Lists the conditions, then applies each `{group, profile}` received; an empty group stops them.
pub async fn conditions(udid: &str, input: &mut Input, emit: Emit<'_>) -> Result<Value> {
    let failed = failed("Condiciones");
    let mut server: Instruments = Tunnel::open(udid).await?.connect().await?;
    let mut inducer = ConditionInducerClient::new(&mut server)
        .await
        .map_err(&failed)?;
    let groups: Vec<Value> = inducer
        .available_conditions()
        .await
        .map_err(&failed)?
        .iter()
        .map(|g| {
            let profiles: Vec<Value> = g
                .profiles
                .iter()
                .map(|p| json!({ "id": p.identifier, "about": p.description }))
                .collect();
            json!({ "id": g.identifier, "profiles": profiles })
        })
        .collect();
    emit(json!({ "groups": groups }));

    let mut active = false;
    while let Some(order) = input.recv().await {
        if active {
            inducer.disable_condition().await.map_err(&failed)?;
            active = false;
        }
        if order["group"].as_str().is_some_and(|g| !g.is_empty()) {
            let (group, profile) = (text(&order, "group")?, text(&order, "profile")?);
            inducer
                .enable_condition(group, profile)
                .await
                .map_err(&failed)?;
            active = true;
        }
        emit(json!({ "active": if active { order["profile"].clone() } else { json!("") } }));
    }
    if active {
        inducer.disable_condition().await.map_err(&failed)?;
    }
    Ok(done())
}

const PROCESS: [&str; 5] = ["pid", "name", "cpuUsage", "physFootprint", "powerScore"];
const SYSTEM: [&str; 4] = [
    "physMemSize",
    "vmFreeCount",
    "vmPurgeableCount",
    "vmExtPageCount",
];
const PAGE: f64 = 16384.0;
const SHOWN: usize = 40;

fn number(value: &plist::Value) -> f64 {
    value
        .as_real()
        .or_else(|| value.as_signed_integer().map(|n| n as f64))
        .or_else(|| value.as_unsigned_integer().map(|n| n as f64))
        .unwrap_or(0.0)
}

fn process_rows(processes: &plist::Value) -> Option<Vec<Value>> {
    let mut rows: Vec<Value> = processes
        .as_dictionary()?
        .iter()
        .filter_map(|(_, row)| {
            let row = row.as_array().filter(|r| r.len() == PROCESS.len())?;
            Some(json!({
                "pid": number(&row[0]),
                "name": row[1].as_string()?,
                "cpu": number(&row[2]),
                "memory": number(&row[3]),
                "energy": number(&row[4]),
            }))
        })
        .collect();
    let cpu = |row: &Value| row["cpu"].as_f64().unwrap_or(0.0);
    rows.sort_by(|a, b| cpu(b).total_cmp(&cpu(a)));
    rows.truncate(SHOWN);
    Some(rows)
}

/// (used, total) memory in bytes.
fn memory(system: &plist::Value) -> Option<(f64, f64)> {
    let row = system.as_array().filter(|r| r.len() == SYSTEM.len())?;
    let (total, free) = (number(&row[0]), row[1..].iter().map(number).sum::<f64>());
    Some(((total - free) * PAGE, total * PAGE))
}

/// One message carries several rows, each with a part of the sample.
fn sample(rows: &[plist::Value]) -> Value {
    let mut out = json!({});
    for row in rows.iter().filter_map(plist::Value::as_dictionary) {
        if let Some(rows) = row.get("Processes").and_then(process_rows) {
            out["processes"] = json!(rows);
        }
        if let Some((used, total)) = row.get("System").and_then(memory) {
            out["memory"] = json!(used);
            out["memory_total"] = json!(total);
        }
        let cpu = row
            .get("SystemCPUUsage")
            .and_then(plist::Value::as_dictionary);
        if let Some(load) = cpu.and_then(|cpu| cpu.get("CPU_TotalLoad")) {
            out["cpu"] = json!(number(load));
        }
    }
    out
}

pub async fn monitor(udid: &str, input: &mut Input, emit: Emit<'_>) -> Result<Value> {
    let failed = failed("Monitor");
    let mut tunnel = Tunnel::open(udid).await?;
    let mut system: Instruments = tunnel.connect().await?;
    let mut screen: Instruments = tunnel.connect().await?;
    // idevice's own client keeps only the first row of each message.
    let mut tap = system
        .make_channel("com.apple.instruments.server.services.sysmontap")
        .await
        .map_err(&failed)?;
    let config = to_plist(json!({
        "ur": 1000,
        "bm": 0,
        "procAttrs": PROCESS,
        "sysAttrs": SYSTEM,
        "cpuUsage": true,
        "physFootprint": true,
        "sampleInterval": 1_000_000_000,
    }));
    for (method, args) in [
        ("setConfig:", Some(vec![AuxValue::archived_value(config)])),
        ("start", None),
    ] {
        tap.call_method(Some(plist::Value::from(method)), args, false)
            .await
            .map_err(&failed)?;
    }
    let mut graphics = GraphicsClient::new(&mut screen).await.map_err(&failed)?;
    graphics.start_sampling(1.0).await.map_err(&failed)?;

    // Neither read may be cancelled halfway, so each one runs to its end.
    let samples = async {
        loop {
            let message = tap.read_message().await.map_err(&failed)?;
            if let Some(plist::Value::Array(rows)) = message.data {
                emit(sample(&rows));
            }
        }
    };
    let frames = async {
        loop {
            let sample = graphics.sample().await.map_err(&failed)?;
            emit(json!({ "fps": sample.fps }));
        }
    };
    tokio::select! {
        ended = samples => ended,
        ended = frames => ended,
        _ = input.recv() => Ok(done()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orders_processes_by_cpu() {
        let row = |pid: i64, name: &str, cpu: f64| json!([pid, name, cpu, 1024, 0.5]);
        let rows = [
            to_plist(json!({ "System": [100, 10, 0, 0] })),
            to_plist(
                json!({ "Processes": { "1": row(1, "idle", 0.0), "2": row(2, "busy", 40.0) } }),
            ),
        ];
        let sample = sample(&rows);
        assert_eq!(sample["processes"][0]["name"], "busy");
        assert_eq!(sample["memory"], 90.0 * PAGE);
        assert_eq!(sample["memory_total"], 100.0 * PAGE);
    }
}
