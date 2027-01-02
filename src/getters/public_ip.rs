use crate::utilities::deblogger::{deblogger, deblogger_fatal};
use crate::utilities::utils::{full_error, http_client};
use std::net::Ipv4Addr;
use std::time::Duration;
use tokio::time::sleep;

// get current public ip from ipify
pub async fn get_public_ip() -> String {
    for i in 1..=3 {
        if let Ok(ip) = fetch_ip().await {
            return ip.to_string();
        }

        deblogger(format!(
            "Unable to get IP address from ipify... Trying again in 10 seconds. [{}/3]",
            i
        ));
        sleep(Duration::from_secs(10)).await;
    }

    // the fourth and last attempt, so give up if this one fails too
    match fetch_ip().await {
        Ok(ip) => ip.to_string(),
        Err(e) => deblogger_fatal(
            "Attempts to get IP address from ipify repeatedly failed.",
            e,
        ),
    }
}

async fn fetch_ip() -> Result<Ipv4Addr, String> {
    let response = http_client()
        .get("https://api.ipify.org")
        .send()
        .await
        .map_err(full_error)?;

    // a 4xx or 5xx reply still counts as a successful request, so check for it here
    let response = response.error_for_status().map_err(full_error)?;
    let body = response.text().await.map_err(full_error)?;

    parse_ip(&body)
}

// make sure the reply really is a public IPv4 address before it gets anywhere near the DNS record
fn parse_ip(body: &str) -> Result<Ipv4Addr, String> {
    let ip: Ipv4Addr = body.trim().parse().map_err(|_| {
        // the reply could be a whole web page, so only keep the start of it for the log
        let preview: String = body.chars().take(100).collect();
        format!("Expected an IPv4 address but got {:?}", preview)
    })?;

    if is_public(ip) {
        Ok(ip)
    } else {
        Err(format!("Expected a public IP address but got {}", ip))
    }
}

// some ranges are set aside for special uses, so they can never be a real public address
// (Rust has Ipv4Addr::is_global() for this, but it is not in the stable version yet)
fn is_public(ip: Ipv4Addr) -> bool {
    let reserved = match ip.octets() {
        [0, ..] => true,                          // "this network"
        [100, second, ..] => second & 0xC0 == 64, // 100.64.0.0/10, shared by an ISP's customers
        [192, 0, 0, _] => true,                   // special protocol uses
        [198, second, ..] => second & 0xFE == 18, // 198.18.0.0/15, network speed tests
        [first, ..] => first >= 240,              // reserved for the future, and broadcast
    };

    !(reserved
        || ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_documentation()
        || ip.is_multicast())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_an_ipv4_address() {
        assert_eq!(parse_ip("8.8.4.4"), Ok(Ipv4Addr::new(8, 8, 4, 4)));
    }

    #[test]
    fn ignores_surrounding_whitespace() {
        assert_eq!(parse_ip(" 8.8.4.4\n"), Ok(Ipv4Addr::new(8, 8, 4, 4)));
    }

    #[test]
    fn rejects_addresses_that_are_not_public() {
        let not_public = [
            "0.0.0.0",
            "10.0.0.1",
            "100.64.0.1",
            "100.127.255.255",
            "127.0.0.1",
            "169.254.1.1",
            "172.16.0.1",
            "192.0.0.1",
            "192.168.1.1",
            "198.18.0.1",
            "198.19.255.255",
            "203.0.113.7",
            "224.0.0.1",
            "240.0.0.1",
            "255.255.255.255",
        ];

        for ip in not_public {
            let error = parse_ip(ip).unwrap_err();
            assert!(error.contains("public"), "{} gave {:?}", ip, error);
        }
    }

    // a range that is too wide would stop the program working for somebody
    #[test]
    fn accepts_addresses_just_outside_the_reserved_ranges() {
        let public = [
            "1.0.0.0",
            "9.255.255.255",
            "11.0.0.0",
            "100.63.255.255",
            "100.128.0.0",
            "172.15.255.255",
            "172.32.0.0",
            "192.0.1.0",
            "192.167.255.255",
            "192.169.0.0",
            "198.17.255.255",
            "198.20.0.0",
            "223.255.255.255",
        ];

        for ip in public {
            assert!(parse_ip(ip).is_ok(), "should have accepted {}", ip);
        }
    }

    #[test]
    fn rejects_anything_that_is_not_ipv4() {
        let bad_replies = [
            "",
            "<html>502 Bad Gateway</html>",
            "999.8.4.4",
            "8.8.4",
            "8.8.4.4 extra",
            "2001:db8::1",
        ];

        for reply in bad_replies {
            assert!(parse_ip(reply).is_err(), "should have rejected {:?}", reply);
        }
    }

    #[test]
    fn shortens_long_replies_in_the_error() {
        let error = parse_ip(&"x".repeat(5000)).unwrap_err();
        assert!(error.len() < 200);
    }
}
