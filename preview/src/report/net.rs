//! Keep all operations on the public origin. Never follow redirects with tickets or bytes.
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
    #[serde(default)]
    log_uploaded: bool,
    #[serde(default)]
    previous_log_uploaded: bool,
}

pub enum ResultState {
    Failed(&'static str),
    Unverified,
    Partial(u64, String),
    Complete(u64),
}

pub(super) struct Attachments {
    jpeg: Option<Vec<u8>>,
    current: Option<Vec<u8>>,
    previous: Option<Vec<u8>>,
}

impl Attachments {
    pub(super) fn selected(
        jpeg: Option<Vec<u8>>,
        logs: &(Option<Vec<u8>>, Option<Vec<u8>>),
        include_logs: bool,
    ) -> Self {
        let (current, previous) = if include_logs {
            logs.clone()
        } else {
            (None, None)
        };
        Self {
            jpeg,
            current,
            previous,
        }
    }

    // Reposting the same client ID refreshes the receipt. Only retry missing files.
    fn upload(
        self,
        receipt: &Receipt,
        mut put: impl FnMut(&str, &str, Vec<u8>) -> bool,
    ) -> ResultState {
        let mut failed = Vec::new();
        const TEXT: &str = "text/plain; charset=utf-8";
        let files = [
            (
                "screenshot",
                "screenshot",
                "image/jpeg",
                self.jpeg,
                receipt.screenshot_uploaded,
            ),
            ("log", "game log", TEXT, self.current, receipt.log_uploaded),
            (
                "prev-log",
                "previous log",
                TEXT,
                self.previous,
                receipt.previous_log_uploaded,
            ),
        ];
        for (path, name, mime, bytes, saved) in files {
            if let Some(bytes) = bytes.filter(|_| !saved) {
                if !put(path, mime, bytes) {
                    failed.push(name);
                }
            }
        }
        if failed.is_empty() {
            ResultState::Complete(receipt.report_number)
        } else {
            ResultState::Partial(receipt.report_number, failed.join(", "))
        }
    }
}

pub(super) fn send(
    mut body: Value,
    ticket: Option<String>,
    attachments: Attachments,
) -> ResultState {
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
    attachments.upload(&receipt, |path, mime, bytes| {
        let id = &receipt.id;
        if id.len() != 36 || !id.bytes().all(|c| c == b'-' || c.is_ascii_hexdigit()) {
            return false;
        }
        let response = client
            .put(format!("{REPORTS}/{id}/{path}"))
            .bearer_auth(&receipt.upload_token)
            .header("Content-Type", mime)
            .body(bytes)
            .send();
        response.is_ok_and(|r| {
            r.status() == StatusCode::OK
                && serde_json::from_reader::<_, Value>(r.take(8192)).is_ok_and(|v| v["ok"] == true)
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn receipt() -> Receipt {
        serde_json::from_value(serde_json::json!({
            "reportNumber": 42, "id": "id", "uploadToken": "token", "screenshotUploaded": false
        }))
        .unwrap()
    }

    #[test]
    fn opting_out_keeps_both_logs_local() {
        let logs = (Some(vec![1]), Some(vec![2]));
        let files = Attachments::selected(Some(vec![3]), &logs, false);
        let result = files.upload(&receipt(), |path, mime, data| {
            assert_eq!((path, mime, data), ("screenshot", "image/jpeg", vec![3]));
            true
        });
        assert!(matches!(result, ResultState::Complete(42)));
    }

    #[test]
    fn failures_do_not_block_other_files_and_retry_skips_saved_files() {
        let logs = (Some(vec![65]), Some(vec![66]));
        let files = || Attachments::selected(Some(vec![3]), &logs, true);
        let mut receipt = receipt();
        let mut calls = Vec::new();
        let result = files().upload(&receipt, |path, _, _| {
            calls.push(path.to_owned());
            path != "log"
        });
        assert_eq!(calls, ["screenshot", "log", "prev-log"]);
        assert!(matches!(result, ResultState::Partial(42, ref failed) if failed == "game log"));
        receipt.screenshot_uploaded = true;
        receipt.previous_log_uploaded = true;
        calls.clear();
        let result = files().upload(&receipt, |path, mime, data| {
            calls.push(path.to_owned());
            assert_eq!(mime, "text/plain; charset=utf-8");
            assert_eq!(data, vec![65]);
            true
        });
        assert_eq!(calls, ["log"]);
        assert!(matches!(result, ResultState::Complete(42)));
    }
}
