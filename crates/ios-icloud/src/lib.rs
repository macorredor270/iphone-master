pub mod srp;

use std::collections::HashMap;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use futures::StreamExt;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use reqwest::{Client, RequestBuilder, StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use thiserror::Error;
use tokio::io::AsyncWriteExt;
use tokio::sync::Mutex;

use crate::srp::SrpClient;

const AUTH_BASE: &str = "https://idmsa.apple.com/appleauth/auth";
const SETUP_BASE: &str = "https://setup.icloud.com/setup/ws/1";
const WIDGET_KEY: &str = "d39ba9916b7251055b22c7f910e2ea796ee65e98b2ddecea8f5dde8d9d1a815d";
const ORIGIN: &str = "https://www.icloud.com";

#[derive(Debug, Error)]
pub enum ICloudError {
    #[error("Error de red con Apple/iCloud: {0}")]
    Http(String),
    #[error("Credenciales inválidas o sesión rechazada por Apple ({0})")]
    AuthFailed(String),
    #[error("Se requiere verificación en dos factores (2FA): introduce el código de 6 dígitos")]
    Requires2FA,
    #[error("Sesión de iCloud no iniciada")]
    NotLoggedIn,
    #[error("La sesión de iCloud ha caducado: cierra sesión y vuelve a entrar")]
    SessionExpired,
    #[error("Error procesando respuesta de iCloud: {0}")]
    Parse(String),
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SavedSession {
    pub email: String,
    pub dsid: String,
    pub full_name: String,
    pub session_token: String,
    pub trust_token: String,
    pub scnt: String,
    pub session_id: String,
    pub cookies: HashMap<String, String>,
    pub webservices: HashMap<String, String>,
    pub is_paid_icloud: bool,
    pub plan_label: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StorageCategory {
    pub key: String,
    pub label: String,
    pub bytes: u64,
    pub text: String,
    pub percent: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StorageSummary {
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub available_bytes: u64,
    pub total_text: String,
    pub used_text: String,
    pub available_text: String,
    pub used_percent: f64,
    pub plan_label: String,
    pub categories: Vec<StorageCategory>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ICloudDevice {
    pub id: String,
    pub name: String,
    pub model: String,
    pub battery_percent: i32,
    pub battery_status: String,
    pub online: bool,
    pub can_ring: bool,
    pub location: Option<DeviceLocation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceLocation {
    pub latitude: f64,
    pub longitude: f64,
    /// Radius in metres.
    pub accuracy: f64,
    /// Unix time in milliseconds.
    pub timestamp: i64,
    pub is_old: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ICloudPhoto {
    pub id: String,
    pub filename: String,
    pub created: String,
    pub width: i64,
    pub height: i64,
    pub thumb_url: String,
    pub download_url: String,
    pub thumb_local: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ICloudDriveItem {
    pub drivewsid: String,
    pub docwsid: String,
    pub zone: String,
    pub name: String,
    pub is_folder: bool,
    pub size: u64,
    pub size_text: String,
    pub modified: String,
}

#[derive(Debug, Clone)]
pub enum LoginOutcome {
    Authenticated(Box<SavedSession>),
    Needs2FA(CodeDelivery),
}

/// Where Apple says it sent the 2FA code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CodeDelivery {
    TrustedDevice,
    Sms(String),
    /// Nothing was sent; the user can still read a code in the iPhone settings.
    Failed(String),
}

#[derive(Clone)]
pub struct ICloudClient {
    http: Client,
    cookie_jar: Arc<reqwest::cookie::Jar>,
    session: SavedSession,
    pending_scnt: String,
    pending_session_id: String,
    pending_email: String,
    auth_attributes: String,
    /// Phone the current code was texted to; `None` when it went to a trusted device.
    sms_phone: Option<Value>,
    client_id: String,
    account_country: String,
    /// Counts the times Apple renewed the web session.
    renewals: u32,
}

impl ICloudClient {
    pub fn new() -> Result<Self, ICloudError> {
        let jar = Arc::new(reqwest::cookie::Jar::default());
        let http = Client::builder()
            .cookie_provider(Arc::clone(&jar))
            .user_agent("Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/134.0.0.0 Safari/537.36")
            .build()
            .map_err(|e| ICloudError::Http(e.to_string()))?;

        let mut client = Self {
            http,
            cookie_jar: jar,
            session: SavedSession::default(),
            pending_scnt: String::new(),
            pending_session_id: String::new(),
            pending_email: String::new(),
            auth_attributes: String::new(),
            sms_phone: None,
            client_id: format!("auth-{}", uuid::Uuid::new_v4()),
            account_country: String::new(),
            renewals: 0,
        };
        let _ = client.load_saved_session();
        Ok(client)
    }

    pub fn session(&self) -> &SavedSession {
        &self.session
    }

    pub fn is_logged_in(&self) -> bool {
        !self.session.dsid.is_empty() && !self.session.session_token.is_empty()
    }

    pub fn session_file_path() -> PathBuf {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("iphone-master")
            .join("icloud-session.json")
    }

    fn load_saved_session(&mut self) -> Result<(), ICloudError> {
        let path = Self::session_file_path();
        let raw = std::fs::read_to_string(&path).map_err(|e| ICloudError::Parse(e.to_string()))?;
        let saved: SavedSession =
            serde_json::from_str(&raw).map_err(|e| ICloudError::Parse(e.to_string()))?;
        if let Ok(url) = reqwest::Url::parse("https://icloud.com/") {
            for (k, v) in &saved.cookies {
                self.cookie_jar
                    .add_cookie_str(&format!("{k}={v}; Domain=.icloud.com; Path=/"), &url);
            }
        }
        self.session = saved;
        Ok(())
    }

    fn persist_session(&self) {
        let path = Self::session_file_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(&self.session) {
            if std::fs::write(&path, json).is_ok() {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
                }
            }
        }
    }

    pub fn logout(&mut self) {
        self.session = SavedSession::default();
        self.pending_scnt.clear();
        self.pending_session_id.clear();
        self.pending_email.clear();
        let _ = std::fs::remove_file(Self::session_file_path());
    }

    fn auth_headers(&self, scnt: Option<&str>, session_id: Option<&str>) -> HeaderMap {
        let mut h = HeaderMap::new();
        h.insert(
            "Accept",
            HeaderValue::from_static("application/json, text/javascript"),
        );
        h.insert("Content-Type", HeaderValue::from_static("application/json"));
        h.insert("Origin", HeaderValue::from_static(ORIGIN));
        h.insert(
            "Referer",
            HeaderValue::from_static("https://www.icloud.com/"),
        );
        h.insert(
            HeaderName::from_static("x-apple-widget-key"),
            HeaderValue::from_static(WIDGET_KEY),
        );
        h.insert(
            HeaderName::from_static("x-apple-oauth-client-id"),
            HeaderValue::from_static(WIDGET_KEY),
        );
        h.insert(
            HeaderName::from_static("x-apple-oauth-client-type"),
            HeaderValue::from_static("firstPartyAuth"),
        );
        h.insert(
            HeaderName::from_static("x-apple-oauth-redirect-uri"),
            HeaderValue::from_static(ORIGIN),
        );
        h.insert(
            HeaderName::from_static("x-apple-oauth-require-grant-code"),
            HeaderValue::from_static("true"),
        );
        h.insert(
            HeaderName::from_static("x-apple-oauth-response-mode"),
            HeaderValue::from_static("web_message"),
        );
        h.insert(
            HeaderName::from_static("x-apple-oauth-response-type"),
            HeaderValue::from_static("code"),
        );
        if let Ok(cid) = HeaderValue::from_str(&self.client_id) {
            h.insert(HeaderName::from_static("x-apple-oauth-state"), cid.clone());
            h.insert(HeaderName::from_static("x-apple-frame-id"), cid);
        }
        if let Some(s) = scnt.filter(|v| !v.is_empty()) {
            if let Ok(val) = HeaderValue::from_str(s) {
                h.insert(HeaderName::from_static("scnt"), val);
            }
        }
        if let Some(sid) = session_id.filter(|v| !v.is_empty()) {
            if let Ok(val) = HeaderValue::from_str(sid) {
                h.insert(HeaderName::from_static("x-apple-id-session-id"), val);
            }
        }
        if !self.auth_attributes.is_empty() {
            if let Ok(val) = HeaderValue::from_str(&self.auth_attributes) {
                h.insert(HeaderName::from_static("x-apple-auth-attributes"), val);
            }
        }
        h
    }

    fn icloud_headers(&self) -> HeaderMap {
        let mut h = HeaderMap::new();
        h.insert("Origin", HeaderValue::from_static(ORIGIN));
        h.insert(
            "Referer",
            HeaderValue::from_static("https://www.icloud.com/"),
        );
        h.insert("Accept", HeaderValue::from_static("application/json"));
        h
    }

    pub async fn login(
        &mut self,
        email: &str,
        password: &str,
    ) -> Result<LoginOutcome, ICloudError> {
        let email = email.trim();
        self.client_id = format!("auth-{}", uuid::Uuid::new_v4());
        self.pending_scnt.clear();
        self.pending_session_id.clear();
        self.pending_email = email.to_string();
        self.auth_attributes.clear();
        self.sms_phone = None;
        self.open_auth_session().await?;

        // Step 1: SRP Init (retry once if Apple asks for session refresh -900007)
        let mut srp = SrpClient::new();
        let mut init_json: Option<Value> = None;

        for attempt in 0..2 {
            srp = SrpClient::new();
            let init_body = json!({
                "a": srp.public_key_b64(),
                "accountName": email,
                "protocols": ["s2k", "s2k_fo"]
            });
            let init_res = self
                .http
                .post(format!("{AUTH_BASE}/signin/init"))
                .headers(
                    self.auth_headers(Some(&self.pending_scnt), Some(&self.pending_session_id)),
                )
                .json(&init_body)
                .send()
                .await
                .map_err(|e| ICloudError::Http(e.to_string()))?;

            self.capture_auth_headers(init_res.headers());

            if init_res.status().is_success() {
                init_json = Some(
                    init_res
                        .json()
                        .await
                        .map_err(|e| ICloudError::Parse(e.to_string()))?,
                );
                break;
            }

            let code = init_res.status();
            let text = init_res.text().await.unwrap_or_default();
            if attempt == 0 && text.contains("-900007") {
                continue;
            }
            return Err(ICloudError::AuthFailed(format_apple_error(code, &text)));
        }

        let init_json = init_json.ok_or_else(|| ICloudError::AuthFailed("init fallido".into()))?;

        let salt_b64 = init_json["salt"]
            .as_str()
            .ok_or_else(|| ICloudError::Parse("Falta salt SRP".into()))?;
        let b_b64 = init_json["b"]
            .as_str()
            .ok_or_else(|| ICloudError::Parse("Falta b SRP".into()))?;
        let c_val = init_json["c"]
            .as_str()
            .ok_or_else(|| ICloudError::Parse("Falta c SRP".into()))?;
        let iterations = init_json["iteration"].as_u64().unwrap_or(20000) as u32;
        let protocol = init_json["protocol"].as_str().unwrap_or("s2k");

        let salt = B64
            .decode(salt_b64)
            .map_err(|e| ICloudError::Parse(e.to_string()))?;
        let server_b = B64
            .decode(b_b64)
            .map_err(|e| ICloudError::Parse(e.to_string()))?;

        let proof = srp
            .compute_proof(email, password, &salt, &server_b, iterations, protocol)
            .map_err(ICloudError::Parse)?;

        // Step 2: SRP Complete (reusing exact same client_id, scnt & session_id)
        let trust_tokens = if !self.session.trust_token.is_empty() && self.session.email == email {
            json!([self.session.trust_token])
        } else {
            json!([])
        };
        let complete_body = json!({
            "accountName": email,
            "c": c_val,
            "m1": proof.m1_b64,
            "m2": proof.m2_b64,
            "rememberMe": true,
            "trustTokens": trust_tokens,
        });

        let comp_res = self
            .http
            .post(format!(
                "{AUTH_BASE}/signin/complete?isRememberMeEnabled=true"
            ))
            .headers(self.auth_headers(Some(&self.pending_scnt), Some(&self.pending_session_id)))
            .json(&complete_body)
            .send()
            .await
            .map_err(|e| ICloudError::Http(e.to_string()))?;

        let status = comp_res.status();
        self.capture_auth_headers(comp_res.headers());

        if status == StatusCode::CONFLICT {
            return Ok(LoginOutcome::Needs2FA(self.deliver_2fa_code().await));
        }
        if !status.is_success() {
            let body = comp_res.text().await.unwrap_or_default();
            return Err(ICloudError::AuthFailed(format_apple_error(status, &body)));
        }

        if self.session.session_token.is_empty() {
            return Ok(LoginOutcome::Needs2FA(self.deliver_2fa_code().await));
        }

        self.session.email = email.to_string();
        self.session.scnt = self.pending_scnt.clone();
        self.session.session_id = self.pending_session_id.clone();

        let needs_2fa = self.complete_account_login().await?;
        if needs_2fa {
            return Ok(LoginOutcome::Needs2FA(self.deliver_2fa_code().await));
        }
        Ok(LoginOutcome::Authenticated(Box::new(self.session.clone())))
    }

    /// Opens the sign-in session the way icloud.com does; its headers bind the later steps.
    async fn open_auth_session(&mut self) -> Result<(), ICloudError> {
        let res = self
            .http
            .get(format!("{AUTH_BASE}/authorize/signin"))
            .query(&[
                ("frame_id", self.client_id.as_str()),
                ("skVersion", "7"),
                ("iframeid", self.client_id.as_str()),
                ("client_id", WIDGET_KEY),
                ("response_type", "code"),
                ("redirect_uri", ORIGIN),
                ("response_mode", "web_message"),
                ("state", self.client_id.as_str()),
                ("authVersion", "latest"),
            ])
            .send()
            .await
            .map_err(|e| ICloudError::Http(e.to_string()))?;
        self.capture_auth_headers(res.headers());
        if !res.status().is_success() {
            return Err(ICloudError::Http(format!(
                "inicio de sesión: HTTP {}",
                res.status()
            )));
        }
        Ok(())
    }

    /// Sends a code to the trusted devices, or by SMS if Apple refuses the push.
    pub async fn deliver_2fa_code(&mut self) -> CodeDelivery {
        match self.trigger_2fa_push().await {
            Ok(true) => CodeDelivery::TrustedDevice,
            _ => self.send_sms_code().await,
        }
    }

    pub async fn send_sms_code(&mut self) -> CodeDelivery {
        match self.try_send_sms_code().await {
            Ok(number) => CodeDelivery::Sms(number),
            Err(e) => CodeDelivery::Failed(e.to_string()),
        }
    }

    async fn try_send_sms_code(&mut self) -> Result<String, ICloudError> {
        let options: Value = self
            .http
            .get(AUTH_BASE)
            .headers(self.auth_headers(Some(&self.pending_scnt), Some(&self.pending_session_id)))
            .send()
            .await
            .map_err(|e| ICloudError::Http(e.to_string()))?
            .json()
            .await
            .map_err(|e| ICloudError::Parse(e.to_string()))?;
        let phone = trusted_phone(&options).ok_or_else(|| {
            ICloudError::AuthFailed("la cuenta no tiene teléfono de confianza".into())
        })?;
        let mut payload = json!({ "id": phone["id"] });
        if let Some(non_fteu) = phone["nonFTEU"].as_bool() {
            payload["nonFTEU"] = json!(non_fteu);
        }

        let res = self
            .http
            .put(format!("{AUTH_BASE}/verify/phone"))
            .headers(self.auth_headers(Some(&self.pending_scnt), Some(&self.pending_session_id)))
            .json(&json!({ "phoneNumber": payload, "mode": "sms" }))
            .send()
            .await
            .map_err(|e| ICloudError::Http(e.to_string()))?;
        self.capture_auth_headers(res.headers());
        if !res.status().is_success() {
            let status = res.status();
            let body = res.text().await.unwrap_or_default();
            return Err(ICloudError::AuthFailed(format_apple_error(status, &body)));
        }
        self.sms_phone = Some(payload);
        Ok(phone["numberWithDialCode"]
            .as_str()
            .or_else(|| phone["obfuscatedNumber"].as_str())
            .unwrap_or("tu teléfono de confianza")
            .to_string())
    }

    /// Triggers Apple to push the 6-digit 2FA popup to trusted iOS/macOS devices.
    /// Required by Apple's 2026 auth flow (`PUT /verify/trusteddevice/securitycode` with empty body).
    pub async fn trigger_2fa_push(&mut self) -> Result<bool, ICloudError> {
        let mut headers =
            self.auth_headers(Some(&self.pending_scnt), Some(&self.pending_session_id));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        let res = self
            .http
            .put(format!("{AUTH_BASE}/verify/trusteddevice/securitycode"))
            .headers(headers)
            .send()
            .await
            .map_err(|e| ICloudError::Http(e.to_string()))?;

        self.capture_auth_headers(res.headers());
        let sent = res.status().is_success();
        if sent {
            self.sms_phone = None;
        }
        Ok(sent)
    }

    fn capture_auth_headers(&mut self, headers: &HeaderMap) {
        let scnt = header_str(headers, "scnt");
        if !scnt.is_empty() {
            self.pending_scnt = scnt;
        }
        let sid = header_str(headers, "x-apple-id-session-id");
        if !sid.is_empty() {
            self.pending_session_id = sid;
        }
        let stoken = header_str(headers, "x-apple-session-token");
        if !stoken.is_empty() {
            self.session.session_token = stoken;
        }
        let ttoken = header_str(headers, "x-apple-twosv-trust-token");
        if !ttoken.is_empty() {
            self.session.trust_token = ttoken;
        }
        let attributes = header_str(headers, "x-apple-auth-attributes");
        if !attributes.is_empty() {
            self.auth_attributes = attributes;
        }
        let country = header_str(headers, "x-apple-id-account-country");
        if !country.is_empty() {
            self.account_country = country;
        }
    }

    pub async fn submit_2fa_code(&mut self, code: &str) -> Result<SavedSession, ICloudError> {
        let clean = code.trim().replace(' ', "");
        let (path, body) = match &self.sms_phone {
            Some(phone) => (
                "verify/phone/securitycode",
                json!({ "phoneNumber": phone, "securityCode": { "code": clean }, "mode": "sms" }),
            ),
            None => (
                "verify/trusteddevice/securitycode",
                json!({ "securityCode": { "code": clean } }),
            ),
        };
        let verify_res = self
            .http
            .post(format!("{AUTH_BASE}/{path}"))
            .headers(self.auth_headers(Some(&self.pending_scnt), Some(&self.pending_session_id)))
            .json(&body)
            .send()
            .await
            .map_err(|e| ICloudError::Http(e.to_string()))?;

        self.capture_auth_headers(verify_res.headers());

        let st = verify_res.status();
        let repair = !header_str(verify_res.headers(), "x-apple-repair-session-token").is_empty();
        let body = verify_res.text().await.unwrap_or_default();
        if !code_accepted(st, repair, &body) {
            return Err(ICloudError::AuthFailed(format_apple_error(st, &body)));
        }

        // Request 2SV trust token so future logins skip 2FA
        let trust_res = self
            .http
            .get(format!("{AUTH_BASE}/2sv/trust"))
            .headers(self.auth_headers(Some(&self.pending_scnt), Some(&self.pending_session_id)))
            .send()
            .await
            .map_err(|e| ICloudError::Http(e.to_string()))?;

        self.capture_auth_headers(trust_res.headers());
        if !trust_res.status().is_success() {
            let st = trust_res.status();
            let body = trust_res.text().await.unwrap_or_default();
            return Err(ICloudError::AuthFailed(format_apple_error(st, &body)));
        }

        self.session.email = self.pending_email.clone();
        self.session.scnt = self.pending_scnt.clone();
        self.session.session_id = self.pending_session_id.clone();

        if self.complete_account_login().await? {
            return Err(ICloudError::AuthFailed(
                "Apple aceptó el código pero no marcó esta sesión como de confianza".into(),
            ));
        }
        Ok(self.session.clone())
    }

    pub async fn complete_account_login(&mut self) -> Result<bool, ICloudError> {
        if self.session.session_token.is_empty() {
            return Err(ICloudError::NotLoggedIn);
        }

        let mut body = json!({
            "dsWebAuthToken": self.session.session_token,
            "extended_login": true,
            "trustToken": self.session.trust_token,
        });
        if !self.account_country.is_empty() {
            body["accountCountryCode"] = json!(self.account_country);
        }

        let res = self
            .http
            .post(format!("{SETUP_BASE}/accountLogin"))
            .headers(self.icloud_headers())
            .json(&body)
            .send()
            .await
            .map_err(|e| ICloudError::Http(e.to_string()))?;

        if !res.status().is_success() {
            let st = res.status();
            let text = res.text().await.unwrap_or_default();
            return Err(ICloudError::AuthFailed(format_apple_error(st, &text)));
        }

        for val in res.headers().get_all(reqwest::header::SET_COOKIE) {
            if let Ok(s) = val.to_str() {
                if let Some(pair) = s.split(';').next() {
                    if let Some((k, v)) = pair.split_once('=') {
                        self.session
                            .cookies
                            .insert(k.trim().to_string(), v.trim().to_string());
                    }
                }
            }
        }

        let data: Value = res
            .json()
            .await
            .map_err(|e| ICloudError::Parse(e.to_string()))?;

        let hsa_version = data["dsInfo"]["hsaVersion"].as_i64().unwrap_or(0);
        let challenge_req = data["hsaChallengeRequired"].as_bool().unwrap_or(false);
        let trusted_browser = data["hsaTrustedBrowser"].as_bool().unwrap_or(true);

        if let Some(ds) = data.get("dsInfo") {
            self.session.dsid = ds["dsid"].as_str().unwrap_or_default().to_string();
            self.session.full_name = ds["fullName"]
                .as_str()
                .or_else(|| ds["firstName"].as_str())
                .unwrap_or(&self.session.email)
                .to_string();
            if let Some(aid) = ds["appleId"].as_str() {
                self.session.email = aid.to_string();
            }
            self.session.is_paid_icloud = ds["isPaidDeveloper"].as_bool().unwrap_or(false)
                || data["hasMinimumDeviceForPhotosWeb"]
                    .as_bool()
                    .unwrap_or(false);
        }

        if let Some(ws) = data.get("webservices").and_then(|v| v.as_object()) {
            self.session.webservices.clear();
            for (name, svc) in ws {
                if let Some(url) = svc.get("url").and_then(|u| u.as_str()) {
                    self.session
                        .webservices
                        .insert(name.clone(), url.to_string());
                }
            }
        }

        if hsa_version >= 1 && (challenge_req || !trusted_browser) {
            return Ok(true);
        }

        self.renewals += 1;
        self.persist_session();
        Ok(false)
    }

    pub fn remember_plan(&mut self, plan_label: &str) {
        if self.is_logged_in() && self.session.plan_label != plan_label {
            self.session.plan_label = plan_label.to_string();
            self.persist_session();
        }
    }

    fn service(&self, name: &str) -> Result<&str, ICloudError> {
        if !self.is_logged_in() {
            return Err(ICloudError::NotLoggedIn);
        }
        self.session
            .webservices
            .get(name)
            .map(|url| url.trim_end_matches('/'))
            .ok_or_else(|| ICloudError::Parse(format!("Apple no ofrece el servicio {name}")))
    }

    async fn request(&self, request: RequestBuilder) -> Result<Value, ICloudError> {
        let res = request
            .headers(self.icloud_headers())
            .send()
            .await
            .map_err(http_error)?;
        check_status(res.status())?;
        res.json()
            .await
            .map_err(|e| ICloudError::Parse(e.to_string()))
    }

    /// Writes beside `dest` first, so a broken download never looks complete.
    async fn download(&self, url: &str, dest: &Path) -> Result<(), ICloudError> {
        let mut res = self.http.get(url).send().await.map_err(http_error)?;
        check_status(res.status())?;
        let partial = dest.with_extension(format!("{}.part", uuid::Uuid::new_v4()));
        let mut file = tokio::fs::File::create(&partial)
            .await
            .map_err(http_error)?;
        let written = async {
            while let Some(chunk) = res.chunk().await.map_err(http_error)? {
                file.write_all(&chunk).await.map_err(http_error)?;
            }
            file.flush().await.map_err(http_error)?;
            tokio::fs::rename(&partial, dest).await.map_err(http_error)
        }
        .await;
        if written.is_err() {
            let _ = tokio::fs::remove_file(&partial).await;
        }
        written
    }

    pub async fn fetch_storage_usage(&self) -> Result<StorageSummary, ICloudError> {
        let base = self.service("account")?.trim_end_matches("/setup/ws/1");
        let url = format!(
            "{base}/setup/ws/1/storageUsageInfo?dsid={}",
            self.session.dsid
        );
        let data = self.request(self.http.get(url)).await?;
        Ok(parse_storage_usage_json(&data))
    }

    async fn find_my(&self, action: &str, mut body: Value) -> Result<Value, ICloudError> {
        let url = format!(
            "{}/fmipservice/client/web/{action}?dsid={}",
            self.service("findme")?,
            self.session.dsid
        );
        body["clientContext"] = json!({
            "appName": "iCloud Find (Web)",
            "appVersion": "2.0",
            "apiVersion": "3.0",
            "deviceListVersion": 1,
            "fmly": true,
            "inactiveTime": 0,
            "shouldLocate": true,
            "selectedDevice": "all"
        });
        let data = self.request(self.http.post(url).json(&body)).await?;
        match data["statusCode"].as_str() {
            None | Some("200") => Ok(data),
            Some(code) => Err(ICloudError::Http(format!("Buscar respondió {code}"))),
        }
    }

    pub async fn fetch_devices(&self) -> Result<Vec<ICloudDevice>, ICloudError> {
        let data = self.find_my("refreshClient", json!({})).await?;
        Ok(parse_devices_json(&data))
    }

    pub async fn play_sound(&self, device_id: &str) -> Result<(), ICloudError> {
        let body = json!({ "device": device_id, "subject": "Alerta de Buscar" });
        self.find_my("playSound", body).await.map(|_| ())
    }

    async fn photo_query(&self, path: &str, body: Value) -> Result<Value, ICloudError> {
        let url = format!(
            "{}/database/1/com.apple.photos.cloud/production/private/{path}\
             ?remapEnums=true&getCurrentSyncToken=true&dsid={}",
            self.service("ckdatabasews")?,
            self.session.dsid
        );
        self.request(self.http.post(url).json(&body)).await
    }

    /// Newest photos after skipping `offset`, with their thumbnails on disk, and the library size.
    pub async fn fetch_photos(
        &self,
        offset: u64,
        limit: u64,
    ) -> Result<(Vec<ICloudPhoto>, u64), ICloudError> {
        let count = self
            .photo_query(
                "internal/records/query/batch",
                json!({ "batch": [{
                    "resultsLimit": 1,
                    "query": {
                        "recordType": "HyperionIndexCountLookup",
                        "filterBy": {
                            "fieldName": "indexCountID",
                            "comparator": "IN",
                            "fieldValue": {
                                "type": "STRING_LIST",
                                "value": ["CPLAssetByAssetDateWithoutHiddenOrDeleted"]
                            }
                        }
                    },
                    "zoneWide": true,
                    "zoneID": { "zoneName": "PrimarySync" }
                }] }),
            )
            .await?;
        let total = count["batch"][0]["records"][0]["fields"]["itemCount"]["value"]
            .as_u64()
            .ok_or_else(|| ICloudError::Parse("Apple no dio el número de fotos".into()))?;
        // Descending pages start at the newest rank: from rank 0 Apple returns nothing.
        let Some(start) = total.checked_sub(offset + 1) else {
            return Ok((Vec::new(), total));
        };

        let equals = |name: &str, kind: &str, value: Value| {
            json!({
                "fieldName": name,
                "comparator": "EQUALS",
                "fieldValue": { "type": kind, "value": value }
            })
        };
        let data = self
            .photo_query(
                "records/query",
                json!({
                    "query": {
                        "recordType": "CPLAssetAndMasterByAssetDateWithoutHiddenOrDeleted",
                        "filterBy": [
                            equals("startRank", "INT64", json!(start)),
                            equals("direction", "STRING", json!("DESCENDING")),
                        ]
                    },
                    // Each photo is two records: the asset and its master.
                    "resultsLimit": limit * 2,
                    "desiredKeys": [
                        "filenameEnc", "resOriginalWidth", "resOriginalHeight", "resOriginalRes",
                        "resJPEGThumbRes", "resJPEGMedRes", "assetDate", "masterRef"
                    ],
                    "zoneID": { "zoneName": "PrimarySync" }
                }),
            )
            .await?;

        let thumbs = cache_dir().join("icloud-thumbs");
        create_private_dir(&thumbs).await.map_err(http_error)?;
        let photos = futures::stream::iter(parse_photos_json(&data))
            .map(|photo| self.with_thumbnail(photo, &thumbs))
            .buffered(16)
            .collect()
            .await;
        Ok((photos, total))
    }

    async fn with_thumbnail(&self, mut photo: ICloudPhoto, dir: &Path) -> ICloudPhoto {
        let safe_id: String = photo
            .id
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        let dest = dir.join(format!("{safe_id}.jpg"));
        // A photo without thumbnail still shows its name and can be downloaded.
        if dest.is_file()
            || (!photo.thumb_url.is_empty() && self.download(&photo.thumb_url, &dest).await.is_ok())
        {
            photo.thumb_local = format!("file://{}", dest.display());
        }
        photo
    }

    pub async fn download_photo_original(
        &self,
        download_url: &str,
        filename: &str,
    ) -> Result<PathBuf, ICloudError> {
        let dir = home().join("Pictures").join("iPhoneMaster").join("iCloud");
        self.download_into(download_url, &dir, filename, "foto.jpg")
            .await
    }

    async fn download_into(
        &self,
        url: &str,
        dir: &Path,
        filename: &str,
        fallback: &str,
    ) -> Result<PathBuf, ICloudError> {
        tokio::fs::create_dir_all(dir).await.map_err(http_error)?;
        let name = Path::new(filename)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(fallback);
        let dest = dir.join(name);
        self.download(url, &dest).await?;
        Ok(dest)
    }

    pub async fn browse_drive(
        &self,
        folder_id: Option<&str>,
    ) -> Result<Vec<ICloudDriveItem>, ICloudError> {
        let target_id = folder_id
            .filter(|s| !s.is_empty())
            .unwrap_or("FOLDER::com.apple.CloudDocs::root");
        let url = format!(
            "{}/retrieveItemDetailsInFolders?dsid={}",
            self.service("drivews")?,
            self.session.dsid
        );
        let body = json!([{ "drivewsid": target_id, "partialData": false }]);
        let data = self.request(self.http.post(url).json(&body)).await?;
        Ok(parse_drive_json(&data))
    }

    pub async fn download_drive_file(
        &self,
        docwsid: &str,
        zone: &str,
        filename: &str,
    ) -> Result<PathBuf, ICloudError> {
        let url = format!(
            "{}/ws/{zone}/download/by_id?document_id={docwsid}&dsid={}",
            self.service("docws")?,
            self.session.dsid
        );
        let meta = self.request(self.http.get(url)).await?;
        let url = meta["data_token"]["url"]
            .as_str()
            .ok_or_else(|| ICloudError::Parse("No se encontró URL de descarga de Drive".into()))?;
        let dir = home().join("Downloads").join("iCloudDrive");
        self.download_into(url, &dir, filename, "archivo").await
    }
}

pub type SharedClient = Arc<Mutex<Option<ICloudClient>>>;

/// Runs `call` without holding the lock, so requests run in parallel. If Apple says the web
/// session expired, renews it once with the saved token and tries again.
pub async fn with_session<T, F, Fut>(shared: &SharedClient, call: F) -> Result<T, ICloudError>
where
    F: Fn(ICloudClient) -> Fut,
    Fut: Future<Output = Result<T, ICloudError>>,
{
    let client = shared
        .lock()
        .await
        .clone()
        .ok_or(ICloudError::NotLoggedIn)?;
    let renewals = client.renewals;
    match call(client).await {
        Err(ICloudError::SessionExpired) => {}
        done => return done,
    }
    let renewed = {
        let mut guard = shared.lock().await;
        let client = guard.as_mut().ok_or(ICloudError::NotLoggedIn)?;
        // Another request may have renewed it while this one waited.
        if client.renewals == renewals && client.complete_account_login().await? {
            return Err(ICloudError::SessionExpired);
        }
        client.clone()
    };
    call(renewed).await
}

fn http_error(e: impl std::fmt::Display) -> ICloudError {
    ICloudError::Http(e.to_string())
}

fn check_status(status: StatusCode) -> Result<(), ICloudError> {
    match status.as_u16() {
        401 | 421 | 450 => Err(ICloudError::SessionExpired),
        _ if status.is_success() => Ok(()),
        _ => Err(ICloudError::Http(format!("HTTP {status}"))),
    }
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into()))
}

pub fn cache_dir() -> PathBuf {
    home().join(".cache").join("iphone-master")
}

async fn create_private_dir(dir: &Path) -> std::io::Result<()> {
    tokio::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)
        .await
}

pub fn parse_devices_json(data: &Value) -> Vec<ICloudDevice> {
    let mut devices = Vec::new();
    for item in data["content"].as_array().into_iter().flatten() {
        let id = item["id"].as_str().unwrap_or_default().to_string();
        if id.is_empty() {
            continue;
        }
        let battery_status = item["batteryStatus"].as_str().unwrap_or("Unknown");
        // Apple sends level 0 with status "Unknown" when it has no reading.
        let battery_percent = item["batteryLevel"]
            .as_f64()
            .filter(|level| *level > 0.0 || battery_status != "Unknown")
            .map_or(-1, |level| (level * 100.0).round() as i32);
        let place = &item["location"];
        let location = place["latitude"]
            .as_f64()
            .zip(place["longitude"].as_f64())
            .map(|(latitude, longitude)| DeviceLocation {
                latitude,
                longitude,
                accuracy: place["horizontalAccuracy"].as_f64().unwrap_or(0.0),
                timestamp: place["timeStamp"].as_i64().unwrap_or(0),
                is_old: place["isOld"].as_bool().unwrap_or(false),
            });
        devices.push(ICloudDevice {
            id,
            name: item["name"]
                .as_str()
                .unwrap_or("Dispositivo Apple")
                .to_string(),
            model: item["modelDisplayName"]
                .as_str()
                .or_else(|| item["deviceDisplayName"].as_str())
                .unwrap_or("Apple")
                .to_string(),
            battery_percent,
            battery_status: battery_status.to_string(),
            online: item["deviceStatus"].as_str() == Some("200"),
            can_ring: item["features"]["SND"].as_bool().unwrap_or(false),
            location,
        });
    }
    devices
}

fn header_str(headers: &HeaderMap, key: &str) -> String {
    headers
        .get(key)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_string()
}

/// Apple may accept a code yet answer 409 (`securityCode.valid`) or 412 (account repair pending).
fn code_accepted(status: StatusCode, repair_session: bool, body: &str) -> bool {
    status.is_success()
        || (status == StatusCode::PRECONDITION_FAILED && repair_session)
        || (status == StatusCode::CONFLICT
            && serde_json::from_str::<Value>(body)
                .is_ok_and(|v| v["securityCode"]["valid"] == json!(true)))
}

fn trusted_phone(options: &Value) -> Option<&Value> {
    let nested = &options["phoneNumberVerification"];
    [
        &options["trustedPhoneNumber"],
        &nested["trustedPhoneNumber"],
        &options["trustedPhoneNumbers"][0],
        &nested["trustedPhoneNumbers"][0],
    ]
    .into_iter()
    .find(|phone| !phone["id"].is_null())
}

fn format_apple_error(status: StatusCode, body: &str) -> String {
    if let Ok(val) = serde_json::from_str::<Value>(body) {
        if let Some(first) = val["serviceErrors"].as_array().and_then(|a| a.first()) {
            let code = first["code"].as_str().unwrap_or("");
            let msg = first["message"].as_str().unwrap_or("");
            return match code {
                "-20101" => "Correo o contraseña incorrectos (usa tu contraseña principal de Apple, no una contraseña específica de app).".into(),
                "-21669" => "Código 2FA incorrecto o caducado. Inténtalo de nuevo.".into(),
                "-20209" => "Tu cuenta de Apple está bloqueada temporalmente por seguridad.".into(),
                _ if !msg.is_empty() => format!("{msg} ({code})"),
                _ => format!("Error Apple {status} ({code})"),
            };
        }
    }
    format!("HTTP {status}")
}

pub fn parse_storage_usage_json(data: &Value) -> StorageSummary {
    let info = &data["storageUsageInfo"];
    let total = info["totalStorageInBytes"].as_u64().unwrap_or(0);
    let used = info["usedStorageInBytes"].as_u64().unwrap_or(0);
    let avail = info["availableStorageInBytes"]
        .as_u64()
        .unwrap_or_else(|| total.saturating_sub(used));
    let paid = info["paidStorageInBytes"].as_u64().unwrap_or(0);

    let plan_label = if paid > 0 {
        format!("iCloud+ · {}", format_bytes(total))
    } else if total > 0 {
        format!("iCloud Gratis · {}", format_bytes(total))
    } else {
        "iCloud".to_string()
    };

    let mut categories = Vec::new();
    if let Some(arr) = data["storageUsageByMedia"].as_array() {
        for item in arr {
            let key = item["mediaKey"].as_str().unwrap_or("other").to_string();
            let label = item["displayLabel"].as_str().unwrap_or(&key).to_string();
            let bytes = item["usageInBytes"].as_u64().unwrap_or(0);
            let pct = if total > 0 {
                (bytes as f64 / total as f64) * 100.0
            } else {
                0.0
            };
            categories.push(StorageCategory {
                key,
                label,
                bytes,
                text: format_bytes(bytes),
                percent: pct.clamp(0.0, 100.0),
            });
        }
    }

    let used_percent = if total > 0 {
        ((used as f64 / total as f64) * 100.0).clamp(0.0, 100.0)
    } else {
        0.0
    };

    StorageSummary {
        total_bytes: total,
        used_bytes: used,
        available_bytes: avail,
        total_text: format_bytes(total),
        used_text: format_bytes(used),
        available_text: format_bytes(avail),
        used_percent,
        plan_label,
        categories,
    }
}

/// Assets keep the order Apple sent (by date); the files belong to their masters.
pub fn parse_photos_json(data: &Value) -> Vec<ICloudPhoto> {
    let records = || data["records"].as_array().into_iter().flatten();
    let of_type = |kind: &'static str| records().filter(move |r| r["recordType"] == kind);
    let masters: HashMap<&str, &Value> = of_type("CPLMaster")
        .filter_map(|r| Some((r["recordName"].as_str()?, &r["fields"])))
        .collect();

    of_type("CPLAsset")
        .filter_map(|asset| {
            let id = asset["fields"]["masterRef"]["value"]["recordName"].as_str()?;
            let fields = masters.get(id)?;
            let file = |name: &str| fields[name]["value"]["downloadURL"].as_str();
            let thumb_url = file("resJPEGThumbRes")
                .or_else(|| file("resJPEGMedRes"))
                .unwrap_or_default();
            let download_url = file("resOriginalRes").unwrap_or(thumb_url);
            if download_url.is_empty() {
                return None;
            }
            Some(ICloudPhoto {
                id: id.to_string(),
                filename: fields["filenameEnc"]["value"]
                    .as_str()
                    .and_then(|b64| B64.decode(b64).ok())
                    .and_then(|b| String::from_utf8(b).ok())
                    .unwrap_or_else(|| format!("{id}.jpg")),
                created: asset["fields"]["assetDate"]["value"]
                    .as_i64()
                    .and_then(chrono::DateTime::from_timestamp_millis)
                    .map(|dt| dt.format("%Y-%m-%d %H:%M").to_string())
                    .unwrap_or_else(|| "—".into()),
                width: fields["resOriginalWidth"]["value"].as_i64().unwrap_or(0),
                height: fields["resOriginalHeight"]["value"].as_i64().unwrap_or(0),
                thumb_url: thumb_url.to_string(),
                download_url: download_url.to_string(),
                thumb_local: String::new(),
            })
        })
        .collect()
}

pub fn parse_drive_json(data: &Value) -> Vec<ICloudDriveItem> {
    let mut out = Vec::new();
    let Some(first) = data.as_array().and_then(|a| a.first()) else {
        return out;
    };
    let Some(items) = first["items"].as_array() else {
        return out;
    };

    for item in items {
        let drivewsid = item["drivewsid"].as_str().unwrap_or_default().to_string();
        let docwsid = item["docwsid"].as_str().unwrap_or_default().to_string();
        let zone = item["zone"]
            .as_str()
            .unwrap_or("com.apple.CloudDocs")
            .to_string();
        let raw_name = item["name"].as_str().unwrap_or("sin-nombre");
        let ext = item["extension"].as_str().unwrap_or("");
        let name = if ext.is_empty() {
            raw_name.to_string()
        } else {
            format!("{raw_name}.{ext}")
        };
        let is_folder = item["type"].as_str() == Some("FOLDER");
        let size = item["size"].as_u64().unwrap_or(0);
        let modified = item["dateModified"]
            .as_str()
            .map(|s| s.replace('T', " ").chars().take(16).collect())
            .unwrap_or_else(|| "—".into());

        out.push(ICloudDriveItem {
            drivewsid,
            docwsid,
            zone,
            name,
            is_folder,
            size,
            size_text: if is_folder {
                "Carpeta".to_string()
            } else {
                format_bytes(size)
            },
            modified,
        });
    }

    out.sort_by(|a, b| {
        b.is_folder
            .cmp(&a.is_folder)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    out
}

pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.1} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_storage_usage_and_plan() {
        let sample = json!({
            "storageUsageInfo": {
                "totalStorageInBytes": 214748364800u64,
                "usedStorageInBytes": 53687091200u64,
                "availableStorageInBytes": 161061273600u64,
                "paidStorageInBytes": 214748364800u64
            },
            "storageUsageByMedia": [
                { "mediaKey": "photos", "displayLabel": "Fotos", "usageInBytes": 32212254720u64 },
                { "mediaKey": "backup", "displayLabel": "Copias", "usageInBytes": 21474836480u64 }
            ]
        });
        let s = parse_storage_usage_json(&sample);
        assert!(s.plan_label.starts_with("iCloud+"));
        assert!((s.used_percent - 25.0).abs() < 0.1);
        assert_eq!(s.categories.len(), 2);
        assert_eq!(s.categories[0].label, "Fotos");
    }

    #[test]
    fn accepted_codes_answered_with_an_error_status() {
        let valid = r#"{"securityCode":{"code":"123456","valid":true}}"#;
        let wrong = r#"{"serviceErrors":[{"code":"-21669"}]}"#;
        assert!(code_accepted(StatusCode::NO_CONTENT, false, ""));
        assert!(code_accepted(StatusCode::CONFLICT, false, valid));
        assert!(!code_accepted(StatusCode::CONFLICT, false, wrong));
        assert!(code_accepted(StatusCode::PRECONDITION_FAILED, true, ""));
        assert!(!code_accepted(
            StatusCode::PRECONDITION_FAILED,
            false,
            wrong
        ));
    }

    #[test]
    fn finds_trusted_phone_in_either_shape() {
        let flat = json!({ "trustedPhoneNumbers": [{ "id": 2 }] });
        let nested = json!({ "phoneNumberVerification": { "trustedPhoneNumber": { "id": 3 } } });
        assert_eq!(trusted_phone(&flat).unwrap()["id"], 2);
        assert_eq!(trusted_phone(&nested).unwrap()["id"], 3);
        assert!(trusted_phone(&json!({})).is_none());
    }

    #[tokio::test]
    #[ignore = "talks to Apple with a made-up account"]
    async fn apple_rejects_unknown_account_as_bad_credentials() {
        let mut client = ICloudClient::new().unwrap();
        let email = format!("probe-{}@example.com", uuid::Uuid::new_v4());
        let err = client.login(&email, "not-a-password").await.unwrap_err();
        println!("{err}");
        assert!(err.to_string().contains("Correo o contraseña incorrectos"));
    }

    #[test]
    fn photos_keep_asset_order_and_use_their_master() {
        let url = |u: &str| json!({ "value": { "downloadURL": u } });
        let master = |id: &str| {
            json!({ "recordType": "CPLMaster", "recordName": id, "fields": {
                "filenameEnc": { "value": B64.encode(format!("{id}.HEIC")) },
                "resJPEGThumbRes": url("thumb"), "resOriginalRes": url("original")
            } })
        };
        let asset = |id: &str| {
            json!({ "recordType": "CPLAsset", "recordName": "x", "fields": {
                "masterRef": { "value": { "recordName": id } }, "assetDate": { "value": 0 }
            } })
        };
        let data = json!({ "records": [
            master("a"), asset("b"), asset("a"), master("b"), asset("missing")
        ] });
        let photos = parse_photos_json(&data);
        let names: Vec<_> = photos.iter().map(|p| p.filename.as_str()).collect();
        assert_eq!(names, ["b.HEIC", "a.HEIC"]);
        assert_eq!(photos[0].created, "1970-01-01 00:00");
    }

    #[test]
    fn unknown_battery_is_not_zero_percent() {
        let data = json!({ "content": [
            { "id": "1", "batteryLevel": 0.0, "batteryStatus": "Unknown", "deviceStatus": "203" },
            { "id": "2", "batteryLevel": 0.44, "batteryStatus": "NotCharging", "deviceStatus": "200",
              "features": { "SND": true },
              "location": { "latitude": 1.5, "longitude": -2.5, "horizontalAccuracy": 8.0 } },
        ] });
        let devices = parse_devices_json(&data);
        assert_eq!(devices[0].battery_percent, -1);
        assert!(devices[0].location.is_none());
        assert_eq!(devices[1].battery_percent, 44);
        assert!(devices[1].online && devices[1].can_ring);
        assert_eq!(devices[1].location.as_ref().unwrap().longitude, -2.5);
    }

    #[tokio::test]
    #[ignore = "uses the saved iCloud session, read-only"]
    async fn reads_photos_devices_and_storage_in_parallel() {
        let shared: SharedClient = Arc::new(Mutex::new(Some(ICloudClient::new().unwrap())));
        let start = std::time::Instant::now();
        let (photos, devices, storage) = tokio::join!(
            with_session(&shared, |c| async move { c.fetch_photos(0, 60).await }),
            with_session(&shared, |c| async move { c.fetch_devices().await }),
            with_session(&shared, |c| async move { c.fetch_storage_usage().await }),
        );
        let (photos, total) = photos.unwrap();
        let thumbs = photos.iter().filter(|p| !p.thumb_local.is_empty()).count();
        println!("{} of {total} photos, {thumbs} thumbnails", photos.len());
        for d in devices.unwrap() {
            let accuracy = d.location.map(|l| l.accuracy);
            println!(
                "{} {}% online={} ring={} ±{accuracy:?} m",
                d.model, d.battery_percent, d.online, d.can_ring
            );
        }
        println!("{} in {:?}", storage.unwrap().plan_label, start.elapsed());
    }

    #[test]
    fn parses_drive_items_sorted() {
        let sample = json!([{
            "items": [
                { "drivewsid": "FILE::1", "docwsid": "d1", "name": "nota", "extension": "pdf", "type": "FILE", "size": 2048 },
                { "drivewsid": "FOLDER::1", "docwsid": "f1", "name": "Proyectos", "type": "FOLDER" }
            ]
        }]);
        let list = parse_drive_json(&sample);
        assert_eq!(list.len(), 2);
        assert!(list[0].is_folder);
        assert_eq!(list[0].name, "Proyectos");
        assert_eq!(list[1].name, "nota.pdf");
    }
}
