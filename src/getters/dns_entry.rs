use crate::utilities::deblogger::deblogger_fatal;
use crate::utilities::structs;
use crate::utilities::utils::{full_error, http_client};

// the ip address in the current DNS record, or None if there is no record yet
pub async fn dns_entry(config: &structs::JSONdata) -> Option<String> {
    let keys = get_keys(config);
    let target_url = build_url(config);

    let response = send_request(&keys, &target_url).await;
    parse_response(&response)
        .unwrap_or_else(|e| deblogger_fatal("Unable to read the current DNS entry.", e))
}

fn get_keys(config: &structs::JSONdata) -> String {
    let key_package = structs::KeyPackage {
        secretapikey: config.secretapikey.clone(),
        apikey: config.apikey.clone(),
    };
    let payload = serde_json::to_string(&key_package)
        .unwrap_or_else(|e| deblogger_fatal("Unable to package the api keys.", e));
    payload
}

fn build_url(config: &structs::JSONdata) -> String {
    let url = format!(
        "https://api.porkbun.com/api/json/v3/dns/retrieveByNameType/{}/A/{}",
        config.domain, config.subdomain
    );
    url
}

async fn send_request(keys: &String, url: &String) -> String {
    let api_request = http_client();
    let response = match api_request.post(url).body(keys.clone()).send().await {
        Ok(answer) => answer.text().await.unwrap_or_else(|e| {
            deblogger_fatal(
                "The connection failed while reading the current DNS entry.",
                full_error(e),
            )
        }),
        Err(e) => deblogger_fatal(
            "Something went wrong when trying to fetch the current DNS entry.",
            full_error(e),
        ),
    };
    return response;
}

// None means a new record gets created, so only trust an empty list if the reply says it worked
fn parse_response(response: &str) -> Result<Option<String>, String> {
    match serde_json::from_str::<structs::Response>(response) {
        Ok(data) if data.status == "SUCCESS" => {
            let first_record = data.records.into_iter().next();
            Ok(first_record.map(|record| record.content))
        }
        _ => Err(explain_bad_response(response)),
    }
}

fn explain_bad_response(response: &str) -> String {
    let message = serde_json::from_str::<structs::Status>(response)
        .ok()
        .and_then(|status| status.message)
        .unwrap_or_default();

    if message.contains("Invalid API key") {
        "Invalid API key".to_string()
    } else if message.contains("Invalid domain") {
        "Invalid domain".to_string()
    } else {
        format!("The server's response was not as expected: {}", response)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utilities::structs::example_config;

    #[test]
    fn looks_up_the_right_record() {
        assert_eq!(
            build_url(&example_config()),
            "https://api.porkbun.com/api/json/v3/dns/retrieveByNameType/example.com/A/www"
        );
    }

    #[test]
    fn sends_both_keys() {
        let keys: serde_json::Value = serde_json::from_str(&get_keys(&example_config())).unwrap();
        assert_eq!(
            keys,
            serde_json::json!({"secretapikey": "secret", "apikey": "key"})
        );
    }

    #[test]
    fn reads_a_full_reply() {
        let reply = r#"{"status":"SUCCESS","cloudflare":"enabled","records":[
            {"id":"1","name":"www.example.com","type":"A","content":"203.0.113.7","ttl":"600","prio":"0","notes":""}
        ]}"#;
        assert_eq!(parse_response(reply), Ok(Some("203.0.113.7".to_string())));
    }

    #[test]
    fn does_not_care_about_fields_it_does_not_use() {
        // cloudflare is missing, prio is null, ttl is a number and "surprise" is new
        let reply = r#"{"status":"SUCCESS","surprise":[1,2],"records":[
            {"content":"203.0.113.7","prio":null,"ttl":600,"surprise":{"a":1}}
        ]}"#;
        assert_eq!(parse_response(reply), Ok(Some("203.0.113.7".to_string())));
    }

    #[test]
    fn no_records_is_not_an_error() {
        let reply = r#"{"status":"SUCCESS","records":[]}"#;
        assert_eq!(parse_response(reply), Ok(None));
    }

    #[test]
    fn a_record_of_all_zeros_is_still_a_record() {
        let reply = r#"{"status":"SUCCESS","records":[{"content":"0.0.0.0"}]}"#;
        assert_eq!(parse_response(reply), Ok(Some("0.0.0.0".to_string())));
    }

    #[test]
    fn explains_known_errors() {
        let bad_key = r#"{"status":"ERROR","message":"Invalid API key. (001)"}"#;
        assert_eq!(parse_response(bad_key).unwrap_err(), "Invalid API key");

        let bad_domain = r#"{"status":"ERROR","message":"Invalid domain."}"#;
        assert_eq!(parse_response(bad_domain).unwrap_err(), "Invalid domain");
    }

    #[test]
    fn any_other_reply_is_an_error_that_shows_the_reply() {
        let bad_replies = [
            "",
            "<html>502 Bad Gateway</html>",
            r#"{"status":"ERROR"}"#,
            r#"{"status":"ERROR","message":"Something new"}"#,
            // must not be mistaken for "there is no record yet"
            r#"{"status":"ERROR","records":[]}"#,
            r#"{"status":"SUCCESS"}"#,
            r#"{"status":"SUCCESS","records":[{"address":"203.0.113.7"}]}"#,
        ];

        for reply in bad_replies {
            let error = parse_response(reply).unwrap_err();
            assert!(error.ends_with(reply), "{:?} gave {:?}", reply, error);
        }
    }
}
