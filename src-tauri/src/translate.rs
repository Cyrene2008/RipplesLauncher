use serde::{Deserialize, Serialize};
use std::time::Duration;

const MCIM_BASE: &str = "https://mod.mcimirror.top";
const USER_AGENT: &str = "RipplesLauncher/26.0.0 (github.com/Cyrene2008)";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModrinthTranslation {
    pub project_id: String,
    pub translated: String,
    pub original: String,
    pub translated_at: String,
}

#[derive(Debug, Deserialize)]
struct RawTranslation {
    project_id: String,
    #[serde(default)]
    translated: String,
    #[serde(default)]
    original: String,
    #[serde(default)]
    translated_at: String,
}

pub async fn translate_modrinth(
    project_ids: Vec<String>,
) -> Result<Vec<ModrinthTranslation>, String> {
    let ids: Vec<String> = project_ids
        .into_iter()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .take(60)
        .collect();
    if ids.is_empty() {
        return Ok(Vec::new());
    }

    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(8))
        .timeout(Duration::from_secs(20))
        .user_agent(USER_AGENT)
        .build()
        .map_err(|error| format!("翻译服务没有准备好……{error}"))?;

    let response = client
        .post(format!("{MCIM_BASE}/translate/modrinth"))
        .json(&serde_json::json!({ "project_ids": ids }))
        .send()
        .await
        .map_err(|error| format!("中文简介暂时没有连上……{error}"))?;

    if !response.status().is_success() {
        return Err(format!(
            "中文简介暂时没有回应……（HTTP {}）",
            response.status().as_u16()
        ));
    }

    let rows: Vec<RawTranslation> = response
        .json()
        .await
        .map_err(|error| format!("中文简介读不懂……{error}"))?;

    Ok(rows
        .into_iter()
        .map(|row| ModrinthTranslation {
            project_id: row.project_id,
            translated: row.translated,
            original: row.original,
            translated_at: row.translated_at,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore]
    fn live_translation_works() {
        let rows = tauri::async_runtime::block_on(translate_modrinth(vec!["P7dR8mSH".to_string()]));
        assert!(rows.is_ok(), "{:?}", rows.err());
        let rows = rows.unwrap();
        assert!(!rows.is_empty());
        assert!(!rows[0].translated.is_empty());
    }
}
