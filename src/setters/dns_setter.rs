use crate::utilities::deblogger::deblogger_fatal;
use crate::utilities::structs::{JSONdata, Status, UpdateRequest};
use crate::utilities::utils::{full_error, http_client};

pub async fn update_dns_record(config: &JSONdata, ip: String) {
    let payload = build_request(config, ip);
    let url = build_url(config);
    send_request(payload, url).await;
}

fn build_request(config: &JSONdata, ip: String) -> String {
    let request = UpdateRequest {
        secretapikey: config.secretapikey.clone(),
        apikey: config.apikey.clone(),
        content: ip,
        ttl: config.ttl.clone(),
    };

    let request_json = serde_json::to_string(&request).unwrap_or_else(|e| {
        deblogger_fatal(
            "An error occurred when trying to package the DNS update request.",
            e,
        )
    });
    request_json
}

fn build_url(config: &JSONdata) -> String {
    let url = format!(
        "https://api.porkbun.com/api/json/v3/dns/editByNameType/{}/A/{}",
        config.domain, config.subdomain
    );
    url
}

async fn send_request(payload: String, target_url: String) {
    let request = http_client();

    let response = request
        .post(target_url)
        .body(payload)
        .send()
        .await
        .unwrap_or_else(|e| {
            deblogger_fatal(
                "An error occurred when sending the DNS update request.",
                full_error(e),
            )
        });

    let response = response.text().await.unwrap_or_else(|e| {
        deblogger_fatal(
            "The connection failed while reading the reply to the DNS update request.",
            full_error(e),
        )
    });

    let result: Status = serde_json::from_str(response.as_str()).unwrap_or_else(|e| {
        deblogger_fatal(
            format!(
                "Could not decipher the response from the server. The response was '{}'",
                response
            ),
            e,
        )
    });

    if result.status != "SUCCESS" {
        deblogger_fatal("Updating the DNS entry failed.", format!("{:#?}", result))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utilities::structs::example_config;

    #[test]
    fn updates_the_right_record() {
        assert_eq!(
            build_url(&example_config()),
            "https://api.porkbun.com/api/json/v3/dns/editByNameType/example.com/A/www"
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
                "content": "203.0.113.7",
                "ttl": "600"
            })
        );
    }
}
