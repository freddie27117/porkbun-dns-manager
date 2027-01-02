use crate::utilities::deblogger::deblogger_fatal;
use crate::utilities::structs::Status;
use crate::utilities::utils::{full_error, http_client};

// every request about the DNS records starts with this address
pub const API_URL: &str = "https://api.porkbun.com/api/json/v3";

// replies with the public ip address of whoever asks, no keys needed
// it has to be api-ipv4, since plain "api" could reply with an IPv6 address
pub const IP_URL: &str = "https://api-ipv4.porkbun.com/api/json/v3/ip";

// send a request to porkbun and return the text of its reply
// request_name is only used in the log, e.g. "DNS update request"
pub async fn post(url: String, payload: String, request_name: &str) -> String {
    let response = http_client()
        .post(url)
        .body(payload)
        .send()
        .await
        .unwrap_or_else(|e| {
            deblogger_fatal(
                format!("An error occurred when sending the {}.", request_name),
                full_error(e),
            )
        });

    response.text().await.unwrap_or_else(|e| {
        deblogger_fatal(
            format!(
                "The connection failed while reading the reply to the {}.",
                request_name
            ),
            full_error(e),
        )
    })
}

// for requests that change something, where all that matters is whether it worked
pub fn check_success(response: &str) -> Result<(), String> {
    match serde_json::from_str::<Status>(response) {
        Ok(result) if result.status == "SUCCESS" => Ok(()),
        _ => Err(format!(
            "The server's response was not as expected: {}",
            response
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_a_success_reply() {
        assert_eq!(check_success(r#"{"status":"SUCCESS"}"#), Ok(()));
        // creating a record also sends back its id
        assert_eq!(check_success(r#"{"status":"SUCCESS","id":123}"#), Ok(()));
    }

    #[test]
    fn anything_else_is_an_error_that_shows_the_reply() {
        let bad_replies = [
            "",
            "<html>502 Bad Gateway</html>",
            r#"{"status":"ERROR","message":"Invalid API key."}"#,
            r#"{"message":"no status"}"#,
        ];

        for reply in bad_replies {
            let error = check_success(reply).unwrap_err();
            assert!(error.ends_with(reply), "{:?} gave {:?}", reply, error);
        }
    }
}
