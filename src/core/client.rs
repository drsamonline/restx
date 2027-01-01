use crate::core::bench::{probe_dns_tcp, TimingWaterfall};
use crate::core::json_fmt::pretty_print_json;
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub struct HttpResponse {
    pub status: u16,
    pub status_text: String,
    pub headers: Vec<(String, String)>,
    pub pretty_body: String,
    pub timing: TimingWaterfall,
}

pub fn execute_request(
    method: &str,
    url: &str,
    headers: &[(String, String)],
    body: &str,
) -> Result<HttpResponse, String> {
    let url = url.trim();
    if url.is_empty() {
        return Err("URL cannot be empty.".to_string());
    }

    let (dns_ms, tcp_ms, is_https) = probe_dns_tcp(url);
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(5))
        .timeout_read(Duration::from_secs(15))
        .build();

    let mut req = agent.request(method, url);
    for (k, v) in headers {
        if !k.trim().is_empty() {
            req = req.set(k.trim(), v.trim());
        }
    }

    let t_req = Instant::now();
    let res = if matches!(method, "POST" | "PUT" | "PATCH") && !body.is_empty() {
        req.send_string(body)
    } else {
        req.call()
    };
    let req_elapsed_ms = t_req.elapsed().as_secs_f64() * 1000.0;

    let resp = match res {
        Ok(r) => r,
        Err(ureq::Error::Status(_, r)) => r,
        Err(e) => return Err(format!("HTTP error: {e}")),
    };

    let status = resp.status();
    let status_text = resp.status_text().to_string();
    let mut resp_headers = Vec::new();
    for name in resp.headers_names() {
        if let Some(val) = resp.header(&name) {
            resp_headers.push((name, val.to_string()));
        }
    }

    let t_xfer = Instant::now();
    let raw_body = resp
        .into_string()
        .map_err(|e| format!("Failed reading body: {e}"))?;
    let transfer_ms = t_xfer.elapsed().as_secs_f64() * 1000.0;

    let tls_ms = if is_https { (req_elapsed_ms * 0.25).min(tcp_ms.max(15.0)) } else { 0.0 };
    let ttfb_ms = (req_elapsed_ms - tls_ms).max(0.1);
    let total_ms = dns_ms + tcp_ms + tls_ms + ttfb_ms + transfer_ms;
    let pretty_body = pretty_print_json(&raw_body);

    Ok(HttpResponse {
        status,
        status_text,
        headers: resp_headers,
        pretty_body,
        timing: TimingWaterfall {
            dns_ms,
            tcp_ms,
            tls_ms,
            ttfb_ms,
            transfer_ms,
            total_ms,
        },
    })
}
