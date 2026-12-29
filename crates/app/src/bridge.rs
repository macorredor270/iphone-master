#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!(<QtQuick/QQuickItem>);
        type QQuickItem;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        // Core device & battery
        #[qproperty(bool, connected)]
        #[qproperty(bool, scanning)]
        #[qproperty(bool, paired)]
        #[qproperty(i32, device_count)]
        #[qproperty(QString, status_message)]
        #[qproperty(QString, connection_type)]
        #[qproperty(QString, device_name)]
        #[qproperty(QString, model_name)]
        #[qproperty(QString, product_type)]
        #[qproperty(QString, ios_version)]
        #[qproperty(QString, build_version)]
        #[qproperty(QString, udid)]
        #[qproperty(QString, serial_number)]
        #[qproperty(QString, cpu_arch)]
        #[qproperty(QString, hardware_model)]
        #[qproperty(i32, battery_level)]
        #[qproperty(bool, battery_charging)]
        #[qproperty(i32, battery_cycles)]
        #[qproperty(i32, battery_health)]
        #[qproperty(i32, battery_design_mah)]
        #[qproperty(i32, battery_max_mah)]
        #[qproperty(QString, battery_temp)]
        #[qproperty(QString, battery_voltage)]
        #[qproperty(f64, storage_total_gb)]
        #[qproperty(f64, storage_used_gb)]
        #[qproperty(f64, storage_free_gb)]
        #[qproperty(f64, storage_used_ratio)]
        // Sideload / xtool
        #[qproperty(bool, xtool_available)]
        #[qproperty(QString, xtool_version)]
        #[qproperty(bool, ipa_busy)]
        #[qproperty(QString, ipa_status)]
        #[qproperty(QString, activity_log)]
        // Phase 3: USB Screen Mirroring & Recording
        #[qproperty(bool, screen_active)]
        #[qproperty(bool, screen_busy)]
        #[qproperty(bool, screen_recording)]
        #[qproperty(i32, screen_fps)]
        #[qproperty(QString, screen_frame_url)]
        #[qproperty(QString, screen_engine)]
        #[qproperty(QString, screen_status)]
        #[qproperty(QString, screen_last_output)]
        #[qproperty(i32, screen_width)]
        #[qproperty(i32, screen_height)]
        #[qproperty(i32, video_width)]
        #[qproperty(i32, video_height)]
        // Phase 4A: Files & Photos (AFC + HouseArrest)
        #[qproperty(QString, afc_path)]
        #[qproperty(QString, afc_scope_bundle)]
        #[qproperty(QString, afc_scope_label)]
        #[qproperty(bool, afc_loading)]
        #[qproperty(QString, afc_status)]
        #[qproperty(QString, files_json)]
        #[qproperty(QString, sharing_apps_json)]
        #[qproperty(QString, preview_image_url)]
        #[qproperty(QString, preview_file_name)]
        // Phase 4B: Local Backups (mobilebackup2)
        #[qproperty(bool, backup_busy)]
        #[qproperty(f64, backup_progress)]
        #[qproperty(QString, backup_status)]
        #[qproperty(QString, backup_bytes_text)]
        #[qproperty(i32, backup_files_count)]
        #[qproperty(QString, backup_root_dir)]
        #[qproperty(QString, backups_json)]
        // Phase 5: AirDrop (through owly)
        #[qproperty(bool, airdrop_running)]
        #[qproperty(bool, airdrop_ready)]
        #[qproperty(bool, airdrop_browsing)]
        #[qproperty(QString, airdrop_check)]
        #[qproperty(QString, airdrop_name)]
        #[qproperty(QString, airdrop_download_dir)]
        #[qproperty(QString, airdrop_status)]
        #[qproperty(QString, airdrop_peers_json)]
        #[qproperty(QString, airdrop_incoming_json)]
        #[qproperty(QString, airdrop_received_json)]
        #[qproperty(QString, airdrop_sends_json)]
        // Phase 6: Apple Account / iCloud (Pure Rust SRP-6a + 2FA)
        #[qproperty(bool, icloud_logged_in)]
        #[qproperty(bool, icloud_needs_2fa)]
        #[qproperty(bool, icloud_busy)]
        #[qproperty(QString, icloud_status)]
        #[qproperty(QString, icloud_user_name)]
        #[qproperty(QString, icloud_apple_id)]
        #[qproperty(QString, icloud_plan_label)]
        #[qproperty(QString, icloud_storage_json)]
        #[qproperty(QString, icloud_devices_json)]
        #[qproperty(QString, icloud_photos_json)]
        #[qproperty(QString, icloud_drive_json)]
        #[qproperty(QString, icloud_notice)]
        #[qproperty(i32, icloud_photos_total)]
        // Full report, recovery, restore and system log
        #[qproperty(bool, report_busy)]
        #[qproperty(QString, report_json)]
        #[qproperty(QString, recovery_json)]
        #[qproperty(bool, maintenance_busy)]
        #[qproperty(QString, maintenance_status)]
        #[qproperty(bool, restoring)]
        #[qproperty(f64, restore_progress)]
        #[qproperty(bool, syslog_running)]
        #[qproperty(QString, syslog_path)]
        #[qproperty(QString, syslog_json)]
        type DeviceController = super::DeviceControllerRust;

        // Phase 1
        #[qinvokable]
        fn start_monitoring(self: Pin<&mut DeviceController>);
        #[qinvokable]
        fn refresh_device(self: Pin<&mut DeviceController>);
        #[qinvokable]
        fn pair_device(self: Pin<&mut DeviceController>);
        #[qinvokable]
        fn restart_device(self: Pin<&mut DeviceController>);
        #[qinvokable]
        fn install_ipa(self: Pin<&mut DeviceController>, file_url: QString);
        #[qinvokable]
        fn clear_log(self: Pin<&mut DeviceController>);

        // Phase 3: Screen
        #[qinvokable]
        unsafe fn start_screen_mirror(
            self: Pin<&mut DeviceController>,
            video_item: *mut QQuickItem,
        );
        #[qinvokable]
        fn stop_screen_mirror(self: Pin<&mut DeviceController>);
        #[qinvokable]
        fn take_screenshot(self: Pin<&mut DeviceController>);
        #[qinvokable]
        fn toggle_screen_recording(self: Pin<&mut DeviceController>);
        #[qinvokable]
        fn screen_touch(self: Pin<&mut DeviceController>, down: bool, x: f64, y: f64);
        #[qinvokable]
        fn screen_key(self: Pin<&mut DeviceController>, native_scan_code: u32, down: bool);
        #[qinvokable]
        fn screen_button(self: Pin<&mut DeviceController>, name: QString);

        // Phase 4A: Files
        #[qinvokable]
        fn afc_browse(self: Pin<&mut DeviceController>, path: QString);
        #[qinvokable]
        fn afc_open_app_docs(
            self: Pin<&mut DeviceController>,
            bundle_id: QString,
            app_name: QString,
        );
        #[qinvokable]
        fn afc_go_up(self: Pin<&mut DeviceController>);
        #[qinvokable]
        fn afc_load_sharing_apps(self: Pin<&mut DeviceController>);
        #[qinvokable]
        fn afc_download(
            self: Pin<&mut DeviceController>,
            remote_path: QString,
            dest_dir_url: QString,
        );
        #[qinvokable]
        fn afc_upload(self: Pin<&mut DeviceController>, local_file_url: QString);
        #[qinvokable]
        fn afc_delete(self: Pin<&mut DeviceController>, remote_path: QString);
        #[qinvokable]
        fn afc_mkdir(self: Pin<&mut DeviceController>, folder_name: QString);
        #[qinvokable]
        fn afc_preview(self: Pin<&mut DeviceController>, remote_path: QString);
        #[qinvokable]
        fn afc_close_preview(self: Pin<&mut DeviceController>);

        // Phase 4B: Backups & system helpers
        #[qinvokable]
        fn refresh_backups(self: Pin<&mut DeviceController>);
        #[qinvokable]
        fn start_backup(self: Pin<&mut DeviceController>);
        #[qinvokable]
        fn open_local_path(self: Pin<&mut DeviceController>, path: QString);

        // Phase 5: AirDrop
        #[qinvokable]
        fn airdrop_probe(self: Pin<&mut DeviceController>);
        #[qinvokable]
        fn start_airdrop(self: Pin<&mut DeviceController>, display_name: QString);
        #[qinvokable]
        fn stop_airdrop(self: Pin<&mut DeviceController>);
        #[qinvokable]
        fn airdrop_accept(self: Pin<&mut DeviceController>);
        #[qinvokable]
        fn airdrop_decline(self: Pin<&mut DeviceController>);
        #[qinvokable]
        fn airdrop_browse(self: Pin<&mut DeviceController>);
        #[qinvokable]
        fn airdrop_send(
            self: Pin<&mut DeviceController>,
            peer_id: QString,
            peer_name: QString,
            urls_json: QString,
        );
        #[qinvokable]
        fn airdrop_cancel_send(self: Pin<&mut DeviceController>, id: i32);

        // Phase 6: Apple Account / iCloud
        #[qinvokable]
        fn icloud_login(self: Pin<&mut DeviceController>, email: QString, password: QString);
        #[qinvokable]
        fn icloud_submit_2fa(self: Pin<&mut DeviceController>, code: QString);
        #[qinvokable]
        fn icloud_resend_2fa(self: Pin<&mut DeviceController>);
        #[qinvokable]
        fn icloud_send_sms(self: Pin<&mut DeviceController>);
        #[qinvokable]
        fn icloud_cancel_2fa(self: Pin<&mut DeviceController>);
        #[qinvokable]
        fn icloud_logout(self: Pin<&mut DeviceController>);
        #[qinvokable]
        fn icloud_refresh_all(self: Pin<&mut DeviceController>);
        #[qinvokable]
        fn icloud_load_photos(self: Pin<&mut DeviceController>, more: bool);
        #[qinvokable]
        fn icloud_refresh_devices(self: Pin<&mut DeviceController>);
        #[qinvokable]
        fn icloud_download_photo(self: Pin<&mut DeviceController>, url: QString, filename: QString);
        #[qinvokable]
        fn icloud_browse_drive(self: Pin<&mut DeviceController>, folder_id: QString);
        #[qinvokable]
        fn icloud_download_drive_file(
            self: Pin<&mut DeviceController>,
            docwsid: QString,
            zone: QString,
            filename: QString,
        );
        #[qinvokable]
        fn icloud_play_sound(
            self: Pin<&mut DeviceController>,
            device_id: QString,
            name: QString,
            online: bool,
        );

        // Full report, recovery, restore and system log
        #[qinvokable]
        fn load_report(self: Pin<&mut DeviceController>);
        #[qinvokable]
        fn export_report(self: Pin<&mut DeviceController>);
        #[qinvokable]
        fn enter_recovery(self: Pin<&mut DeviceController>);
        #[qinvokable]
        fn leave_recovery(self: Pin<&mut DeviceController>);
        #[qinvokable]
        fn erase_device(self: Pin<&mut DeviceController>, confirmation: QString);
        #[qinvokable]
        fn restore_ios(self: Pin<&mut DeviceController>, erase: bool, confirmation: QString);
        #[qinvokable]
        fn start_syslog(self: Pin<&mut DeviceController>);
        #[qinvokable]
        fn stop_syslog(self: Pin<&mut DeviceController>);
        #[qinvokable]
        fn filter_syslog(self: Pin<&mut DeviceController>, filter: QString);

        // Extra: operations of `ios_core::lab`, by name and with JSON arguments
        #[qinvokable]
        fn lab(self: Pin<&mut DeviceController>, op: QString, args: QString);
        #[qinvokable]
        fn lab_stop(self: Pin<&mut DeviceController>, op: QString);
        #[qsignal]
        fn lab_event(self: Pin<&mut DeviceController>, op: QString, kind: QString, json: QString);

        // Map
        #[qinvokable]
        fn map_tile(self: Pin<&mut DeviceController>, z: i32, x: i32, y: i32) -> QString;
        #[qsignal]
        fn tile_ready(self: Pin<&mut DeviceController>, z: i32, x: i32, y: i32);
    }

    impl cxx_qt::Threading for DeviceController {}
}

use core::pin::Pin;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Instant;

use cxx_qt::{CxxQtThread, CxxQtType, Threading};
use cxx_qt_lib::QString;
use ios_airdrop::{Answer, Event as AirDropEvent};
use ios_core::backup::{default_backup_root, list_local_backups, run_local_backup};
use ios_core::control::{button_usage, key_usage, Control, Input};
use ios_core::files::{
    create_dir, delete_path, download_file, download_preview_temp, format_bytes, join_afc_path,
    list_dir, list_sharing_apps, normalize_afc_path, parent_afc_path, upload_file,
};
use ios_core::screen::{new_recording_path, take_single_screenshot_to_disk};
use ios_core::video::VideoStream;
use ios_core::{DeviceSnapshot, HotplugEvent, IosError};
use ios_icloud::{
    with_session, CodeDelivery, ICloudClient, ICloudPhoto, LoginOutcome, SharedClient,
};
use tokio::sync::{mpsc, watch, Mutex as AsyncMutex};

use crate::player::{is_keyframe, Player, Recorder};
use crate::tiles::Tiles;
use crate::tools::{read_report, watch_recovery, SharedConsole};

const PHOTOS_PAGE: u64 = 60;

pub(crate) fn runtime() -> &'static tokio::runtime::Runtime {
    static RT: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
    RT.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(6)
            .enable_all()
            .build()
            .expect("Failed to create Tokio runtime")
    })
}

fn clean_file_url(raw: &str) -> PathBuf {
    let stripped = raw.strip_prefix("file://").unwrap_or(raw);
    let decoded = percent_decode(stripped);
    PathBuf::from(decoded)
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex_str) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex_str, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub struct DeviceControllerRust {
    connected: bool,
    scanning: bool,
    paired: bool,
    device_count: i32,
    status_message: QString,
    connection_type: QString,
    device_name: QString,
    model_name: QString,
    product_type: QString,
    ios_version: QString,
    build_version: QString,
    udid: QString,
    serial_number: QString,
    cpu_arch: QString,
    hardware_model: QString,
    battery_level: i32,
    battery_charging: bool,
    battery_cycles: i32,
    battery_health: i32,
    battery_design_mah: i32,
    battery_max_mah: i32,
    battery_temp: QString,
    battery_voltage: QString,
    storage_total_gb: f64,
    storage_used_gb: f64,
    storage_free_gb: f64,
    storage_used_ratio: f64,
    xtool_available: bool,
    xtool_version: QString,
    ipa_busy: bool,
    ipa_status: QString,
    activity_log: QString,
    // Phase 3
    screen_active: bool,
    screen_busy: bool,
    screen_recording: bool,
    screen_fps: i32,
    screen_frame_url: QString,
    screen_engine: QString,
    screen_status: QString,
    screen_last_output: QString,
    screen_width: i32,
    screen_height: i32,
    video_width: i32,
    video_height: i32,
    // Phase 4A
    afc_path: QString,
    afc_scope_bundle: QString,
    afc_scope_label: QString,
    afc_loading: bool,
    afc_status: QString,
    files_json: QString,
    sharing_apps_json: QString,
    preview_image_url: QString,
    preview_file_name: QString,
    // Phase 4B
    backup_busy: bool,
    backup_progress: f64,
    backup_status: QString,
    backup_bytes_text: QString,
    backup_files_count: i32,
    backup_root_dir: QString,
    backups_json: QString,
    // Phase 5: AirDrop
    airdrop_running: bool,
    airdrop_ready: bool,
    airdrop_browsing: bool,
    airdrop_check: QString,
    airdrop_name: QString,
    airdrop_download_dir: QString,
    airdrop_status: QString,
    airdrop_peers_json: QString,
    airdrop_incoming_json: QString,
    airdrop_received_json: QString,
    airdrop_sends_json: QString,
    // Phase 6: iCloud
    icloud_logged_in: bool,
    icloud_needs_2fa: bool,
    icloud_busy: bool,
    icloud_status: QString,
    icloud_user_name: QString,
    icloud_apple_id: QString,
    icloud_plan_label: QString,
    icloud_storage_json: QString,
    icloud_devices_json: QString,
    icloud_photos_json: QString,
    icloud_drive_json: QString,
    icloud_notice: QString,
    icloud_photos_total: i32,
    // Full report, recovery, restore and system log
    report_busy: bool,
    report_json: QString,
    recovery_json: QString,
    maintenance_busy: bool,
    maintenance_status: QString,
    restoring: bool,
    restore_progress: f64,
    syslog_running: bool,
    syslog_path: QString,
    syslog_json: QString,
    // Internal state
    monitoring_started: bool,
    screen_stop_flag: Arc<AtomicBool>,
    screen_record_flag: Arc<AtomicBool>,
    airdrop_answers: Option<mpsc::UnboundedSender<Answer>>,
    airdrop_request: Option<u64>,
    airdrop_sends: Vec<Sending>,
    pub(crate) labs: crate::lab::Running,
    icloud_client: SharedClient,
    icloud_photos: Vec<ICloudPhoto>,
    icloud_devices_loading: bool,
    icloud_devices_failed: bool,
    screen_input: Option<mpsc::UnboundedSender<Input>>,
    app_log: Option<std::fs::File>,
    pub(crate) console: SharedConsole,
    pub(crate) syslog_stop: Option<watch::Sender<bool>>,
    pub(crate) tiles: Tiles,
}

impl Default for DeviceControllerRust {
    fn default() -> Self {
        let backup_root = default_backup_root().display().to_string();
        Self {
            connected: false,
            scanning: false,
            paired: false,
            device_count: 0,
            status_message: QString::from("Conecta tu iPhone por USB para comenzar"),
            connection_type: QString::from("—"),
            device_name: QString::from("Sin dispositivo"),
            model_name: QString::from("—"),
            product_type: QString::from("—"),
            ios_version: QString::from("—"),
            build_version: QString::from("—"),
            udid: QString::from("—"),
            serial_number: QString::from("—"),
            cpu_arch: QString::from("—"),
            hardware_model: QString::from("—"),
            battery_level: 0,
            battery_charging: false,
            battery_cycles: 0,
            battery_health: 0,
            battery_design_mah: 0,
            battery_max_mah: 0,
            battery_temp: QString::from("—"),
            battery_voltage: QString::from("—"),
            storage_total_gb: 0.0,
            storage_used_gb: 0.0,
            storage_free_gb: 0.0,
            storage_used_ratio: 0.0,
            xtool_available: false,
            xtool_version: QString::from("Buscando..."),
            ipa_busy: false,
            ipa_status: QString::from("Suelta un archivo .ipa aquí o selecciona uno"),
            activity_log: QString::from(
                "[init] iPhone Master listo. Esperando dispositivos USB...\n",
            ),
            screen_active: false,
            screen_busy: false,
            screen_recording: false,
            screen_fps: 0,
            screen_frame_url: QString::from(""),
            screen_engine: QString::from("HEVC directo · GPU"),
            screen_status: QString::from("Pulsa Iniciar para ver la pantalla del iPhone por USB"),
            screen_last_output: QString::from(""),
            screen_width: 0,
            screen_height: 0,
            video_width: 0,
            video_height: 0,
            afc_path: QString::from("/DCIM"),
            afc_scope_bundle: QString::from(""),
            afc_scope_label: QString::from("Medios del dispositivo (AFC)"),
            afc_loading: false,
            afc_status: QString::from("Conecta un dispositivo para explorar archivos"),
            files_json: QString::from("[]"),
            sharing_apps_json: QString::from("[]"),
            preview_image_url: QString::from(""),
            preview_file_name: QString::from(""),
            backup_busy: false,
            backup_progress: 0.0,
            backup_status: QString::from("Copias locales almacenadas en tu equipo sin nube"),
            backup_bytes_text: QString::from("—"),
            backup_files_count: 0,
            backup_root_dir: QString::from(&backup_root),
            backups_json: QString::from("[]"),
            airdrop_running: false,
            airdrop_ready: false,
            airdrop_browsing: false,
            airdrop_check: QString::from("Comprobando..."),
            airdrop_name: QString::from("iPhone Master"),
            airdrop_download_dir: QString::from(
                &ios_airdrop::default_download_dir().display().to_string(),
            ),
            airdrop_status: QString::from(
                "Pulsa Hacer visible para aparecer en el AirDrop de tu iPhone",
            ),
            airdrop_peers_json: QString::from("[]"),
            airdrop_incoming_json: QString::from(""),
            airdrop_received_json: QString::from("[]"),
            airdrop_sends_json: QString::from("[]"),
            icloud_logged_in: false,
            icloud_needs_2fa: false,
            icloud_busy: false,
            icloud_status: QString::from("Inicia sesión con tu Apple ID para acceder a iCloud"),
            icloud_user_name: QString::from(""),
            icloud_apple_id: QString::from(""),
            icloud_plan_label: QString::from("iCloud"),
            icloud_storage_json: QString::from(""),
            icloud_devices_json: QString::from("[]"),
            icloud_photos_json: QString::from("[]"),
            icloud_drive_json: QString::from("[]"),
            icloud_notice: QString::default(),
            icloud_photos_total: 0,
            report_busy: false,
            report_json: QString::default(),
            recovery_json: QString::default(),
            maintenance_busy: false,
            maintenance_status: QString::default(),
            restoring: false,
            restore_progress: 0.0,
            syslog_running: false,
            syslog_path: QString::default(),
            syslog_json: QString::from("[]"),
            monitoring_started: false,
            screen_stop_flag: Arc::new(AtomicBool::new(false)),
            screen_record_flag: Arc::new(AtomicBool::new(false)),
            airdrop_answers: None,
            airdrop_request: None,
            airdrop_sends: Vec::new(),
            labs: Default::default(),
            icloud_client: Arc::new(AsyncMutex::new(None)),
            icloud_photos: Vec::new(),
            icloud_devices_loading: false,
            icloud_devices_failed: false,
            screen_input: None,
            app_log: ios_core::syslog::create_log("app")
                .ok()
                .map(|(file, _)| file),
            console: SharedConsole::default(),
            syslog_stop: None,
            tiles: Tiles::default(),
        }
    }
}

fn clear_airdrop_request(mut qobj: Pin<&mut qobject::DeviceController>) {
    qobj.as_mut().rust_mut().airdrop_request = None;
    qobj.set_airdrop_incoming_json(QString::from(""));
}

/// A sending by AirDrop, in progress or finished but not dismissed yet.
struct Sending {
    id: i32,
    what: String,
    peer: String,
    state: String,
    percent: f64,
    finished: bool,
    task: tokio::task::AbortHandle,
}

fn show_sends(qobj: Pin<&mut qobject::DeviceController>) {
    let sends: serde_json::Value = qobj
        .airdrop_sends
        .iter()
        .map(|s| {
            serde_json::json!({
                "id": s.id, "what": s.what, "peer": s.peer, "state": s.state,
                "percent": s.percent, "finished": s.finished,
            })
        })
        .collect();
    qobj.set_airdrop_sends_json(QString::from(&sends.to_string()));
}

fn minutes(seconds: f64) -> String {
    let seconds = seconds.min(86_400.0) as u64;
    match seconds {
        0..60 => format!("{seconds} s"),
        _ => format!("{} min {} s", seconds / 60, seconds % 60),
    }
}

/// Adds to the pop-up, newest first; what it already shows stays until the user closes it.
fn show_received(qobj: Pin<&mut qobject::DeviceController>, mut items: Vec<String>) {
    let shown = qobj.airdrop_received_json().to_string();
    items.extend(serde_json::from_str::<Vec<String>>(&shown).unwrap_or_default());
    let json = serde_json::json!(items).to_string();
    qobj.set_airdrop_received_json(QString::from(&json));
}

fn on_airdrop_event(mut qobj: Pin<&mut qobject::DeviceController>, event: AirDropEvent) {
    let status = match event {
        AirDropEvent::Ready => {
            qobj.as_mut().airdrop_probe();
            "Visible en AirDrop · el Wi-Fi sigue conectado".to_string()
        }
        AirDropEvent::Request { id, sender, items } => {
            let json = serde_json::json!({ "sender_name": sender, "files": items }).to_string();
            qobj.as_mut().rust_mut().airdrop_request = Some(id);
            qobj.as_mut()
                .set_airdrop_incoming_json(QString::from(&json));
            format!("Solicitud entrante de {sender}")
        }
        AirDropEvent::Withdrawn { id } => {
            if qobj.airdrop_request == Some(id) {
                clear_airdrop_request(qobj.as_mut());
            }
            "La solicitud caducó o se canceló".to_string()
        }
        AirDropEvent::Received { paths } => {
            let items = paths.iter().map(|p| p.display().to_string()).collect();
            show_received(qobj.as_mut(), items);
            format!("Recibidos {} archivo(s) por AirDrop", paths.len())
        }
        AirDropEvent::Urls { urls } => {
            let status = format!("Enlace recibido: {}", urls.join(" "));
            show_received(qobj.as_mut(), urls);
            status
        }
        AirDropEvent::Failed { reason } => format!("Falló la transferencia: {reason}"),
        AirDropEvent::Log(line) => return append_log(qobj, &format!("[airdrop] {line}")),
        AirDropEvent::Unknown => return,
    };
    qobj.as_mut().set_airdrop_status(QString::from(&status));
    append_log(qobj, &format!("[airdrop] {status}"));
}

pub(crate) fn append_log(mut qobj: Pin<&mut qobject::DeviceController>, line: &str) {
    if let Some(file) = &mut qobj.as_mut().rust_mut().app_log {
        let now = chrono::Local::now().format("%H:%M:%S%.3f");
        // Not being able to write the log must not stop what is being logged.
        let _ = writeln!(file, "{now} {}", line.trim_end());
    }
    let mut current = qobj.as_ref().activity_log().to_string();
    current.push_str(line);
    if !current.ends_with('\n') {
        current.push('\n');
    }
    if current.len() > 28_000 {
        let trim_at = current.len() - 22_000;
        if let Some(pos) = current[trim_at..].find('\n') {
            current = current[trim_at + pos + 1..].to_string();
        }
    }
    qobj.as_mut().set_activity_log(QString::from(&current));
}

fn apply_snapshot(
    mut qobj: Pin<&mut qobject::DeviceController>,
    snap: DeviceSnapshot,
    count: usize,
) {
    qobj.as_mut().set_connected(true);
    qobj.as_mut().set_scanning(false);
    qobj.as_mut().set_paired(snap.paired);
    qobj.as_mut().set_device_count(count as i32);
    qobj.as_mut()
        .set_connection_type(QString::from(&snap.connection_type));
    qobj.as_mut()
        .set_device_name(QString::from(if snap.device_name.is_empty() {
            "iPhone"
        } else {
            &snap.device_name
        }));
    qobj.as_mut()
        .set_model_name(QString::from(if snap.model_name.is_empty() {
            "—"
        } else {
            &snap.model_name
        }));
    qobj.as_mut()
        .set_product_type(QString::from(&snap.product_type));
    qobj.as_mut()
        .set_ios_version(QString::from(&snap.ios_version));
    qobj.as_mut()
        .set_build_version(QString::from(&snap.build_version));
    qobj.as_mut().set_udid(QString::from(&snap.udid));
    qobj.as_mut()
        .set_serial_number(QString::from(&snap.serial_number));
    qobj.as_mut().set_cpu_arch(QString::from(&snap.cpu_arch));
    qobj.as_mut()
        .set_hardware_model(QString::from(&snap.hardware_model));

    qobj.as_mut().set_battery_level(snap.battery.level_percent);
    qobj.as_mut().set_battery_charging(snap.battery.is_charging);
    qobj.as_mut().set_battery_cycles(snap.battery.cycle_count);
    qobj.as_mut()
        .set_battery_health(snap.battery.health_percent);
    qobj.as_mut()
        .set_battery_design_mah(snap.battery.design_capacity_mah);
    qobj.as_mut()
        .set_battery_max_mah(snap.battery.max_capacity_mah);

    let temp_str = snap
        .battery
        .temperature_c
        .map(|t| format!("{t:.1} °C"))
        .unwrap_or_else(|| "—".into());
    qobj.as_mut().set_battery_temp(QString::from(&temp_str));

    let volt_str = snap
        .battery
        .voltage_mv
        .map(|v| format!("{:.2} V", v as f64 / 1000.0))
        .unwrap_or_else(|| "—".into());
    qobj.as_mut().set_battery_voltage(QString::from(&volt_str));

    qobj.as_mut().set_storage_total_gb(snap.storage.total_gb());
    qobj.as_mut().set_storage_used_gb(snap.storage.used_gb());
    qobj.as_mut().set_storage_free_gb(snap.storage.free_gb());
    qobj.as_mut()
        .set_storage_used_ratio(snap.storage.used_ratio());
    qobj.as_mut().set_screen_width(snap.screen_width as i32);
    qobj.as_mut().set_screen_height(snap.screen_height as i32);
    if snap.paired && qobj.as_ref().report_json().is_empty() {
        read_report(qobj.as_mut());
    }

    let msg = if snap.paired {
        format!(
            "Conectado por {} · {} (iOS {})",
            snap.connection_type, snap.model_name, snap.ios_version
        )
    } else {
        "Conectado sin confianza: pulsa 'Confiar' y desbloquea tu iPhone".into()
    };
    qobj.as_mut().set_status_message(QString::from(&msg));
}

fn clear_device(mut qobj: Pin<&mut qobject::DeviceController>, reason: &str) {
    qobj.as_mut().set_connected(false);
    qobj.as_mut().set_scanning(false);
    qobj.as_mut().set_paired(false);
    qobj.as_mut().set_device_count(0);
    qobj.as_mut().set_status_message(QString::from(reason));
    qobj.as_mut().set_connection_type(QString::from("—"));
    qobj.as_mut()
        .set_device_name(QString::from("Sin dispositivo"));
    qobj.as_mut().set_model_name(QString::from("—"));
    qobj.as_mut().set_product_type(QString::from("—"));
    qobj.as_mut().set_ios_version(QString::from("—"));
    qobj.as_mut().set_build_version(QString::from("—"));
    qobj.as_mut().set_udid(QString::from("—"));
    qobj.as_mut().set_serial_number(QString::from("—"));
    qobj.as_mut().set_cpu_arch(QString::from("—"));
    qobj.as_mut().set_hardware_model(QString::from("—"));
    qobj.as_mut().set_battery_level(0);
    qobj.as_mut().set_battery_charging(false);
    qobj.as_mut().set_battery_cycles(0);
    qobj.as_mut().set_battery_health(0);
    qobj.as_mut().set_battery_design_mah(0);
    qobj.as_mut().set_battery_max_mah(0);
    qobj.as_mut().set_battery_temp(QString::from("—"));
    qobj.as_mut().set_battery_voltage(QString::from("—"));
    qobj.as_mut().set_storage_total_gb(0.0);
    qobj.as_mut().set_storage_used_gb(0.0);
    qobj.as_mut().set_storage_free_gb(0.0);
    qobj.as_mut().set_storage_used_ratio(0.0);
    qobj.as_mut().set_files_json(QString::from("[]"));
    qobj.as_mut().set_sharing_apps_json(QString::from("[]"));
    qobj.as_mut().set_report_json(QString::default());
}

fn spawn_refresh(qt_thread: CxxQtThread<qobject::DeviceController>) {
    runtime().spawn(async move {
        let _ = qt_thread.queue(|mut qobj| {
            qobj.as_mut().set_scanning(true);
        });

        match ios_core::read_device_snapshot(None).await {
            Ok((snap, count)) => {
                let summary = format!(
                    "[usb] {} ({}) · iOS {} · Batería {}% ({} ciclos, salud {}%)",
                    snap.device_name,
                    snap.model_name,
                    snap.ios_version,
                    snap.battery.level_percent,
                    snap.battery.cycle_count,
                    snap.battery.health_percent
                );
                let _ = qt_thread.queue(move |mut qobj| {
                    apply_snapshot(qobj.as_mut(), snap, count);
                    append_log(qobj, &summary);
                });
            }
            Err(IosError::NoDevice) => {
                let _ = qt_thread.queue(|mut qobj| {
                    clear_device(qobj.as_mut(), "Conecta tu iPhone por USB para comenzar");
                });
            }
            Err(err) => {
                let text = err.to_string();
                let _ = qt_thread.queue(move |mut qobj| {
                    clear_device(qobj.as_mut(), &text);
                    append_log(qobj, &format!("[usb:error] {text}"));
                });
            }
        }
    });
}

fn spawn_afc_list(
    qt_thread: CxxQtThread<qobject::DeviceController>,
    path: String,
    bundle_id: Option<String>,
) {
    let norm = normalize_afc_path(&path);
    runtime().spawn(async move {
        let _ = qt_thread.queue(move |mut qobj| {
            qobj.as_mut().set_afc_loading(true);
        });

        match list_dir(None, &norm, bundle_id.as_deref()).await {
            Ok(entries) => {
                let count = entries.len();
                let json = serde_json::to_string(&entries).unwrap_or_else(|_| "[]".into());
                let status = format!("{count} elementos en {norm}");
                let _ = qt_thread.queue(move |mut qobj| {
                    qobj.as_mut().set_afc_loading(false);
                    qobj.as_mut().set_afc_path(QString::from(&norm));
                    qobj.as_mut().set_files_json(QString::from(&json));
                    qobj.as_mut().set_afc_status(QString::from(&status));
                });
            }
            Err(err) => {
                let msg = err.to_string();
                let _ = qt_thread.queue(move |mut qobj| {
                    qobj.as_mut().set_afc_loading(false);
                    qobj.as_mut().set_afc_status(QString::from(&msg));
                    append_log(qobj, &format!("[afc:error] {msg}"));
                });
            }
        }
    });
}

fn spawn_backups_scan(qt_thread: CxxQtThread<qobject::DeviceController>) {
    runtime().spawn(async move {
        let root = default_backup_root();
        let backups = tokio::task::spawn_blocking(move || list_local_backups(&root))
            .await
            .unwrap_or_default();
        let json = serde_json::to_string(&backups).unwrap_or_else(|_| "[]".into());
        let _ = qt_thread.queue(move |mut qobj| {
            qobj.as_mut().set_backups_json(QString::from(&json));
        });
    });
}

impl qobject::DeviceController {
    pub fn start_monitoring(mut self: Pin<&mut Self>) {
        if self.rust().monitoring_started {
            return;
        }
        self.as_mut().rust_mut().monitoring_started = true;

        let qt_thread = self.qt_thread();

        // 1. Detect xtool
        let qt_xtool = qt_thread.clone();
        runtime().spawn(async move {
            let info = ios_sideload::detect_xtool().await;
            let _ = qt_xtool.queue(move |mut qobj| match info {
                Some(x) => {
                    qobj.as_mut().set_xtool_available(true);
                    qobj.as_mut().set_xtool_version(QString::from(&x.version));
                    append_log(
                        qobj,
                        &format!(
                            "[xtool] Detectado {} ({})",
                            x.version,
                            x.binary_path.display()
                        ),
                    );
                }
                None => {
                    qobj.as_mut().set_xtool_available(false);
                    qobj.as_mut()
                        .set_xtool_version(QString::from("No instalado"));
                    append_log(qobj, "[xtool] No detectado en ~/.local/bin/xtool ni PATH");
                }
            });
        });

        // 2. Scan existing local backups & restore saved iCloud session if present
        spawn_backups_scan(qt_thread.clone());
        let icloud_arc = Arc::clone(&self.rust().icloud_client);
        let qt_ic = qt_thread.clone();
        runtime().spawn(async move {
            if let Ok(client) = ICloudClient::new() {
                let logged = client.is_logged_in();
                let sess = client.session().clone();
                *icloud_arc.lock().await = Some(client);
                if logged {
                    let _ = qt_ic.queue(move |mut qobj| {
                        qobj.as_mut().set_icloud_logged_in(true);
                        qobj.as_mut()
                            .set_icloud_user_name(QString::from(&sess.full_name));
                        qobj.as_mut()
                            .set_icloud_apple_id(QString::from(&sess.email));
                        let plan = if sess.plan_label.is_empty() {
                            "iCloud"
                        } else {
                            &sess.plan_label
                        };
                        qobj.as_mut().set_icloud_plan_label(QString::from(plan));
                        qobj.as_mut()
                            .set_icloud_status(QString::from("Sesión restaurada"));
                        append_log(
                            qobj,
                            &format!("[icloud] Sesión restaurada ({})", sess.email),
                        );
                    });
                    spawn_icloud_refresh(icloud_arc, qt_ic);
                }
            }
        });

        // 3. Initial USB device scan
        spawn_refresh(qt_thread.clone());
        watch_recovery(qt_thread.clone());

        // 4. Hotplug listener
        runtime().spawn(async move {
            loop {
                let cb_thread = qt_thread.clone();
                let res = ios_core::watch_hotplug(move |ev| {
                    let t = cb_thread.clone();
                    match ev {
                        HotplugEvent::Attached { udid, connection } => {
                            let _ = t.queue(move |qobj| {
                                append_log(
                                    qobj,
                                    &format!("[hotplug] Conectado {udid} vía {connection}"),
                                );
                            });
                            spawn_refresh(t);
                        }
                        HotplugEvent::Detached { device_id } => {
                            let _ = t.queue(move |qobj| {
                                append_log(
                                    qobj,
                                    &format!("[hotplug] Desconectado (id={device_id})"),
                                );
                            });
                            spawn_refresh(t);
                        }
                    }
                })
                .await;

                if let Err(err) = res {
                    let msg = err.to_string();
                    let _ = qt_thread.queue(move |qobj| {
                        append_log(qobj, &format!("[usbmuxd] Reintentando en 3s: {msg}"));
                    });
                }
                tokio::time::sleep(std::time::Duration::from_secs(3)).await;
            }
        });
    }

    pub fn refresh_device(self: Pin<&mut Self>) {
        spawn_refresh(self.qt_thread());
    }

    pub fn pair_device(mut self: Pin<&mut Self>) {
        append_log(
            self.as_mut(),
            "[pair] Solicitando emparejamiento... Desbloquea tu iPhone y pulsa 'Confiar'.",
        );
        self.as_mut().set_status_message(QString::from(
            "Desbloquea tu iPhone y pulsa 'Confiar en este ordenador'...",
        ));

        let qt_thread = self.qt_thread();
        runtime().spawn(async move {
            match ios_core::pair_device(None).await {
                Ok(udid) => {
                    let _ = qt_thread.queue(move |qobj| {
                        append_log(qobj, &format!("[pair] Emparejado correctamente ({udid})"));
                    });
                    spawn_refresh(qt_thread);
                }
                Err(err) => {
                    let msg = err.to_string();
                    let _ = qt_thread.queue(move |mut qobj| {
                        qobj.as_mut().set_status_message(QString::from(&msg));
                        append_log(qobj, &format!("[pair:error] {msg}"));
                    });
                }
            }
        });
    }

    pub fn restart_device(mut self: Pin<&mut Self>) {
        append_log(
            self.as_mut(),
            "[power] Enviando orden de reinicio al iPhone...",
        );
        let qt_thread = self.qt_thread();
        runtime().spawn(async move {
            match ios_core::restart_device(None).await {
                Ok(()) => {
                    let _ = qt_thread.queue(|mut qobj| {
                        qobj.as_mut()
                            .set_status_message(QString::from("Reiniciando iPhone..."));
                        append_log(qobj, "[power] Comando de reinicio aceptado.");
                    });
                }
                Err(err) => {
                    let msg = err.to_string();
                    let _ = qt_thread.queue(move |qobj| {
                        append_log(qobj, &format!("[power:error] {msg}"));
                    });
                }
            }
        });
    }

    pub fn install_ipa(mut self: Pin<&mut Self>, file_url: QString) {
        if *self.as_ref().ipa_busy() {
            return;
        }
        let path = clean_file_url(&file_url.to_string());
        let udid_str = self.as_ref().udid().to_string();
        let target_udid = if udid_str == "—" || udid_str.is_empty() {
            None
        } else {
            Some(udid_str)
        };

        self.as_mut().set_ipa_busy(true);
        self.as_mut().set_ipa_status(QString::from(&format!(
            "Instalando {} con xtool...",
            path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("app.ipa")
        )));

        let qt_thread = Arc::new(self.qt_thread());
        runtime().spawn(async move {
            let log_thread = Arc::clone(&qt_thread);
            let result =
                ios_sideload::install_ipa_with_xtool(&path, target_udid.as_deref(), move |line| {
                    let _ = log_thread.queue(move |qobj| {
                        append_log(qobj, &line);
                    });
                })
                .await;

            let _ = qt_thread.queue(move |mut qobj| {
                qobj.as_mut().set_ipa_busy(false);
                match result {
                    Ok(()) => {
                        qobj.as_mut()
                            .set_ipa_status(QString::from("IPA instalada correctamente con xtool"));
                    }
                    Err(e) => {
                        let msg = e.to_string();
                        qobj.as_mut().set_ipa_status(QString::from(&msg));
                        append_log(qobj, &format!("[xtool:error] {msg}"));
                    }
                }
            });
        });
    }

    pub fn clear_log(mut self: Pin<&mut Self>) {
        self.as_mut().set_activity_log(QString::from(""));
    }

    // ──────────────────────── PHASE 3: USB SCREEN ────────────────────────

    /// # Safety
    /// QML passes its own live `GstGLQt6VideoItem`, on the GUI thread.
    pub unsafe fn start_screen_mirror(
        mut self: Pin<&mut Self>,
        video_item: *mut qobject::QQuickItem,
    ) {
        if *self.as_ref().screen_active() || *self.as_ref().screen_busy() {
            return;
        }
        let player = match Player::new(video_item.cast()) {
            Ok(player) => player,
            Err(e) => {
                self.as_mut().set_screen_status(QString::from(&e));
                append_log(self, &format!("[screen:error] {e}"));
                return;
            }
        };
        let stop_flag = Arc::clone(&self.rust().screen_stop_flag);
        let record_flag = Arc::clone(&self.rust().screen_record_flag);
        stop_flag.store(false, Ordering::SeqCst);
        record_flag.store(false, Ordering::SeqCst);

        self.as_mut().set_screen_busy(true);
        self.as_mut()
            .set_screen_status(QString::from("Abriendo vídeo por USB..."));

        let (input, events) = mpsc::unbounded_channel();
        self.as_mut().rust_mut().screen_input = Some(input);
        let qt_thread = self.qt_thread();
        // A thread of its own: the display service client's future is not `Send`.
        std::thread::spawn(move || {
            let result = runtime().block_on(mirror_screen(
                player,
                events,
                &stop_flag,
                &record_flag,
                &qt_thread,
            ));
            let _ = qt_thread.queue(move |mut qobj| {
                qobj.as_mut().rust_mut().screen_input = None;
                qobj.as_mut().set_screen_active(false);
                qobj.as_mut().set_screen_busy(false);
                qobj.as_mut().set_screen_recording(false);
                qobj.as_mut().set_screen_fps(0);
                let status = result
                    .err()
                    .unwrap_or_else(|| "Transmisión detenida".into());
                qobj.as_mut().set_screen_status(QString::from(&status));
                append_log(qobj, &format!("[screen] {status}"));
            });
        });
    }

    pub fn stop_screen_mirror(mut self: Pin<&mut Self>) {
        self.rust().screen_stop_flag.store(true, Ordering::SeqCst);
        self.rust()
            .screen_record_flag
            .store(false, Ordering::SeqCst);
        self.as_mut()
            .set_screen_status(QString::from("Deteniendo visor..."));
    }

    pub fn take_screenshot(mut self: Pin<&mut Self>) {
        append_log(
            self.as_mut(),
            "[screen] Tomando captura instantánea por USB...",
        );
        self.as_mut()
            .set_screen_status(QString::from("Capturando pantalla..."));
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let Ok(rt) = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            else {
                return;
            };
            rt.block_on(async move {
                match take_single_screenshot_to_disk(None).await {
                    Ok(path) => {
                        let p = path.display().to_string();
                        let url = format!("file://{p}");
                        let _ = qt_thread.queue(move |mut qobj| {
                            qobj.as_mut().set_screen_frame_url(QString::from(&url));
                            qobj.as_mut().set_screen_last_output(QString::from(&p));
                            qobj.as_mut()
                                .set_screen_status(QString::from("Captura guardada correctamente"));
                            append_log(qobj, &format!("[screen] Captura guardada: {p}"));
                        });
                    }
                    Err(e) => {
                        let msg = e.to_string();
                        let _ = qt_thread.queue(move |mut qobj| {
                            qobj.as_mut().set_screen_status(QString::from(&msg));
                            append_log(qobj, &format!("[screen:error] {msg}"));
                        });
                    }
                }
            });
        });
    }

    pub fn toggle_screen_recording(mut self: Pin<&mut Self>) {
        if !*self.as_ref().screen_active() {
            self.as_mut().set_screen_status(QString::from(
                "Inicia primero el visor en vivo para grabar en MP4",
            ));
            return;
        }
        let next = !self.rust().screen_record_flag.load(Ordering::SeqCst);
        self.rust().screen_record_flag.store(next, Ordering::SeqCst);
        if !next {
            self.as_mut()
                .set_screen_status(QString::from("Finalizando grabación MP4..."));
        }
    }

    fn screen_input(&self, input: Input) {
        if let Some(sender) = &self.rust().screen_input {
            // Fails only when the stream is already closing.
            let _ = sender.send(input);
        }
    }

    /// Position from 0 to 1 on the portrait screen.
    pub fn screen_touch(self: Pin<&mut Self>, down: bool, x: f64, y: f64) {
        let axis = |v: f64| (v.clamp(0.0, 1.0) * 65535.0).round() as u16;
        self.screen_input(Input::Touch {
            down,
            x: axis(x),
            y: axis(y),
        });
    }

    pub fn screen_key(self: Pin<&mut Self>, native_scan_code: u32, down: bool) {
        // X11 and Wayland number keys 8 above the kernel.
        if let Some(usage) = native_scan_code.checked_sub(8).and_then(key_usage) {
            self.screen_input(Input::Key { usage, down });
        }
    }

    pub fn screen_button(self: Pin<&mut Self>, name: QString) {
        if let Some(usage) = button_usage(&name.to_string()) {
            self.screen_input(Input::Button { usage, down: true });
            self.screen_input(Input::Button { usage, down: false });
        }
    }

    // ──────────────────── PHASE 4A: FILES & PHOTOS (AFC) ────────────────────

    pub fn afc_browse(mut self: Pin<&mut Self>, path: QString) {
        let p = path.to_string();
        let bundle = self.as_ref().afc_scope_bundle().to_string();
        let scope = if bundle.is_empty() {
            None
        } else {
            Some(bundle)
        };
        if p == "/" || p.starts_with("/DCIM") || p.starts_with("/Downloads") {
            // Reset to main device AFC when jumping to device root/DCIM/Downloads
            if scope.is_some() && (p == "/DCIM" || p == "/Downloads") {
                self.as_mut().set_afc_scope_bundle(QString::from(""));
                self.as_mut()
                    .set_afc_scope_label(QString::from("Medios del dispositivo (AFC)"));
                spawn_afc_list(self.qt_thread(), p, None);
                return;
            }
        }
        spawn_afc_list(self.qt_thread(), p, scope);
    }

    pub fn afc_open_app_docs(mut self: Pin<&mut Self>, bundle_id: QString, app_name: QString) {
        let b = bundle_id.to_string();
        let label = if b.is_empty() {
            "Medios del dispositivo (AFC)".to_string()
        } else {
            format!("App · {}", app_name)
        };
        self.as_mut().set_afc_scope_bundle(QString::from(&b));
        self.as_mut().set_afc_scope_label(QString::from(&label));
        let start_path = if b.is_empty() {
            "/DCIM".to_string()
        } else {
            "/Documents".to_string()
        };
        let scope = if b.is_empty() { None } else { Some(b) };
        spawn_afc_list(self.qt_thread(), start_path, scope);
    }

    pub fn afc_go_up(self: Pin<&mut Self>) {
        let current = self.as_ref().afc_path().to_string();
        let bundle = self.as_ref().afc_scope_bundle().to_string();
        let scope = if bundle.is_empty() {
            None
        } else {
            Some(bundle)
        };
        let parent = if scope.is_some() && current == "/Documents" {
            "/Documents".to_string()
        } else {
            parent_afc_path(&current)
        };
        spawn_afc_list(self.qt_thread(), parent, scope);
    }

    pub fn afc_load_sharing_apps(self: Pin<&mut Self>) {
        let qt_thread = self.qt_thread();
        runtime().spawn(async move {
            match list_sharing_apps(None).await {
                Ok(apps) => {
                    let count = apps.len();
                    let json = serde_json::to_string(&apps).unwrap_or_else(|_| "[]".into());
                    let _ = qt_thread.queue(move |mut qobj| {
                        qobj.as_mut().set_sharing_apps_json(QString::from(&json));
                        append_log(
                            qobj,
                            &format!("[afc] {count} apps con File Sharing detectadas"),
                        );
                    });
                }
                Err(e) => {
                    let msg = e.to_string();
                    let _ = qt_thread.queue(move |qobj| {
                        append_log(qobj, &format!("[afc:apps] {msg}"));
                    });
                }
            }
        });
    }

    pub fn afc_download(mut self: Pin<&mut Self>, remote_path: QString, dest_dir_url: QString) {
        let remote = remote_path.to_string();
        let dest_dir = clean_file_url(&dest_dir_url.to_string());
        let file_name = remote.rsplit('/').next().unwrap_or("archivo");
        let dest_file = dest_dir.join(file_name);
        let bundle = self.as_ref().afc_scope_bundle().to_string();
        let scope = if bundle.is_empty() {
            None
        } else {
            Some(bundle)
        };

        self.as_mut()
            .set_afc_status(QString::from(&format!("Descargando {file_name}...")));
        let qt_thread = self.qt_thread();
        runtime().spawn(async move {
            match download_file(None, &remote, &dest_file, scope.as_deref()).await {
                Ok(bytes) => {
                    let msg = format!(
                        "Descargado {} ({})",
                        dest_file.display(),
                        format_bytes(bytes)
                    );
                    let _ = qt_thread.queue(move |mut qobj| {
                        qobj.as_mut().set_afc_status(QString::from(&msg));
                        append_log(qobj, &format!("[afc] {msg}"));
                    });
                }
                Err(e) => {
                    let msg = e.to_string();
                    let _ = qt_thread.queue(move |mut qobj| {
                        qobj.as_mut().set_afc_status(QString::from(&msg));
                        append_log(qobj, &format!("[afc:error] {msg}"));
                    });
                }
            }
        });
    }

    pub fn afc_upload(mut self: Pin<&mut Self>, local_file_url: QString) {
        let local_path = clean_file_url(&local_file_url.to_string());
        let remote_dir = self.as_ref().afc_path().to_string();
        let bundle = self.as_ref().afc_scope_bundle().to_string();
        let scope = if bundle.is_empty() {
            None
        } else {
            Some(bundle)
        };

        self.as_mut()
            .set_afc_status(QString::from("Subiendo archivo..."));
        let qt_thread = self.qt_thread();
        runtime().spawn(async move {
            match upload_file(None, &local_path, &remote_dir, scope.as_deref()).await {
                Ok(remote_dest) => {
                    let _ = qt_thread.queue(move |mut qobj| {
                        let msg = format!("Subido a {remote_dest}");
                        qobj.as_mut().set_afc_status(QString::from(&msg));
                        append_log(qobj, &format!("[afc] {msg}"));
                    });
                    spawn_afc_list(qt_thread, remote_dir, scope);
                }
                Err(e) => {
                    let msg = e.to_string();
                    let _ = qt_thread.queue(move |mut qobj| {
                        qobj.as_mut().set_afc_status(QString::from(&msg));
                        append_log(qobj, &format!("[afc:error] {msg}"));
                    });
                }
            }
        });
    }

    pub fn afc_delete(mut self: Pin<&mut Self>, remote_path: QString) {
        let target = remote_path.to_string();
        let current_dir = self.as_ref().afc_path().to_string();
        let bundle = self.as_ref().afc_scope_bundle().to_string();
        let scope = if bundle.is_empty() {
            None
        } else {
            Some(bundle)
        };

        self.as_mut()
            .set_afc_status(QString::from(&format!("Eliminando {target}...")));
        let qt_thread = self.qt_thread();
        runtime().spawn(async move {
            match delete_path(None, &target, scope.as_deref()).await {
                Ok(()) => {
                    let _ = qt_thread.queue(move |qobj| {
                        append_log(qobj, &format!("[afc] Eliminado {target}"));
                    });
                    spawn_afc_list(qt_thread, current_dir, scope);
                }
                Err(e) => {
                    let msg = e.to_string();
                    let _ = qt_thread.queue(move |mut qobj| {
                        qobj.as_mut().set_afc_status(QString::from(&msg));
                        append_log(qobj, &format!("[afc:error] {msg}"));
                    });
                }
            }
        });
    }

    pub fn afc_mkdir(self: Pin<&mut Self>, folder_name: QString) {
        let name = folder_name.to_string().trim().to_string();
        if name.is_empty() || name.contains('/') {
            return;
        }
        let current_dir = self.as_ref().afc_path().to_string();
        let target = join_afc_path(&current_dir, &name);
        let bundle = self.as_ref().afc_scope_bundle().to_string();
        let scope = if bundle.is_empty() {
            None
        } else {
            Some(bundle)
        };

        let qt_thread = self.qt_thread();
        runtime().spawn(async move {
            match create_dir(None, &target, scope.as_deref()).await {
                Ok(()) => {
                    let _ = qt_thread.queue(move |qobj| {
                        append_log(qobj, &format!("[afc] Carpeta creada: {target}"));
                    });
                    spawn_afc_list(qt_thread, current_dir, scope);
                }
                Err(e) => {
                    let msg = e.to_string();
                    let _ = qt_thread.queue(move |mut qobj| {
                        qobj.as_mut().set_afc_status(QString::from(&msg));
                        append_log(qobj, &format!("[afc:error] {msg}"));
                    });
                }
            }
        });
    }

    pub fn afc_preview(mut self: Pin<&mut Self>, remote_path: QString) {
        let target = remote_path.to_string();
        let file_name = target.rsplit('/').next().unwrap_or("").to_string();
        let bundle = self.as_ref().afc_scope_bundle().to_string();
        let scope = if bundle.is_empty() {
            None
        } else {
            Some(bundle)
        };

        self.as_mut().set_afc_status(QString::from(&format!(
            "Cargando vista previa de {file_name}..."
        )));
        let qt_thread = self.qt_thread();
        runtime().spawn(async move {
            match download_preview_temp(None, &target, scope.as_deref()).await {
                Ok(local) => {
                    let url = format!("file://{}", local.display());
                    let _ = qt_thread.queue(move |mut qobj| {
                        qobj.as_mut()
                            .set_preview_file_name(QString::from(&file_name));
                        qobj.as_mut().set_preview_image_url(QString::from(&url));
                        qobj.as_mut()
                            .set_afc_status(QString::from(&format!("Vista previa: {file_name}")));
                    });
                }
                Err(e) => {
                    let msg = e.to_string();
                    let _ = qt_thread.queue(move |mut qobj| {
                        qobj.as_mut().set_afc_status(QString::from(&msg));
                    });
                }
            }
        });
    }

    pub fn afc_close_preview(mut self: Pin<&mut Self>) {
        self.as_mut().set_preview_image_url(QString::from(""));
        self.as_mut().set_preview_file_name(QString::from(""));
    }

    // ──────────────────── PHASE 4B: LOCAL BACKUPS ────────────────────

    pub fn refresh_backups(self: Pin<&mut Self>) {
        spawn_backups_scan(self.qt_thread());
    }

    pub fn start_backup(mut self: Pin<&mut Self>) {
        if *self.as_ref().backup_busy() {
            return;
        }
        self.as_mut().set_backup_busy(true);
        self.as_mut().set_backup_progress(0.0);
        self.as_mut().set_backup_files_count(0);
        self.as_mut().set_backup_bytes_text(QString::from("0 B"));
        self.as_mut().set_backup_status(QString::from(
            "Iniciando copia de seguridad local (desbloquea tu iPhone si pide código)...",
        ));
        append_log(
            self.as_mut(),
            "[backup] Iniciando copia local vía mobilebackup2...",
        );

        let qt_thread = self.qt_thread();
        runtime().spawn(async move {
            let root = default_backup_root();
            let progress_thread = qt_thread.clone();
            let result = run_local_backup(None, &root, move |upd| {
                let bytes_txt = if upd.bytes_total > 0 {
                    format!(
                        "{} / {}",
                        format_bytes(upd.bytes_done),
                        format_bytes(upd.bytes_total)
                    )
                } else {
                    format_bytes(upd.bytes_done)
                };
                let pct = upd.percent;
                let files = upd.files_count as i32;
                let _ = progress_thread.queue(move |mut qobj| {
                    qobj.as_mut().set_backup_progress(pct);
                    qobj.as_mut()
                        .set_backup_bytes_text(QString::from(&bytes_txt));
                    qobj.as_mut().set_backup_files_count(files);
                    qobj.as_mut().set_backup_status(QString::from(&format!(
                        "Copiando dispositivo · {:.1}% ({} archivos)",
                        pct, files
                    )));
                });
            })
            .await;

            match result {
                Ok(dest) => {
                    let p = dest.display().to_string();
                    let _ = qt_thread.queue(move |mut qobj| {
                        qobj.as_mut().set_backup_busy(false);
                        qobj.as_mut().set_backup_progress(100.0);
                        qobj.as_mut()
                            .set_backup_status(QString::from(&format!("Copia completada en {p}")));
                        append_log(qobj, &format!("[backup] Copia completada en {p}"));
                    });
                    spawn_backups_scan(qt_thread);
                }
                Err(e) => {
                    let msg = e.to_string();
                    let _ = qt_thread.queue(move |mut qobj| {
                        qobj.as_mut().set_backup_busy(false);
                        qobj.as_mut().set_backup_status(QString::from(&msg));
                        append_log(qobj, &format!("[backup:error] {msg}"));
                    });
                }
            }
        });
    }

    pub fn open_local_path(self: Pin<&mut Self>, path: QString) {
        let p = path.to_string();
        if p.is_empty() {
            return;
        }
        let target = PathBuf::from(&p);
        let dir = if target.is_file() {
            target.parent().unwrap_or(&target).to_path_buf()
        } else {
            let _ = std::fs::create_dir_all(&target);
            target
        };
        let _ = std::process::Command::new("xdg-open").arg(dir).spawn();
    }

    // ──────────────────────── PHASE 5: AIRDROP ────────────────────────

    pub fn airdrop_probe(self: Pin<&mut Self>) {
        let qt_thread = self.qt_thread();
        runtime().spawn(async move {
            let result = ios_airdrop::check().await;
            let _ = qt_thread.queue(move |mut qobj| {
                qobj.as_mut().set_airdrop_ready(result.is_ok());
                let text = result.unwrap_or_else(|problem| problem);
                qobj.as_mut().set_airdrop_check(QString::from(&text));
            });
        });
    }

    pub fn start_airdrop(mut self: Pin<&mut Self>, display_name: QString) {
        if *self.as_ref().airdrop_running() {
            return;
        }
        let name = display_name.to_string();
        if name.is_empty() {
            self.set_airdrop_status(QString::from("Escribe un nombre para aparecer en AirDrop"));
            return;
        }
        let dir = ios_airdrop::default_download_dir();
        let (answers, answers_rx) = mpsc::unbounded_channel();
        self.as_mut().rust_mut().airdrop_answers = Some(answers);
        self.as_mut().set_airdrop_running(true);
        self.as_mut().set_airdrop_name(display_name);
        self.as_mut()
            .set_airdrop_status(QString::from("Activando AirDrop..."));

        let qt_thread = self.qt_thread();
        runtime().spawn(async move {
            let events = qt_thread.clone();
            let result = ios_airdrop::receive(&name, &dir, answers_rx, move |event| {
                let _ = events.queue(move |qobj| on_airdrop_event(qobj, event));
            })
            .await;
            let _ = qt_thread.queue(move |mut qobj| {
                qobj.as_mut().rust_mut().airdrop_answers = None;
                qobj.as_mut().set_airdrop_running(false);
                qobj.as_mut().set_airdrop_peers_json(QString::from("[]"));
                clear_airdrop_request(qobj.as_mut());
                let status = match result {
                    Ok(()) => "AirDrop desactivado".to_string(),
                    Err(e) => e,
                };
                qobj.as_mut().set_airdrop_status(QString::from(&status));
                append_log(qobj.as_mut(), &format!("[airdrop] {status}"));
                qobj.airdrop_probe();
            });
        });
    }

    /// Dropping the sender ends the session, which then resets the state.
    pub fn stop_airdrop(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().airdrop_answers = None;
        self.set_airdrop_status(QString::from("Deteniendo AirDrop..."));
    }

    pub fn airdrop_accept(self: Pin<&mut Self>) {
        self.answer_airdrop(true, "Aceptado · recibiendo archivos...");
    }

    pub fn airdrop_decline(self: Pin<&mut Self>) {
        self.answer_airdrop(false, "Transferencia rechazada");
    }

    fn answer_airdrop(mut self: Pin<&mut Self>, accept: bool, status: &str) {
        let Some(id) = self.airdrop_request else {
            return;
        };
        if let Some(answers) = &self.airdrop_answers {
            let _ = answers.send(Answer { id, accept });
        }
        clear_airdrop_request(self.as_mut());
        self.set_airdrop_status(QString::from(status));
    }

    pub fn airdrop_browse(mut self: Pin<&mut Self>) {
        if *self.as_ref().airdrop_browsing() {
            return;
        }
        self.as_mut().set_airdrop_browsing(true);
        let name = self.as_ref().airdrop_name().to_string();
        let qt_thread = self.qt_thread();
        runtime().spawn(async move {
            let result = ios_airdrop::browse(&name).await;
            let _ = qt_thread.queue(move |mut qobj| {
                qobj.as_mut().set_airdrop_browsing(false);
                match result {
                    Ok(peers) => {
                        let json = serde_json::to_string(&peers).expect("peers serialize");
                        qobj.set_airdrop_peers_json(QString::from(&json));
                    }
                    Err(e) => {
                        qobj.as_mut().set_airdrop_status(QString::from(&e));
                        append_log(qobj, &format!("[airdrop:error] {e}"));
                    }
                }
            });
        });
    }

    pub fn airdrop_send(
        mut self: Pin<&mut Self>,
        peer_id: QString,
        peer_name: QString,
        urls_json: QString,
    ) {
        let urls: Vec<String> = serde_json::from_str(&urls_json.to_string()).unwrap_or_default();
        let files: Vec<PathBuf> = urls.iter().map(|url| clean_file_url(url)).collect();
        let Some(first) = files.first().and_then(|f| f.file_name()) else {
            return;
        };
        let mut what = first.to_string_lossy().into_owned();
        if files.len() > 1 {
            what = format!("{what} y {} más", files.len() - 1);
        }
        let id = self.airdrop_sends.last().map_or(0, |s| s.id + 1);
        let (peer_id, name) = (peer_id.to_string(), self.airdrop_name().to_string());
        let qt_thread = self.qt_thread();
        let task = runtime().spawn(async move {
            let mut started = Instant::now();
            let mut shown = Instant::now();
            let update = |state: String, percent: f64, finished: bool| {
                let _ = qt_thread.queue(move |mut qobj| {
                    let mut rust = qobj.as_mut().rust_mut();
                    if let Some(send) = rust.airdrop_sends.iter_mut().find(|s| s.id == id) {
                        (send.state, send.percent, send.finished) = (state, percent, finished);
                    }
                    show_sends(qobj);
                });
            };
            let result = ios_airdrop::send(&name, &peer_id, &files, |sent, total| {
                if total == 0 {
                    started = Instant::now();
                    update("Aceptado, enviando".into(), 0.0, false);
                } else if shown.elapsed().as_millis() > 250 {
                    shown = Instant::now();
                    let speed = sent as f64 / started.elapsed().as_secs_f64().max(0.1);
                    let left = (total.saturating_sub(sent)) as f64 / speed.max(1.0);
                    let state = format!(
                        "{}/s · faltan {}",
                        format_bytes(speed as u64),
                        minutes(left)
                    );
                    update(state, sent as f64 * 100.0 / total as f64, false);
                }
            })
            .await;
            match result {
                Ok(()) => update("Enviado".into(), 100.0, true),
                Err(e) => update(format!("No se pudo enviar: {e}"), 0.0, true),
            }
        });
        self.as_mut().rust_mut().airdrop_sends.push(Sending {
            id,
            what,
            peer: peer_name.to_string(),
            state: "Esperando a que acepte".into(),
            percent: 0.0,
            finished: false,
            task: task.abort_handle(),
        });
        show_sends(self);
    }

    /// Cancels the sending, or takes it off the list if it has finished.
    pub fn airdrop_cancel_send(mut self: Pin<&mut Self>, id: i32) {
        self.as_mut().rust_mut().airdrop_sends.retain(|send| {
            if send.id == id {
                send.task.abort();
            }
            send.id != id
        });
        show_sends(self);
    }

    // ──────────────────────── PHASE 6: APPLE ACCOUNT / ICLOUD ────────────────────────

    pub fn icloud_login(mut self: Pin<&mut Self>, email: QString, password: QString) {
        if *self.as_ref().icloud_busy() {
            return;
        }
        let email_s = email.to_string();
        let pass_s = password.to_string();
        let icloud_arc = Arc::clone(&self.rust().icloud_client);
        let qt_thread = self.qt_thread();

        self.as_mut().set_icloud_busy(true);
        self.as_mut()
            .set_icloud_status(QString::from("Autenticando con Apple (SRP-6a)..."));
        append_log(
            self.as_mut(),
            &format!("[icloud] Iniciando sesión SRP-6a para {email_s}..."),
        );

        runtime().spawn(async move {
            let res = {
                let mut guard = icloud_arc.lock().await;
                if guard.is_none() {
                    *guard = ICloudClient::new().ok();
                }
                match guard.as_mut() {
                    Some(c) => c.login(&email_s, &pass_s).await,
                    None => Err(ios_icloud::ICloudError::Http(
                        "No se pudo inicializar cliente HTTP".into(),
                    )),
                }
            };

            match res {
                Ok(LoginOutcome::Authenticated(sess)) => {
                    let _ = qt_thread.queue(move |mut qobj| {
                        qobj.as_mut().set_icloud_busy(false);
                        qobj.as_mut().set_icloud_needs_2fa(false);
                        qobj.as_mut().set_icloud_logged_in(true);
                        qobj.as_mut()
                            .set_icloud_user_name(QString::from(&sess.full_name));
                        qobj.as_mut()
                            .set_icloud_apple_id(QString::from(&sess.email));
                        qobj.as_mut()
                            .set_icloud_status(QString::from("Sesión iniciada"));
                        append_log(qobj, &format!("[icloud] Sesión iniciada ({})", sess.email));
                    });
                    spawn_icloud_refresh(icloud_arc, qt_thread);
                }
                Ok(LoginOutcome::Needs2FA(delivery)) => {
                    let _ = qt_thread.queue(move |mut qobj| {
                        qobj.as_mut().set_icloud_busy(false);
                        qobj.as_mut().set_icloud_needs_2fa(true);
                        show_code_delivery(qobj, &delivery);
                    });
                }
                Err(e) => {
                    let msg = e.to_string();
                    let _ = qt_thread.queue(move |mut qobj| {
                        qobj.as_mut().set_icloud_busy(false);
                        qobj.as_mut().set_icloud_status(QString::from(&msg));
                        append_log(qobj, &format!("[icloud:error] {msg}"));
                    });
                }
            }
        });
    }

    pub fn icloud_submit_2fa(mut self: Pin<&mut Self>, code: QString) {
        if *self.as_ref().icloud_busy() {
            return;
        }
        let code_s = code.to_string();
        let icloud_arc = Arc::clone(&self.rust().icloud_client);
        let qt_thread = self.qt_thread();

        self.as_mut().set_icloud_busy(true);
        self.as_mut()
            .set_icloud_status(QString::from("Validando código 2FA..."));

        runtime().spawn(async move {
            let res = {
                let mut guard = icloud_arc.lock().await;
                match guard.as_mut() {
                    Some(c) => c.submit_2fa_code(&code_s).await,
                    None => Err(ios_icloud::ICloudError::NotLoggedIn),
                }
            };

            match res {
                Ok(sess) => {
                    let _ = qt_thread.queue(move |mut qobj| {
                        qobj.as_mut().set_icloud_busy(false);
                        qobj.as_mut().set_icloud_needs_2fa(false);
                        qobj.as_mut().set_icloud_logged_in(true);
                        qobj.as_mut()
                            .set_icloud_user_name(QString::from(&sess.full_name));
                        qobj.as_mut()
                            .set_icloud_apple_id(QString::from(&sess.email));
                        qobj.as_mut()
                            .set_icloud_status(QString::from("2FA verificado · sesión guardada"));
                        append_log(qobj, &format!("[icloud] 2FA verificado ({})", sess.email));
                    });
                    spawn_icloud_refresh(icloud_arc, qt_thread);
                }
                Err(e) => {
                    let msg = e.to_string();
                    let _ = qt_thread.queue(move |mut qobj| {
                        qobj.as_mut().set_icloud_busy(false);
                        qobj.as_mut().set_icloud_status(QString::from(&msg));
                        append_log(qobj, &format!("[icloud:2fa] {msg}"));
                    });
                }
            }
        });
    }

    pub fn icloud_resend_2fa(self: Pin<&mut Self>) {
        self.icloud_request_code(false);
    }

    pub fn icloud_send_sms(self: Pin<&mut Self>) {
        self.icloud_request_code(true);
    }

    fn icloud_request_code(mut self: Pin<&mut Self>, sms: bool) {
        if *self.as_ref().icloud_busy() {
            return;
        }
        let icloud_arc = Arc::clone(&self.rust().icloud_client);
        let qt_thread = self.qt_thread();
        self.as_mut().set_icloud_busy(true);
        self.as_mut()
            .set_icloud_status(QString::from("Pidiendo un código a Apple..."));

        runtime().spawn(async move {
            let delivery = match icloud_arc.lock().await.as_mut() {
                Some(c) if sms => c.send_sms_code().await,
                Some(c) => c.deliver_2fa_code().await,
                None => CodeDelivery::Failed("sesión no iniciada".into()),
            };
            let _ = qt_thread.queue(move |mut qobj| {
                qobj.as_mut().set_icloud_busy(false);
                show_code_delivery(qobj, &delivery);
            });
        });
    }

    pub fn icloud_cancel_2fa(mut self: Pin<&mut Self>) {
        self.as_mut().set_icloud_needs_2fa(false);
        self.as_mut().set_icloud_status(QString::from(
            "Inicia sesión con tu Apple ID para acceder a iCloud",
        ));
    }

    pub fn icloud_logout(mut self: Pin<&mut Self>) {
        let icloud_arc = Arc::clone(&self.rust().icloud_client);
        runtime().spawn(async move {
            if let Some(c) = icloud_arc.lock().await.as_mut() {
                c.logout();
            }
        });
        self.as_mut().set_icloud_logged_in(false);
        self.as_mut().set_icloud_needs_2fa(false);
        self.as_mut().set_icloud_user_name(QString::from(""));
        self.as_mut().set_icloud_apple_id(QString::from(""));
        self.as_mut().set_icloud_plan_label(QString::from("iCloud"));
        self.as_mut().set_icloud_storage_json(QString::from(""));
        self.as_mut().set_icloud_devices_json(QString::from("[]"));
        self.as_mut().rust_mut().icloud_photos.clear();
        self.as_mut().set_icloud_photos_json(QString::from("[]"));
        self.as_mut().set_icloud_photos_total(0);
        self.as_mut().set_icloud_notice(QString::default());
        self.as_mut().set_icloud_drive_json(QString::from("[]"));
        self.as_mut()
            .set_icloud_status(QString::from("Sesión cerrada"));
        append_log(self.as_mut(), "[icloud] Sesión cerrada y tokens eliminados");
    }

    pub fn icloud_refresh_all(self: Pin<&mut Self>) {
        spawn_icloud_refresh(Arc::clone(&self.rust().icloud_client), self.qt_thread());
    }

    pub fn icloud_load_photos(mut self: Pin<&mut Self>, more: bool) {
        if *self.as_ref().icloud_busy() {
            return;
        }
        let offset = if more {
            self.rust().icloud_photos.len() as u64
        } else {
            0
        };
        let shared = Arc::clone(&self.rust().icloud_client);
        let qt_thread = self.qt_thread();
        self.as_mut().set_icloud_busy(true);

        runtime().spawn(async move {
            let res = with_session(&shared, |c| async move {
                c.fetch_photos(offset, PHOTOS_PAGE).await
            })
            .await;
            let _ = qt_thread.queue(move |mut qobj| {
                qobj.as_mut().set_icloud_busy(false);
                match res {
                    Ok((photos, total)) => {
                        let json = {
                            let mut rust = qobj.as_mut().rust_mut();
                            rust.icloud_photos.truncate(offset as usize);
                            rust.icloud_photos.extend(photos);
                            serde_json::to_string(&rust.icloud_photos)
                                .unwrap_or_else(|_| "[]".into())
                        };
                        qobj.as_mut().set_icloud_photos_json(QString::from(&json));
                        qobj.as_mut().set_icloud_photos_total(total as i32);
                        icloud_notice(qobj, "");
                    }
                    Err(e) => icloud_notice(qobj, &format!("Fotos: {e}")),
                }
            });
        });
    }

    pub fn icloud_download_photo(self: Pin<&mut Self>, url: QString, filename: QString) {
        let u = url.to_string();
        let f = filename.to_string();
        let shared = Arc::clone(&self.rust().icloud_client);
        let qt_thread = self.qt_thread();

        runtime().spawn(async move {
            let res = with_session(&shared, |c| {
                let (u, f) = (u.clone(), f.clone());
                async move { c.download_photo_original(&u, &f).await }
            })
            .await;
            let _ = qt_thread.queue(move |qobj| match res {
                Ok(dest) => icloud_notice(qobj, &format!("Foto guardada: {}", dest.display())),
                Err(e) => icloud_notice(qobj, &format!("Fotos: {e}")),
            });
        });
    }

    pub fn icloud_browse_drive(mut self: Pin<&mut Self>, folder_id: QString) {
        let fid = folder_id.to_string();
        let shared = Arc::clone(&self.rust().icloud_client);
        let qt_thread = self.qt_thread();
        self.as_mut().set_icloud_busy(true);

        runtime().spawn(async move {
            let res = with_session(&shared, |c| {
                let fid = fid.clone();
                async move { c.browse_drive(Some(&fid)).await }
            })
            .await;
            let _ = qt_thread.queue(move |mut qobj| {
                qobj.as_mut().set_icloud_busy(false);
                match res {
                    Ok(items) => {
                        let json = serde_json::to_string(&items).unwrap_or_else(|_| "[]".into());
                        qobj.as_mut().set_icloud_drive_json(QString::from(&json));
                        icloud_notice(qobj, "");
                    }
                    Err(e) => icloud_notice(qobj, &format!("iCloud Drive: {e}")),
                }
            });
        });
    }

    pub fn icloud_download_drive_file(
        self: Pin<&mut Self>,
        docwsid: QString,
        zone: QString,
        filename: QString,
    ) {
        let d = docwsid.to_string();
        let z = zone.to_string();
        let f = filename.to_string();
        let shared = Arc::clone(&self.rust().icloud_client);
        let qt_thread = self.qt_thread();

        runtime().spawn(async move {
            let res = with_session(&shared, |c| {
                let (d, z, f) = (d.clone(), z.clone(), f.clone());
                async move { c.download_drive_file(&d, &z, &f).await }
            })
            .await;
            let _ = qt_thread.queue(move |qobj| match res {
                Ok(dest) => icloud_notice(qobj, &format!("Archivo guardado: {}", dest.display())),
                Err(e) => icloud_notice(qobj, &format!("iCloud Drive: {e}")),
            });
        });
    }

    pub fn icloud_play_sound(
        self: Pin<&mut Self>,
        device_id: QString,
        name: QString,
        online: bool,
    ) {
        let did = device_id.to_string();
        let shared = Arc::clone(&self.rust().icloud_client);
        let qt_thread = self.qt_thread();

        runtime().spawn(async move {
            let res = with_session(&shared, |c| {
                let did = did.clone();
                async move { c.play_sound(&did).await }
            })
            .await;
            let _ = qt_thread.queue(move |qobj| {
                let text = match res {
                    Ok(()) if online => format!("{name}: Apple aceptó la orden, está sonando"),
                    Ok(()) => {
                        format!("{name} está sin conexión: sonará cuando vuelva a conectarse")
                    }
                    Err(e) => format!("No se pudo hacer sonar {name}: {e}"),
                };
                icloud_notice(qobj, &text);
            });
        });
    }

    /// Quiet refresh of batteries and locations, for the live map.
    pub fn icloud_refresh_devices(mut self: Pin<&mut Self>) {
        if self.rust().icloud_devices_loading {
            return;
        }
        self.as_mut().rust_mut().icloud_devices_loading = true;
        let shared = Arc::clone(&self.rust().icloud_client);
        let qt_thread = self.qt_thread();
        runtime().spawn(async move { load_devices(&shared, &qt_thread).await });
    }
}

/// Shows a message in the account page. An empty one clears it.
fn icloud_notice(mut qobj: Pin<&mut qobject::DeviceController>, text: &str) {
    qobj.as_mut().set_icloud_notice(QString::from(text));
    if !text.is_empty() {
        append_log(qobj, &format!("[icloud] {text}"));
    }
}

async fn load_devices(shared: &SharedClient, qt_thread: &CxxQtThread<qobject::DeviceController>) {
    let res = with_session(shared, |c| async move { c.fetch_devices().await }).await;
    let _ = qt_thread.queue(move |mut qobj| {
        qobj.as_mut().rust_mut().icloud_devices_loading = false;
        let had_failed = qobj.icloud_devices_failed;
        qobj.as_mut().rust_mut().icloud_devices_failed = res.is_err();
        match res {
            Ok(devices) => {
                let json = serde_json::to_string(&devices).unwrap_or_else(|_| "[]".into());
                qobj.as_mut().set_icloud_devices_json(QString::from(&json));
                if had_failed {
                    icloud_notice(qobj, "");
                }
            }
            Err(e) => icloud_notice(qobj, &format!("Dispositivos: {e}")),
        }
    });
}

async fn load_storage(shared: &SharedClient, qt_thread: &CxxQtThread<qobject::DeviceController>) {
    let res = with_session(shared, |c| async move { c.fetch_storage_usage().await }).await;
    if let (Ok(storage), Some(client)) = (&res, shared.lock().await.as_mut()) {
        client.remember_plan(&storage.plan_label);
    }
    let _ = qt_thread.queue(move |mut qobj| match res {
        Ok(storage) => {
            let json = serde_json::to_string(&storage).unwrap_or_default();
            qobj.as_mut()
                .set_icloud_plan_label(QString::from(&storage.plan_label));
            qobj.set_icloud_storage_json(QString::from(&json));
        }
        Err(e) => icloud_notice(qobj, &format!("Almacenamiento: {e}")),
    });
}

fn show_code_delivery(mut qobj: Pin<&mut qobject::DeviceController>, delivery: &CodeDelivery) {
    const SETTINGS_HINT: &str =
        "En el iPhone: Ajustes → tu nombre → Inicio de sesión y seguridad → Obtener código";
    let status = match delivery {
        CodeDelivery::TrustedDevice => {
            format!("Código enviado a tu iPhone. Si no aparece, usa SMS o: {SETTINGS_HINT}")
        }
        CodeDelivery::Sms(number) => format!("Código enviado por SMS a {number}"),
        CodeDelivery::Failed(e) => format!("Apple no envió el código ({e}). {SETTINGS_HINT}"),
    };
    qobj.as_mut().set_icloud_status(QString::from(&status));
    append_log(qobj, &format!("[icloud:2fa] {status}"));
}

/// Feeds the live stream to the player (and recorder) until stopped.
async fn mirror_screen(
    player: Player,
    events: mpsc::UnboundedReceiver<Input>,
    stop_flag: &AtomicBool,
    record_flag: &AtomicBool,
    qt_thread: &CxxQtThread<qobject::DeviceController>,
) -> Result<(), String> {
    let (mut stream, control) = VideoStream::connect(None)
        .await
        .map_err(|e| e.to_string())?;
    let _ = qt_thread.queue(|mut qobj| {
        qobj.as_mut().set_screen_busy(false);
        qobj.as_mut().set_screen_active(true);
        qobj.as_mut()
            .set_screen_status(QString::from("Transmitiendo en vivo por USB"));
        append_log(qobj, "[screen] Vídeo HEVC en directo");
    });
    let result = tokio::select! {
        result = play(&mut stream, &player, stop_flag, record_flag, qt_thread) => result,
        never = control_phone(control, events, qt_thread) => never,
    };
    stream.stop().await;
    result
}

/// Sends the input to the phone. Never returns: without control the video goes on.
async fn control_phone(
    control: Result<Control, String>,
    events: mpsc::UnboundedReceiver<Input>,
    qt_thread: &CxxQtThread<qobject::DeviceController>,
) -> Result<(), String> {
    let outcome = match control {
        Ok(control) => control.run(events).await.map_err(|e| e.to_string()),
        Err(e) => Err(format!("Control no disponible: {e}")),
    };
    if let Err(e) = outcome {
        log_screen_error(qt_thread, e);
    }
    std::future::pending().await
}

async fn play(
    stream: &mut VideoStream,
    player: &Player,
    stop_flag: &AtomicBool,
    record_flag: &AtomicBool,
    qt_thread: &CxxQtThread<qobject::DeviceController>,
) -> Result<(), String> {
    let mut size = None;
    let mut recorder: Option<Recorder> = None;
    let mut waiting_keyframe = false;
    let mut frames = 0;
    let mut fps_timer = Instant::now();
    let mut result = Ok(());

    while !stop_flag.load(Ordering::SeqCst) {
        let frame = match stream.next_frame().await {
            Ok(frame) => frame,
            Err(e) => {
                result = Err(e.to_string());
                break;
            }
        };

        let want_record = record_flag.load(Ordering::SeqCst);
        if want_record && recorder.is_none() && !waiting_keyframe {
            waiting_keyframe = true;
            if let Err(e) = stream.request_keyframe().await {
                result = Err(e.to_string());
                break;
            }
        } else if !want_record {
            waiting_keyframe = false;
            if let Some(rec) = recorder.take() {
                finish_recording(rec, qt_thread).await;
            }
        }

        if let Some(frame) = frame {
            if waiting_keyframe && is_keyframe(&frame) {
                waiting_keyframe = false;
                match new_recording_path()
                    .map_err(|e| e.to_string())
                    .and_then(|path| Recorder::start(&path))
                {
                    Ok(rec) => {
                        recorder = Some(rec);
                        let _ = qt_thread.queue(|qobj| qobj.set_screen_recording(true));
                    }
                    Err(e) => {
                        record_flag.store(false, Ordering::SeqCst);
                        log_screen_error(qt_thread, e);
                    }
                }
            }
            if let Some(Err(e)) = recorder.as_ref().map(|rec| rec.push(&frame)) {
                recorder = None;
                record_flag.store(false, Ordering::SeqCst);
                let _ = qt_thread.queue(|qobj| qobj.set_screen_recording(false));
                log_screen_error(qt_thread, e);
            }
            if let Err(e) = player.push(&frame) {
                result = Err(e);
                break;
            }
            frames += 1;
            if size.is_none() {
                size = player.size();
                if let Some((width, height)) = size {
                    let _ = qt_thread.queue(move |mut qobj| {
                        qobj.as_mut().set_video_width(width);
                        qobj.as_mut().set_video_height(height);
                    });
                }
            }
        }

        let elapsed = fps_timer.elapsed().as_secs_f32();
        if elapsed >= 1.0 {
            let fps = (frames as f32 / elapsed).round() as i32;
            frames = 0;
            fps_timer = Instant::now();
            let _ = qt_thread.queue(move |qobj| qobj.set_screen_fps(fps));
        }
    }

    if let Some(rec) = recorder.take() {
        finish_recording(rec, qt_thread).await;
    }
    result
}

fn log_screen_error(qt_thread: &CxxQtThread<qobject::DeviceController>, error: String) {
    let _ = qt_thread.queue(move |mut qobj| {
        qobj.as_mut().set_screen_status(QString::from(&error));
        append_log(qobj, &format!("[screen:error] {error}"));
    });
}

async fn finish_recording(rec: Recorder, qt_thread: &CxxQtThread<qobject::DeviceController>) {
    let saved = tokio::task::spawn_blocking(move || rec.finish())
        .await
        .unwrap_or_else(|e| Err(e.to_string()));
    match saved {
        Ok(path) => {
            let path = path.display().to_string();
            let _ = qt_thread.queue(move |mut qobj| {
                qobj.as_mut().set_screen_recording(false);
                qobj.as_mut().set_screen_last_output(QString::from(&path));
                append_log(qobj, &format!("[screen] Grabación guardada: {path}"));
            });
        }
        Err(e) => {
            let _ = qt_thread.queue(|qobj| qobj.set_screen_recording(false));
            log_screen_error(qt_thread, e);
        }
    }
}

/// Storage and devices at the same time; each one shows as soon as it arrives.
fn spawn_icloud_refresh(shared: SharedClient, qt_thread: CxxQtThread<qobject::DeviceController>) {
    runtime().spawn(async move {
        let _ = qt_thread.queue(|qobj| qobj.set_icloud_busy(true));
        tokio::join!(
            load_storage(&shared, &qt_thread),
            load_devices(&shared, &qt_thread)
        );
        let _ = qt_thread.queue(|qobj| qobj.set_icloud_busy(false));
    });
}
