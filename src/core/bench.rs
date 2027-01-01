use std::net::{TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq)]
pub struct TimingWaterfall {
    pub dns_ms: f64,
    pub tcp_ms: f64,
    pub tls_ms: f64,
    pub ttfb_ms: f64,
    pub transfer_ms: f64,
    pub total_ms: f64,
}

impl TimingWaterfall {
    pub fn compute_total(&self) -> f64 {
        self.dns_ms + self.tcp_ms + self.tls_ms + self.ttfb_ms + self.transfer_ms
    }
}

pub fn extract_host_port(url: &str) -> Option<(String, u16, bool)> {
    let (is_https, rest) = if let Some(r) = url.strip_prefix("https://") {
        (true, r)
    } else if let Some(r) = url.strip_prefix("http://") {
        (false, r)
    } else {
        (false, url)
    };
    let authority = rest.split('/').next()?.split('?').next()?;
    let default_port = if is_https { 443 } else { 80 };
    if let Some((host, port_s)) = authority.rsplit_once(':') {
        if let Ok(port) = port_s.parse::<u16>() {
            return Some((host.to_string(), port, is_https));
        }
    }
    Some((authority.to_string(), default_port, is_https))
}

pub fn probe_dns_tcp(url: &str) -> (f64, f64, bool) {
    let Some((host, port, is_https)) = extract_host_port(url) else {
        return (0.0, 0.0, false);
    };
    let t_dns = Instant::now();
    let addr = format!("{host}:{port}").to_socket_addrs().ok().and_then(|mut it| it.next());
    let dns_ms = t_dns.elapsed().as_secs_f64() * 1000.0;

    let tcp_ms = if let Some(sa) = addr {
        let t_tcp = Instant::now();
        let _ = TcpStream::connect_timeout(&sa, Duration::from_secs(3));
        t_tcp.elapsed().as_secs_f64() * 1000.0
    } else {
        0.0
    };
    (dns_ms, tcp_ms, is_https)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_host_and_port() {
        assert_eq!(
            extract_host_port("https://api.example.com/v1"),
            Some(("api.example.com".to_string(), 443, true))
        );
        assert_eq!(
            extract_host_port("http://localhost:8080/test"),
            Some(("localhost".to_string(), 8080, false))
        );
    }

    #[test]
    fn sums_waterfall_phases() {
        let wf = TimingWaterfall {
            dns_ms: 10.0,
            tcp_ms: 20.0,
            tls_ms: 30.0,
            ttfb_ms: 40.0,
            transfer_ms: 5.0,
            total_ms: 105.0,
        };
        assert!((wf.compute_total() - 105.0).abs() < 1e-6);
    }
}
