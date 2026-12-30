use crate::utilities::deblogger::deblogger_fatal;
use crate::utilities::structs::{CreateRequest, JSONdata, Status};
use crate::utilities::utils::{full_error, http_client};

pub async fn create_dns_record(config: &JSONdata, ip: String) {
    let payload = build_request(config, ip);
    let url = build_url(config);
    send_request(payload, url).await;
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

async fn send_request(payload: String, target_url: String) {
    let request = http_client();

    let response = request
        .post(target_url)
        .body(payload)
        .send()
        .await
        .unwrap_or_else(|e| {
            deblogger_fatal(
                "An error occurred when sending the DNS creation request.",
                full_error(e),
            )
        });

    let response = response.text().await.unwrap_or_else(|e| {
        deblogger_fatal(
            "The connection failed while reading the reply to the DNS creation request.",
            full_error(e),
        )
    });

    let result: Status = serde_json::from_str(response.as_str()).unwrap_or_else(|_e| {
        deblogger_fatal("Could not decipher the response from the server.", response)
    });

    if result.status != "SUCCESS" {
        deblogger_fatal("Creating the DNS entry failed.", format!("{:#?}", result))
    }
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
