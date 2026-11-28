use crate::rpc::{self, Client};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct ActivityParams {
    pub app_id: String,
    pub details: Option<String>,
    pub state: Option<String>,
    #[serde(rename = "largeImageKey")]
    pub large_image_key: Option<String>,
    #[serde(rename = "largeImageText")]
    pub large_image_text: Option<String>,
    pub timestamp: Option<i64>,
    pub activity_kind: Option<i32>,
}

#[derive(Debug, Serialize, Clone)]
pub struct RpcStatusPayload {
    pub app_id: String,
    pub connected: bool,
    pub username: Option<String>,
    pub error: Option<String>,
}

pub struct PreparedActivity {
    pub activity: rpc::ds::activity::ActivityBuilder,
    pub app_id: i64,
}

pub fn parse_activity_json(activity_json: &str) -> Result<ActivityParams, String> {
    serde_json::from_str(activity_json)
        .map_err(|e| format!("Invalid activity JSON payload: {}", e))
}

pub fn build_activity(activity_json: &str) -> Result<PreparedActivity, String> {
    let params = parse_activity_json(activity_json)?;

    let parsed_id: u64 = params
        .app_id
        .trim()
        .parse()
        .map_err(|e| format!("Invalid Discord app_id '{}': {}", params.app_id, e))?;

    let app_id = i64::try_from(parsed_id)
        .map_err(|_| format!("Discord app_id '{}' exceeds i64 range", parsed_id))?;

    let mut builder = rpc::ds::activity::ActivityBuilder::default();

    let kind = match params.activity_kind.unwrap_or(0) {
        0 => rpc::ds::activity::ActivityKind::Playing,
        2 => rpc::ds::activity::ActivityKind::Listening,
        3 => rpc::ds::activity::ActivityKind::Watching,
        5 => rpc::ds::activity::ActivityKind::Competing,
        _ => rpc::ds::activity::ActivityKind::Playing,
    };
    builder = builder.kind(kind);

    if let Some(details) = params.details.filter(|s| !s.trim().is_empty()) {
        builder = builder.details(details);
    }

    if let Some(state) = params.state.filter(|s| !s.trim().is_empty()) {
        builder = builder.state(state);
    }

    if let Some(ts) = params.timestamp {
        builder = builder.start_timestamp(ts);
    }

    if let Some(key) = params.large_image_key.filter(|s| !s.trim().is_empty()) {
        let assets = rpc::ds::activity::Assets::default().large(&key, params.large_image_text);
        builder = builder.assets(assets);
    }

    Ok(PreparedActivity {
        activity: builder,
        app_id,
    })
}

pub async fn set_activity(activity_json: &str) -> Result<Client, String> {
    let prepared = build_activity(activity_json)?;
    let client = rpc::make_client(prepared.app_id, rpc::ds::Subscriptions::ACTIVITY).await?;

    client
        .discord
        .update_activity(prepared.activity)
        .await
        .map_err(|e| format!("Failed to update Discord activity: {}", e))?;

    Ok(client)
}