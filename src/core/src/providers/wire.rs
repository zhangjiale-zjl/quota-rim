use super::*;
use reqwest::{RequestBuilder, StatusCode};
use serde_json::Value;
use std::path::PathBuf;
const MILLIS: i64 = 1_000;
const EPOCH_MS: i64 = 100_000_000_000;

pub(super) fn number(value: &Value) -> Option<f64> {
    let n = value
        .as_f64()
        .or_else(|| value.as_str()?.trim().parse().ok())?;
    n.is_finite().then_some(n)
}
pub(super) fn field<'a>(row: &'a Value, keys: &[&str]) -> Option<&'a str> {
    keys.iter().find_map(|k| {
        row.get(k)?
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty())
    })
}
pub(super) fn time(v: &Value) -> Option<i64> {
    if let Some(stamp) = v.as_i64().or_else(|| v.as_str()?.parse().ok()) {
        return Some(if stamp < EPOCH_MS {
            stamp
        } else {
            stamp / MILLIS
        });
    }
    chrono::DateTime::parse_from_rfc3339(v.as_str()?)
        .ok()
        .map(|date| date.timestamp())
}
pub(super) fn track(row: &Value, span: u64) -> Option<TimeWindowQuota> {
    let used = ["used_percent", "usedPercent", "pct_used"]
        .iter()
        .find_map(|k| number(&row[k]))
        .or_else(|| {
            number(&row["remainingFraction"])
                .or_else(|| number(&row["remaining_fraction"]))
                .filter(|n| (0.0..=1.0).contains(n))
                .map(|n| FULL * (1. - n))
        })
        .or_else(|| number(&row["remaining_percent"]).map(|n| FULL - n))?;
    let reset = [
        "reset_at",
        "resetAt",
        "resetsAt",
        "resetTime",
        "reset_time",
        "window_refreshes_at",
    ]
    .iter()
    .find_map(|k| time(&row[k]));
    Some(TimeWindowQuota::new(
        span,
        used,
        reset,
        row["limit_reached"] == true,
    ))
}
pub(super) async fn local(
    custom: &Option<PathBuf>,
    default: &'static str,
    missing: ProviderError,
) -> Data<Value> {
    let path = custom.clone();
    tokio::task::spawn_blocking(move || {
        let path = path
            .or_else(|| Some(directories::BaseDirs::new()?.home_dir().join(default)))
            .ok_or(missing)?;
        let bytes = crate::files::read(&path, MAX_CREDENTIAL_BYTES).map_err(|_| missing)?;
        serde_json::from_slice(&bytes).map_err(|_| missing)
    })
    .await
    .map_err(|_| missing)?
}

fn transport(err: reqwest::Error) -> ProviderError {
    if err.is_timeout() {
        TIMEOUT
    } else {
        UNREACHABLE
    }
}
pub(super) async fn json(query: RequestBuilder, login: ProviderError) -> Data<Value> {
    let mut reply = query
        .header(reqwest::header::ACCEPT, "application/json")
        .send()
        .await
        .map_err(transport)?;
    match reply.status() {
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN | StatusCode::BAD_REQUEST => {
            return Err(login);
        }
        StatusCode::TOO_MANY_REQUESTS => {
            return Err(ProviderError::error(
                "rate_limited",
                "请求过多，将在退避后重试",
            ));
        }
        status if !status.is_success() => {
            return Err(ProviderError::error("service_unavailable", "服务暂不可用"));
        }
        _ => {}
    }
    if reply.content_length().unwrap_or_default() > MAX_RESPONSE_BYTES as u64 {
        return Err(INVALID);
    }
    let mut body = vec![];
    while let Some(block) = reply.chunk().await.map_err(transport)? {
        if block.len() > MAX_RESPONSE_BYTES - body.len() {
            return Err(INVALID);
        }
        body.extend_from_slice(&block)
    }
    serde_json::from_slice(&body).map_err(|_| INVALID)
}
