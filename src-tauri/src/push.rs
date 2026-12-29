use crate::models::{RemotePushConfig, SessionStatus};
use serde_json::json;
use std::time::Duration;

fn status_tag(status: &SessionStatus) -> &'static str {
    match status {
        SessionStatus::WaitingInput => "[等你输入]",
        SessionStatus::Completed => "[已完成]",
        SessionStatus::Error => "[异常]",
        SessionStatus::Working => "[运行中]",
        SessionStatus::Idle => "[待命]",
    }
}

pub async fn send_remote_push(
    cfg: &RemotePushConfig,
    status: &SessionStatus,
    title: &str,
    message: &str,
) -> Result<(), String> {
    let url = cfg.endpoint.trim();
    if url.is_empty() {
        return Err("推送地址不能为空".into());
    }

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(8))
        .build()
        .map_err(|e| e.to_string())?;

    let full_title = format!("{} {}", status_tag(status), title);

    let resp = match cfg.provider.as_str() {
        "feishu" => {
            client
                .post(url)
                .json(&json!({
                    "msg_type": "text",
                    "content": { "text": format!("{full_title}\n{message}") }
                }))
                .send()
                .await
        }
        "dingtalk" => {
            client
                .post(url)
                .json(&json!({
                    "msgtype": "markdown",
                    "markdown": {
                        "title": full_title,
                        "text": format!("### {full_title}\n\n{message}")
                    }
                }))
                .send()
                .await
        }
        "wecom" => {
            client
                .post(url)
                .json(&json!({
                    "msgtype": "markdown",
                    "markdown": { "content": format!("**{full_title}**\n> {message}") }
                }))
                .send()
                .await
        }
        "bark" => {
            client
                .post(url)
                .json(&json!({
                    "title": full_title,
                    "body": message,
                    "group": "AI Pulse"
                }))
                .send()
                .await
        }
        "ntfy" => {
            client
                .post(url)
                .header("Title", &full_title)
                .header("Tags", "robot")
                .body(message.to_string())
                .send()
                .await
        }
        _ => {
            client
                .post(url)
                .json(&json!({
                    "source": "ai-pulse",
                    "status": status,
                    "title": full_title,
                    "message": message
                }))
                .send()
                .await
        }
    }
    .map_err(|e| format!("网络请求失败: {e}"))?;

    if !resp.status().is_success() {
        let code = resp.status();
        let text = resp.text().await.unwrap_or_default();
        return Err(format!("推送返回 HTTP {code}: {text}"));
    }
    Ok(())
}
