use serde::{Deserialize, Serialize};

// the user's settings, as saved in config.json
#[derive(Deserialize, Serialize)]
pub struct JSONdata {
    pub domain: String,
    pub subdomain: String,
    pub ttl: String,
    pub secretapikey: String,
    pub apikey: String,
}

// for receiving
// porkbun sends more than this, but serde skips any field that is not listed here
// only list what the program uses, since a listed field that is missing is an error
#[derive(Deserialize)]
pub struct Record {
    pub content: String,
}

#[derive(Deserialize)]
pub struct Response {
    pub status: String,
    pub records: Vec<Record>,
}

#[derive(Deserialize)]
pub struct Status {
    pub status: String,
    pub message: Option<String>,
}

#[derive(Deserialize)]
pub struct PublicIp {
    pub status: String,
    #[serde(rename = "yourIp")]
    pub your_ip: String,
}

// for sending
#[derive(Serialize)]
pub struct KeyPackage {
    pub secretapikey: String,
    pub apikey: String,
}

#[derive(Serialize)]
pub struct UpdateRequest {
    pub secretapikey: String,
    pub apikey: String,
    pub content: String,
    pub ttl: String,
}

#[derive(Serialize)]
pub struct CreateRequest {
    pub secretapikey: String,
    pub apikey: String,
    pub name: String,
    #[serde(rename = "type")]
    pub type_: String,
    pub content: String,
    pub ttl: String,
}

// a made up config for the tests
#[cfg(test)]
pub fn example_config() -> JSONdata {
    JSONdata {
        domain: "example.com".to_string(),
        subdomain: "www".to_string(),
        ttl: "600".to_string(),
        secretapikey: "secret".to_string(),
        apikey: "key".to_string(),
    }
}
