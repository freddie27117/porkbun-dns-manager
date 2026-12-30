mod getters;
pub mod utilities;
use getters::{get_dns_entry, get_public_ip};
use utilities::deblogger::deblogger;
use utilities::install;
use utilities::utils::get_json_data;
mod setters;
use setters::{create_dns_record, set_dns_record};
use std::env::args;

#[tokio::main]
async fn main() {
    let args: Vec<_> = args().collect();

    if args.len() == 1 {
        // runs the installer first if there is no config yet
        let config = get_json_data();
        let current_ip = get_public_ip().await;
        let dns_entry = get_dns_entry(&config).await;

        match dns_entry {
            Some(dns_ip) if dns_ip == current_ip => {
                deblogger("Your current IP already matches the cached record.")
            }
            Some(dns_ip) => {
                deblogger(format!(
                    "Current IP address ({}) does not match the cached DNS address ({}).",
                    current_ip, dns_ip
                ));
                deblogger("Updating...");
                set_dns_record(&config, current_ip).await;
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
    } else if args.len() > 1 && args[1] == "--install" {
        install();
    } else {
        println!("Invalid argument entered.")
    }
}
