use crate::utilities::deblogger::deblogger_fatal;
use crate::utilities::porkbun::{check_success, post};
use crate::utilities::structs::{CreateRequest, JSONdata};

pub async fn create_dns_record(config: &JSONdata, ip: String) {
    let payload = build_request(config, ip);
    let url = build_url(config);

    let response = post(url, payload, "DNS creation request").await;
    check_success(&response)
        .unwrap_or_else(|e| deblogger_fatal("Creating the DNS entry failed.", e));
}

fn build_request(config: &JSONdata, ip: String) -> String {
    let request_json: String;

    let request = CreateRequest {
        secretapikey: config.secretapikey.clone(),
        apikey: config.apikey.clone(),
        name: config.subdomain.clone(),
        type_: "A".to_string(),
        content: ip,
        ttl: config.ttl.clone(),
    };

    request_json = serde_json::to_string(&request).unwrap_or_else(|e| {
        deblogger_fatal(
            "An error occurred when trying to package the DNS creation request.",
            e,
        )
    });

    request_json
}

fn build_url(config: &JSONdata) -> String {
    let url: String;
    url = format!(
        "https://api.porkbun.com/api/json/v3/dns/create/{}",
        config.domain
    );
    return url;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utilities::structs::example_config;

    #[test]
    fn creates_the_record_under_the_domain() {
        assert_eq!(
            build_url(&example_config()),
            "https://api.porkbun.com/api/json/v3/dns/create/example.com"
        );
    }

    #[test]
    fn sends_everything_porkbun_needs() {
        let request = build_request(&example_config(), "203.0.113.7".to_string());
        let request: serde_json::Value = serde_json::from_str(&request).unwrap();

        assert_eq!(
            request,
            serde_json::json!({
                "secretapikey": "secret",
                "apikey": "key",
                "name": "www",
                "type": "A",
                "content": "203.0.113.7",
                "ttl": "600"
            })
        );
    }
}
