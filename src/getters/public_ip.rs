use crate::utilities::deblogger::{deblogger, deblogger_fatal};
use crate::utilities::utils::{full_error, http_client};
use std::net::Ipv4Addr;
use std::time;
use tokio::time::sleep;

// get current public ip from ipify
pub async fn current_ip() -> String {
    let mut error: String = String::new();
    let mut i = 1;
    while i <= 4 {
        let request = fetch_ip().await;

        match request {
            Ok(ip) => {
                return ip.to_string();
            }
            Err(e) => {
                if i == 4 {
                    error = e;
                    break;
                } else {
                    deblogger(format!(
                        "Unable to get IP address from ipify... Trying again in 10 seconds. [{}/3]",
                        i
                    ));
                    sleep(time::Duration::from_secs(10)).await
                }
            }
        }

        i += 1;
    }

    deblogger_fatal(
        "Attempts to get IP address from ipify repeatedly failed.",
        error,
    );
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

// make sure the reply really is an IPv4 address before it gets anywhere near the DNS record
fn parse_ip(body: &str) -> Result<Ipv4Addr, String> {
    body.trim().parse().map_err(|_| {
        // the reply could be a whole web page, so only keep the start of it for the log
        let preview: String = body.chars().take(100).collect();
        format!("Expected an IPv4 address but got {:?}", preview)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_an_ipv4_address() {
        assert_eq!(parse_ip("203.0.113.7"), Ok(Ipv4Addr::new(203, 0, 113, 7)));
    }

    #[test]
    fn ignores_surrounding_whitespace() {
        assert_eq!(
            parse_ip(" 203.0.113.7\n"),
            Ok(Ipv4Addr::new(203, 0, 113, 7))
        );
    }

    #[test]
    fn rejects_anything_that_is_not_ipv4() {
        let bad_replies = [
            "",
            "<html>502 Bad Gateway</html>",
            "999.0.113.7",
            "203.0.113",
            "203.0.113.7 extra",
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
