mod getters;
mod setters;
mod utilities;

use getters::{get_dns_entry, get_public_ip};
use setters::{create_dns_record, update_dns_record};
use std::env::args;
use utilities::deblogger::deblogger;
use utilities::install;
use utilities::utils::get_json_data;

#[tokio::main]
async fn main() {
    // the first item is the name of the program itself, so skip it
    let argument = args().nth(1);

    if argument.is_none() {
        // runs the installer first if there is no config yet
        let config = get_json_data();
        let current_ip = get_public_ip().await;
        let dns_entry = get_dns_entry(&config).await;

        match dns_entry {
            Some(dns_ip) if dns_ip == current_ip => {
                deblogger("Your current IP already matches the DNS record.")
            }
            Some(dns_ip) => {
                deblogger(format!(
                    "Current IP address ({}) does not match the DNS record ({}).",
                    current_ip, dns_ip
                ));
                deblogger("Updating...");
                update_dns_record(&config, current_ip).await;
                deblogger("Done!")
            }
            None => {
                deblogger(format!(
                    "There is no DNS record yet. Creating one for {}...",
                    current_ip
                ));
                create_dns_record(&config, current_ip).await;
                deblogger("Done!")
            }
        }
    } else if argument.as_deref() == Some("--install") {
        install();
    } else {
        println!("Invalid argument entered.")
    }
}
