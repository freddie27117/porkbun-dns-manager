use crate::utilities;
use crate::utilities::deblogger::deblogger_fatal;
use crate::utilities::structs::JSONdata;
use home::home_dir;
use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;
use std::time::Duration;

pub const FILE_LOCATION: &str = ".config/porkbun-manager";

// how long a web request can take in total, including reading the reply, before giving up
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

// reqwest has no time limit by default, so every request should use this client
pub fn http_client() -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(REQUEST_TIMEOUT)
        .build()
        .unwrap_or_else(|e| deblogger_fatal("Unable to set up the web client.", full_error(e)))
}

// an error only shows its own message, not what caused it, so follow the chain and join them all
// e.g. "error sending request for url (...): operation timed out"
pub fn full_error(error: impl std::error::Error) -> String {
    let mut message = error.to_string();
    let mut cause = error.source();

    while let Some(e) = cause {
        message.push_str(&format!(": {}", e));
        cause = e.source();
    }

    message
}

pub fn get_json_data() -> JSONdata {
    let home_path = home_dir().expect("Unable to fetch your home directory");
    let file_path = home_path.join(FILE_LOCATION).join("config.json");

    if file_path.exists() {
        return retrieve_data(file_path);
    } else {
        utilities::install();
        return retrieve_data(file_path);
    }
}

fn retrieve_data(file_path: PathBuf) -> JSONdata {
    let file = File::open(&file_path)
        .unwrap_or_else(|e| deblogger_fatal("Unable to open the config.json file", e));
    let reader = BufReader::new(&file);
    let contents: JSONdata = serde_json::from_reader(reader)
        .unwrap_or_else(|e| deblogger_fatal("Unable to serialize the retrieved json data", e));

    return contents;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;
    use std::fmt;

    // a stand-in error that can be caused by another one
    #[derive(Debug)]
    struct FakeError(&'static str, Option<Box<FakeError>>);

    impl fmt::Display for FakeError {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            write!(f, "{}", self.0)
        }
    }

    impl Error for FakeError {
        fn source(&self) -> Option<&(dyn Error + 'static)> {
            self.1
                .as_ref()
                .map(|e| e.as_ref() as &(dyn Error + 'static))
        }
    }

    #[test]
    fn full_error_includes_every_cause() {
        let timeout = FakeError("timed out", None);
        let body = FakeError("body error", Some(Box::new(timeout)));
        let request = FakeError("request failed", Some(Box::new(body)));

        assert_eq!(full_error(request), "request failed: body error: timed out");
    }

    #[test]
    fn full_error_without_a_cause_is_just_the_message() {
        assert_eq!(full_error(FakeError("oops", None)), "oops");
    }
}
