use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use uuid::Uuid;

const DEVICE_CODE_URL: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode";
const TOKEN_URL: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/token";
const XBL_URL: &str = "https://user.auth.xboxlive.com/user/authenticate";
const XSTS_URL: &str = "https://xsts.auth.xboxlive.com/xsts/authorize";
const MINECRAFT_LOGIN_URL: &str =
    "https://api.minecraftservices.com/authentication/login_with_xbox";
const MINECRAFT_ENTITLEMENTS_URL: &str = "https://api.minecraftservices.com/entitlements/mcstore";
const MINECRAFT_PROFILE_URL: &str = "https://api.minecraftservices.com/minecraft/profile";
const SCOPE: &str = "XboxLive.signin offline_access";
const KEYRING_SERVICE: &str = "RipplesLauncher";
const KEYRING_USER: &str = "microsoft-refresh-token";

#[derive(Default, Clone)]
pub struct AuthRegistry {
    pending: Arc<Mutex<HashMap<String, PendingLogin>>>,
    session: Arc<Mutex<Option<MicrosoftSession>>>,
}

struct PendingLogin {
    client_id: String,
    device_code: String,
    interval: u64,
    expires_at: Instant,
}

struct MicrosoftSession {
    account: AccountProfile,
    minecraft_token: String,
    expires_at: Instant,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountProfile {
    pub name: String,
    pub uuid: String,
    pub skin_url: String,
    pub skin_variant: String,
    pub xuid: String,
    pub mode: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceCodePublic {
    pub session_id: String,
    pub user_code: String,
    pub verification_uri: String,
    pub expires_in: u64,
    pub interval: u64,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginPoll {
    pub status: String,
    pub account: Option<AccountProfile>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountState {
    pub connected: bool,
    pub account: Option<AccountProfile>,
    pub expires_in: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchCredentials {
    pub name: String,
    pub uuid: String,
    pub access_token: String,
    pub xuid: String,
}

pub async fn begin_login(
    registry: &AuthRegistry,
    client_id: &str,
) -> Result<DeviceCodePublic, String> {
    let client_id = client_id.trim();
    if !looks_like_guid(client_id) {
        return Err(
            "这把钥匙的形状不太对……应该是 Entra 里的 Application (client) ID。".to_string(),
        );
    }

    let response = reqwest::Client::new()
        .post(DEVICE_CODE_URL)
        .form(&[("client_id", client_id), ("scope", SCOPE)])
        .send()
        .await
        .map_err(|error| format!("人家没能连上微软的门……{error}"))?;
    let status = response.status().as_u16();
    let text = response
        .text()
        .await
        .map_err(|error| format!("微软的回信没有读完……{error}"))?;
    let value: Value =
        serde_json::from_str(&text).unwrap_or_else(|_| json!({ "errorDescription": text.trim() }));

    if status != 200 {
        return Err(format!(
            "微软没有给出设备码……{}",
            api_message(&value).unwrap_or_else(|| format!("HTTP {status}"))
        ));
    }

    let device_code = value
        .get("device_code")
        .and_then(Value::as_str)
        .ok_or_else(|| "微软的回信里没有 device_code……人家不知道该怎么等。".to_string())?;
    let user_code = value
        .get("user_code")
        .and_then(Value::as_str)
        .ok_or_else(|| "微软没有给出可以输入的用户码……".to_string())?;
    let verification_uri = value
        .get("verification_uri")
        .and_then(Value::as_str)
        .unwrap_or("https://www.microsoft.com/link");
    let expires_in = value
        .get("expires_in")
        .and_then(Value::as_u64)
        .unwrap_or(900);
    let interval = value
        .get("interval")
        .and_then(Value::as_u64)
        .unwrap_or(5)
        .max(1);
    let message = value
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or("请打开微软的设备登录页，输入下面的代码。")
        .to_string();

    let session_id = Uuid::new_v4().to_string();
    let pending = PendingLogin {
        client_id: client_id.to_string(),
        device_code: device_code.to_string(),
        interval,
        expires_at: Instant::now() + Duration::from_secs(expires_in),
    };
    registry
        .pending
        .lock()
        .map_err(|_| "登录队列被谁拿走了……人家暂时放不进去。".to_string())?
        .insert(session_id.clone(), pending);

    Ok(DeviceCodePublic {
        session_id,
        user_code: user_code.to_string(),
        verification_uri: verification_uri.to_string(),
        expires_in,
        interval,
        message,
    })
}

pub async fn poll_login(registry: &AuthRegistry, session_id: &str) -> Result<LoginPoll, String> {
    let pending = {
        let mut entries = registry
            .pending
            .lock()
            .map_err(|_| "登录队列被谁拿走了……人家暂时看不见它。".to_string())?;
        match entries.get(session_id) {
            Some(entry) if entry.expires_at > Instant::now() => PendingLogin {
                client_id: entry.client_id.clone(),
                device_code: entry.device_code.clone(),
                interval: entry.interval,
                expires_at: entry.expires_at,
            },
            _ => {
                entries.remove(session_id);
                return Err("这枚设备码已经过期了……人家再给你换一枚，好吗？".to_string());
            }
        }
    };

    let response = reqwest::Client::new()
        .post(TOKEN_URL)
        .form(&[
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
            ("client_id", pending.client_id.as_str()),
            ("device_code", pending.device_code.as_str()),
        ])
        .send()
        .await
        .map_err(|error| format!("人家没能回来问微软……{error}"))?;
    let status = response.status().as_u16();
    let text = response
        .text()
        .await
        .map_err(|error| format!("微软的回信没有读完……{error}"))?;
    let value: Value =
        serde_json::from_str(&text).unwrap_or_else(|_| json!({ "errorDescription": text.trim() }));

    if let Some(error) = value.get("error").and_then(Value::as_str) {
        match error {
            "authorization_pending" => {
                return Ok(LoginPoll {
                    status: "pending".to_string(),
                    account: None,
                    message: "还在等你在浏览器里点头……人家不急，慢慢来。".to_string(),
                });
            }
            "slow_down" => {
                return Ok(LoginPoll {
                    status: "slow_down".to_string(),
                    account: None,
                    message: "微软让人家慢一点问……再过几秒就好。".to_string(),
                });
            }
            "authorization_declined" => {
                remove_pending(registry, session_id);
                return Err("你轻轻关上了门……如果改变主意，随时可以再试。".to_string());
            }
            "expired_token" => {
                remove_pending(registry, session_id);
                return Err("这枚设备码已经过期了……人家再给你换一枚，好吗？".to_string());
            }
            "bad_verification_code" => {
                remove_pending(registry, session_id);
                return Err("这枚设备码没有被认出来……人家重新开一扇门，好吗？".to_string());
            }
            _ => {
                return Err(format!(
                    "微软没有放行这次登录……{}",
                    api_message(&value).unwrap_or_else(|| format!("HTTP {status}"))
                ));
            }
        }
    }

    if status != 200 {
        return Err(format!(
            "微软没有放行这次登录……{}",
            api_message(&value).unwrap_or_else(|| format!("HTTP {status}"))
        ));
    }

    let access_token = value
        .get("access_token")
        .and_then(Value::as_str)
        .ok_or_else(|| "微软没有把 access token 交给人家……".to_string())?;
    let refresh_token = value
        .get("refresh_token")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let (account, minecraft_token, minecraft_expires_in) = complete_chain(access_token).await?;
    let persist_note = if refresh_token.is_empty() {
        Some("微软没有给刷新令牌，下次还要再登录一次".to_string())
    } else {
        store_refresh_token(refresh_token).err()
    };
    let _ = save_account_profile(&account);
    let session = MicrosoftSession {
        account: account.clone(),
        minecraft_token,
        expires_at: Instant::now() + Duration::from_secs(minecraft_expires_in),
    };
    *registry
        .session
        .lock()
        .map_err(|_| "账号抽屉被谁拿走了……人家暂时放不进去。".to_string())? = Some(session);
    remove_pending(registry, session_id);

    Ok(LoginPoll {
        status: "success".to_string(),
        account: Some(account),
        message: match persist_note {
            Some(note) => format!("门开了……不过{note}。"),
            None => "门开了……欢迎回来，伙伴。".to_string(),
        },
    })
}

pub fn account_state(registry: &AuthRegistry) -> AccountState {
    let current = registry.session.lock().ok().and_then(|session| {
        session
            .as_ref()
            .map(|value| (value.account.clone(), value.expires_at))
    });
    if let Some((account, expires_at)) = current {
        let remaining = expires_at
            .saturating_duration_since(Instant::now())
            .as_secs();
        return AccountState {
            connected: remaining > 0,
            account: Some(account),
            expires_in: remaining,
        };
    }
    AccountState {
        connected: false,
        account: load_account_profile(),
        expires_in: 0,
    }
}

pub fn logout(registry: &AuthRegistry) -> Result<(), String> {
    *registry
        .session
        .lock()
        .map_err(|_| "账号抽屉被谁拿走了……人家暂时打不开。".to_string())? = None;
    clear_refresh_token();
    let _ = clear_account_profile();
    Ok(())
}

pub async fn restore_session(
    registry: &AuthRegistry,
    client_id: &str,
) -> Result<AccountState, String> {
    let Some(refresh_token) = load_refresh_token() else {
        return Ok(account_state(registry));
    };
    let client_id = client_id.trim();
    if !looks_like_guid(client_id) {
        return Err("恢复会话需要正确的 Application (client) ID……".to_string());
    }

    let response = reqwest::Client::new()
        .post(TOKEN_URL)
        .form(&[
            ("grant_type", "refresh_token"),
            ("client_id", client_id),
            ("refresh_token", refresh_token.as_str()),
            ("scope", SCOPE),
        ])
        .send()
        .await
        .map_err(|error| format!("人家没能回来接上之前的会话……{error}"))?;
    let status = response.status().as_u16();
    let text = response
        .text()
        .await
        .map_err(|error| format!("微软的回信没有读完……{error}"))?;
    let value: Value =
        serde_json::from_str(&text).unwrap_or_else(|_| json!({ "errorDescription": text.trim() }));

    if let Some(error) = value.get("error").and_then(Value::as_str) {
        if matches!(
            error,
            "invalid_grant" | "interaction_required" | "invalid_request"
        ) {
            clear_refresh_token();
            return Ok(account_state(registry));
        }
        return Err(format!(
            "人家没能恢复会话……{}",
            api_message(&value).unwrap_or_else(|| format!("HTTP {status}"))
        ));
    }
    if status != 200 {
        return Err(format!(
            "人家没能恢复会话……{}",
            api_message(&value).unwrap_or_else(|| format!("HTTP {status}"))
        ));
    }

    let access_token = value
        .get("access_token")
        .and_then(Value::as_str)
        .ok_or_else(|| "微软没有把新的 access token 交给人家……".to_string())?;
    let next_refresh = value
        .get("refresh_token")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| refresh_token.clone());
    let (account, minecraft_token, minecraft_expires_in) = complete_chain(access_token).await?;
    let _ = store_refresh_token(&next_refresh);
    let _ = save_account_profile(&account);
    let session = MicrosoftSession {
        account,
        minecraft_token,
        expires_at: Instant::now() + Duration::from_secs(minecraft_expires_in),
    };
    *registry
        .session
        .lock()
        .map_err(|_| "账号抽屉被谁拿走了……人家暂时放不进去。".to_string())? = Some(session);
    Ok(account_state(registry))
}

pub fn launch_credentials(registry: &AuthRegistry) -> Result<LaunchCredentials, String> {
    let session = registry
        .session
        .lock()
        .map_err(|_| "账号抽屉被谁拿走了……人家暂时打不开。".to_string())?;
    let Some(session) = session.as_ref() else {
        return Err("还没有登录微软账号……先去「账号」页把门推开，好吗？".to_string());
    };
    if session.expires_at <= Instant::now() {
        return Err("微软会话已经过期了……去「账号」页重新登录一次，人家再陪你出发。".to_string());
    }
    Ok(LaunchCredentials {
        name: session.account.name.clone(),
        uuid: session.account.uuid.clone(),
        access_token: session.minecraft_token.clone(),
        xuid: session.account.xuid.clone(),
    })
}

async fn complete_chain(access_token: &str) -> Result<(AccountProfile, String, u64), String> {
    let (xbl_token, _uhs, xuid) = xbox_authenticate(access_token).await?;
    let (xsts_token, xsts_uhs, xsts_xuid) = xsts_authorize(&xbl_token).await?;
    let (minecraft_token, minecraft_expires_in) = minecraft_login(&xsts_uhs, &xsts_token).await?;
    verify_ownership(&minecraft_token).await?;
    let mut profile = fetch_profile(&minecraft_token).await?;
    if profile.xuid.is_empty() {
        profile.xuid = if !xsts_xuid.is_empty() {
            xsts_xuid
        } else {
            xuid
        };
    }
    if profile.name.is_empty() {
        return Err("登录成功了，可是人家没有在档案里找到你的名字……".to_string());
    }
    Ok((profile, minecraft_token, minecraft_expires_in))
}

async fn xbox_authenticate(access_token: &str) -> Result<(String, String, String), String> {
    let body = json!({
        "Properties": {
            "AuthMethod": "RPS",
            "SiteName": "user.auth.xboxlive.com",
            "RpsTicket": format!("d={access_token}")
        },
        "RelyingParty": "http://auth.xboxlive.com",
        "TokenType": "JWT"
    });
    let (status, value) = post_json(XBL_URL, &body).await?;
    if status != 200 {
        return Err(format!(
            "Xbox Live 没有认出这个账号……{}",
            api_message(&value).unwrap_or_else(|| format!("HTTP {status}"))
        ));
    }
    let token = value
        .get("Token")
        .and_then(Value::as_str)
        .ok_or_else(|| "Xbox Live 没有把 token 交给人家……".to_string())?;
    let (uhs, xuid) = display_claims(&value)?;
    Ok((token.to_string(), uhs, xuid))
}

async fn xsts_authorize(xbl_token: &str) -> Result<(String, String, String), String> {
    let body = json!({
        "Properties": {
            "SandboxId": "RETAIL",
            "UserTokens": [xbl_token]
        },
        "RelyingParty": "rp://api.minecraftservices.com/",
        "TokenType": "JWT"
    });
    let (status, value) = post_json(XSTS_URL, &body).await?;
    if status != 200 {
        let xerr = value.get("XErr").and_then(Value::as_u64);
        return Err(map_xsts_error(xerr, &value));
    }
    let token = value
        .get("Token")
        .and_then(Value::as_str)
        .ok_or_else(|| "XSTS 没有把 token 交给人家……".to_string())?;
    let (uhs, xuid) = display_claims(&value)?;
    Ok((token.to_string(), uhs, xuid))
}

async fn minecraft_login(uhs: &str, xsts_token: &str) -> Result<(String, u64), String> {
    let body = json!({
        "identityToken": format!("XBL3.0 x={uhs};{xsts_token}")
    });
    let (status, value) = post_json(MINECRAFT_LOGIN_URL, &body).await?;
    if status != 200 {
        let message = api_message(&value).unwrap_or_default();
        if status == 403 && message.to_lowercase().contains("invalid app registration") {
            return Err(
                "Mojang 还没有放行这枚 client id……这是 AppID 白名单，不是伙伴的账号出了问题。人家会等审核通过，再把门推开。"
                    .to_string(),
            );
        }
        return Err(format!(
            "Minecraft Services 没有放行这次登录……{}",
            if message.is_empty() {
                format!("HTTP {status}")
            } else {
                message
            }
        ));
    }
    let token = value
        .get("access_token")
        .and_then(Value::as_str)
        .ok_or_else(|| "Minecraft Services 没有把 access token 交给人家……".to_string())?;
    let expires_in = value
        .get("expires_in")
        .and_then(Value::as_u64)
        .unwrap_or(86_400);
    Ok((token.to_string(), expires_in))
}

async fn verify_ownership(minecraft_token: &str) -> Result<(), String> {
    let (status, value) = get_json(MINECRAFT_ENTITLEMENTS_URL, minecraft_token).await?;
    if status != 200 {
        return Err(format!(
            "人家没能核对游戏所有权……{}",
            api_message(&value).unwrap_or_else(|| format!("HTTP {status}"))
        ));
    }
    let owned = value
        .get("items")
        .and_then(Value::as_array)
        .map(|items| {
            items.iter().any(|item| {
                let name = item.get("name").and_then(Value::as_str).unwrap_or_default();
                matches!(
                    name,
                    "game_minecraft"
                        | "product_minecraft"
                        | "product_game_pass_pc"
                        | "product_game_pass_ultimate"
                )
            })
        })
        .unwrap_or(false);
    if !owned {
        return Err(
            "这个账号还没有拥有 Minecraft: Java Edition……人家不能替你绕过所有权检查。".to_string(),
        );
    }
    Ok(())
}

async fn fetch_profile(minecraft_token: &str) -> Result<AccountProfile, String> {
    let (status, value) = get_json(MINECRAFT_PROFILE_URL, minecraft_token).await?;
    if status != 200 {
        return Err(format!(
            "人家没能读到你的 Minecraft 档案……{}",
            api_message(&value).unwrap_or_else(|| format!("HTTP {status}"))
        ));
    }
    let id = value
        .get("id")
        .and_then(Value::as_str)
        .ok_or_else(|| "档案里没有 UUID……".to_string())?;
    let name = value
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| "档案里没有名字……".to_string())?;
    let (mut skin_url, skin_variant) = value
        .get("skins")
        .and_then(Value::as_array)
        .and_then(|skins| {
            skins
                .iter()
                .find(|skin| skin.get("state").and_then(Value::as_str) == Some("ACTIVE"))
                .or_else(|| skins.first())
        })
        .map(|skin| {
            (
                skin.get("url")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
                skin.get("variant")
                    .and_then(Value::as_str)
                    .unwrap_or("CLASSIC")
                    .to_string(),
            )
        })
        .unwrap_or_default();
    if let Some(rest) = skin_url.strip_prefix("http://") {
        skin_url = format!("https://{rest}");
    }

    Ok(AccountProfile {
        name: name.to_string(),
        uuid: format_uuid(id),
        skin_url,
        skin_variant,
        xuid: String::new(),
        mode: "microsoft".to_string(),
    })
}

async fn post_json(url: &str, body: &Value) -> Result<(u16, Value), String> {
    let response = reqwest::Client::new()
        .post(url)
        .header("Accept", "application/json")
        .json(body)
        .send()
        .await
        .map_err(|error| format!("人家没能连上 {}……{error}", host_label(url)))?;
    let status = response.status().as_u16();
    let text = response
        .text()
        .await
        .map_err(|error| format!("{} 的回信没有读完……{error}", host_label(url)))?;
    let value =
        serde_json::from_str(&text).unwrap_or_else(|_| json!({ "errorMessage": text.trim() }));
    Ok((status, value))
}

async fn get_json(url: &str, token: &str) -> Result<(u16, Value), String> {
    let response = reqwest::Client::new()
        .get(url)
        .header("Accept", "application/json")
        .bearer_auth(token)
        .send()
        .await
        .map_err(|error| format!("人家没能连上 {}……{error}", host_label(url)))?;
    let status = response.status().as_u16();
    let text = response
        .text()
        .await
        .map_err(|error| format!("{} 的回信没有读完……{error}", host_label(url)))?;
    let value =
        serde_json::from_str(&text).unwrap_or_else(|_| json!({ "errorMessage": text.trim() }));
    Ok((status, value))
}

fn display_claims(value: &Value) -> Result<(String, String), String> {
    let claims = value
        .pointer("/DisplayClaims/xui/0")
        .ok_or_else(|| "Xbox 的回信里没有 DisplayClaims……".to_string())?;
    let uhs = claims
        .get("uhs")
        .and_then(Value::as_str)
        .ok_or_else(|| "Xbox 的回信里没有 userhash……".to_string())?;
    let xuid = claims
        .get("xid")
        .and_then(Value::as_str)
        .unwrap_or_default();
    Ok((uhs.to_string(), xuid.to_string()))
}

fn map_xsts_error(xerr: Option<u64>, value: &Value) -> String {
    match xerr {
        Some(2148916227) => "这个账号被 Xbox Live 暂时拦住了……人家不能带你绕过它。".to_string(),
        Some(2148916233) => {
            "这个 Microsoft 账号还没有 Xbox 档案……先去 minecraft.net 登录一次，让人家有个可以牵手的名字，好吗？"
                .to_string()
        }
        Some(2148916235) => {
            "这个账号所在地区暂时不在 Xbox Live 的覆盖范围里……人家没有办法带你绕过它。"
                .to_string()
        }
        Some(2148916236) | Some(2148916237) => {
            "这个账号还需要在 Xbox 页面完成年龄验证……人家在这里等你回来。".to_string()
        }
        Some(2148916238) => {
            "这个账号还是孩子账号，需要被大人加进家庭组……人家不能替你跳过这一步。"
                .to_string()
        }
        _ => format!(
            "XSTS 没有放行这次登录……{}",
            api_message(value).unwrap_or_else(|| "未知的 Xbox 错误".to_string())
        ),
    }
}

fn api_message(value: &Value) -> Option<String> {
    value
        .get("error_description")
        .and_then(Value::as_str)
        .or_else(|| value.get("errorMessage").and_then(Value::as_str))
        .or_else(|| value.get("message").and_then(Value::as_str))
        .or_else(|| value.get("error").and_then(Value::as_str))
        .map(|message| message.trim().to_string())
        .filter(|message| !message.is_empty())
}

fn host_label(url: &str) -> &str {
    if url.contains("xboxlive.com") {
        "Xbox Live"
    } else if url.contains("minecraftservices.com") {
        "Minecraft Services"
    } else {
        "微软"
    }
}

fn remove_pending(registry: &AuthRegistry, session_id: &str) {
    if let Ok(mut entries) = registry.pending.lock() {
        entries.remove(session_id);
    }
}

fn looks_like_guid(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 36 {
        return false;
    }
    for (index, byte) in bytes.iter().enumerate() {
        if matches!(index, 8 | 13 | 18 | 23) {
            if *byte != b'-' {
                return false;
            }
        } else if !byte.is_ascii_hexdigit() {
            return false;
        }
    }
    true
}

fn format_uuid(value: &str) -> String {
    if value.len() == 32 && value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        format!(
            "{}-{}-{}-{}-{}",
            &value[0..8],
            &value[8..12],
            &value[12..16],
            &value[16..20],
            &value[20..32]
        )
    } else {
        value.to_string()
    }
}

fn store_refresh_token(token: &str) -> Result<(), String> {
    let entry = keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER)
        .map_err(|error| format!("系统凭据库没有打开……{error}"))?;
    entry
        .set_password(token)
        .map_err(|error| format!("系统凭据库没有收下令牌……{error}"))
}

fn load_refresh_token() -> Option<String> {
    let entry = keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER).ok()?;
    entry.get_password().ok().filter(|token| !token.is_empty())
}

fn clear_refresh_token() {
    if let Ok(entry) = keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER) {
        let _ = entry.delete_credential();
    }
}

fn account_path() -> Option<PathBuf> {
    dirs::config_dir().map(|directory| directory.join("RipplesLauncher").join("account.json"))
}

fn save_account_profile(profile: &AccountProfile) -> Result<(), String> {
    let path = account_path().ok_or_else(|| "找不到账号档案的家……".to_string())?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| format!("账号档案没有地方住……{error}"))?;
    }
    let text = serde_json::to_string_pretty(profile)
        .map_err(|error| format!("账号档案没有写成文字……{error}"))?;
    fs::write(&path, text).map_err(|error| format!("账号档案没有放稳……{error}"))
}

fn load_account_profile() -> Option<AccountProfile> {
    let path = account_path()?;
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

fn clear_account_profile() -> Result<(), String> {
    let Some(path) = account_path() else {
        return Ok(());
    };
    if path.is_file() {
        fs::remove_file(path).map_err(|error| format!("账号档案没有收好……{error}"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_guid_shape() {
        assert!(looks_like_guid("12345678-1234-1234-1234-123456789abc"));
        assert!(!looks_like_guid("not-a-guid"));
        assert!(!looks_like_guid("12345678123412341234123456789abc"));
    }

    #[test]
    fn formats_minecraft_uuid() {
        assert_eq!(
            format_uuid("986dec87b7ec47ff89ff033fdb95c4b5"),
            "986dec87-b7ec-47ff-89ff-033fdb95c4b5"
        );
    }

    #[test]
    fn maps_child_account_error() {
        let message = map_xsts_error(Some(2148916238), &Value::Null);
        assert!(message.contains("家庭组"));
    }

    #[test]
    fn keyring_roundtrip() {
        let entry =
            keyring::Entry::new("RipplesLauncherTest", "roundtrip").expect("test keyring entry");
        let value = format!("test-{}", std::process::id());
        entry.set_password(&value).expect("store test token");
        assert_eq!(entry.get_password().expect("read test token"), value);
        let _ = entry.delete_credential();
    }
}
