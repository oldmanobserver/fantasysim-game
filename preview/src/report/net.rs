//! Keep both operations on the public origin. Never follow redirects with tickets or bytes.
use reqwest::{blocking::Client, redirect::Policy, StatusCode};
use serde::Deserialize;
use serde_json::Value;
use std::{io::Read, time::Duration};

const REPORTS: &str = "https://fantasyobserver.com/api/v1/issue-reports";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Receipt {
    id: String,
    report_number: u64,
    upload_token: String,
    screenshot_uploaded: bool,
}

pub enum ResultState {
    Failed(&'static str),
    Unverified,
    Partial(u64),
    Complete(u64),
}

pub fn send(mut body: Value, ticket: Option<String>, jpeg: Option<Vec<u8>>) -> ResultState {
    use ResultState::*;
    let Ok(client) = Client::builder()
        .timeout(Duration::from_secs(20))
        .redirect(Policy::none())
        .build()
    else {
        return Failed("Could not start secure connection.");
    };
    if let Some(ticket) = ticket {
        body["ticket"] = ticket.into();
    }
    let Ok(response) = client.post(REPORTS).json(&body).send() else {
        return Failed("No confirmation. Check your connection and retry.");
    };
    match response.status() {
        StatusCode::UNAUTHORIZED if body.get("ticket").is_some() => return Unverified,
        StatusCode::SERVICE_UNAVAILABLE if body.get("ticket").is_some() => {
            let reason = serde_json::from_reader::<_, Value>(response.take(8192)).ok();
            return if reason.is_some_and(|v| v["error"] == "identity_unavailable") {
                Unverified
            } else {
                Failed("Service unavailable. Please retry later.")
            };
        }
        StatusCode::TOO_MANY_REQUESTS => return Failed("Too many reports. Please retry later."),
        code if !code.is_success() => return Failed("Report not confirmed. Please retry later."),
        _ => {}
    }
    let Ok(receipt) = serde_json::from_reader::<_, Receipt>(response.take(8192)) else {
        return Failed("No confirmation. Please retry.");
    };
    let n = receipt.report_number;
    if let Some(bytes) = jpeg.filter(|_| !receipt.screenshot_uploaded) {
        let id = receipt.id;
        if id.len() != 36 || !id.bytes().all(|c| c == b'-' || c.is_ascii_hexdigit()) {
            return Partial(n);
        }
        let response = client
            .put(format!("{REPORTS}/{id}/screenshot"))
            .bearer_auth(receipt.upload_token)
            .header("Content-Type", "image/jpeg")
            .body(bytes)
            .send();
        if !response.is_ok_and(|r| {
            r.status() == StatusCode::OK
                && serde_json::from_reader::<_, Value>(r.take(8192)).is_ok_and(|v| v["ok"] == true)
        }) {
            return Partial(n);
        }
    }
    Complete(n)
}
