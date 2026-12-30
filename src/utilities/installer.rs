use crate::utilities::deblogger::{deblogger, deblogger_fatal};
use crate::utilities::structs::JSONdata;
use crate::utilities::utils::FILE_LOCATION;
use home::home_dir;
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::Path;

pub fn install() {
    make_directory();
    make_default_json();
}

fn make_directory() {
    let home_dir = home_dir().expect("Unable to fetch your home directory");
    let directory = home_dir.join(Path::new(FILE_LOCATION));

    fs::create_dir_all(directory).expect("Could not create working directory");
}

fn make_default_json() {
    let home_dir: std::path::PathBuf = home_dir().expect("Unable to fetch your home directory");
    let file_location = home_dir.join(Path::new(FILE_LOCATION)).join("config.json");

    let data = get_install_info();

    let json_data = serde_json::to_string_pretty(&data)
        .unwrap_or_else(|error| deblogger_fatal("Unable to format json credentials", error));

    let mut file = create_private_file(&file_location)
        .unwrap_or_else(|error| deblogger_fatal("Unable to create the config.json file", error));

    write!(file, "{}", json_data)
        .unwrap_or_else(|error| deblogger_fatal("Unable to write credentials to json file", error));
    deblogger("Created JSON file");
}

// the config holds the API keys, so only the user running the installer should be able to read it
// (on Windows the user's home folder already takes care of this)
fn create_private_file(path: &Path) -> io::Result<fs::File> {
    let mut options = fs::OpenOptions::new();
    options.create(true).write(true).truncate(true);

    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }

    let file = options.open(path)?;

    // the mode above only applies to new files, so correct a file that was already there
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(fs::Permissions::from_mode(0o600))?;
    }

    Ok(file)
}

fn get_install_info() -> JSONdata {
    let mut input = io::stdin().lock();
    let mut answer = |prompt: &str, can_be_blank: bool| {
        ask(&mut input, prompt, can_be_blank).unwrap_or_else(|error| {
            deblogger_fatal(
                "Setup did not finish, so no settings were saved. Run './porkbun-manager --install' from a terminal.",
                error,
            )
        })
    };

    JSONdata {
        domain: answer("Domain", false),
        subdomain: answer("Subdomain (leave blank for the main domain)", true),
        ttl: answer("ttl", false),
        secretapikey: answer("Secret API Key", false),
        apikey: answer("API Key", false),
    }
}

// keep asking until there is a usable answer
fn ask(input: &mut impl BufRead, prompt: &str, can_be_blank: bool) -> io::Result<String> {
    loop {
        print!("Enter {}: ", prompt);
        io::stdout().flush()?;

        // reading 0 bytes means the input has ended, e.g. when cron runs this with no keyboard
        let mut line = String::new();
        if input.read_line(&mut line)? == 0 {
            println!();
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "there was nobody to answer the setup questions",
            ));
        }

        let line = line.trim();
        if !line.is_empty() || can_be_blank {
            return Ok(line.to_string());
        }

        println!("This one can't be blank.");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn temp_file(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("porkbun-manager-{}-{}", std::process::id(), name))
    }

    #[test]
    fn trims_the_answer() {
        let mut input = "  example.com \r\n".as_bytes();
        assert_eq!(ask(&mut input, "Domain", false).unwrap(), "example.com");
    }

    #[test]
    fn asks_again_after_a_blank_answer() {
        let mut input = "\n   \nexample.com\n".as_bytes();
        assert_eq!(ask(&mut input, "Domain", false).unwrap(), "example.com");
    }

    #[test]
    fn allows_a_blank_answer_when_told_to() {
        let mut input = "\nnext answer\n".as_bytes();
        assert_eq!(ask(&mut input, "Subdomain", true).unwrap(), "");
    }

    #[test]
    fn gives_up_when_the_input_ends() {
        // even a question that can be blank needs somebody to answer it
        for can_be_blank in [true, false] {
            let error = ask(&mut "".as_bytes(), "Domain", can_be_blank).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::UnexpectedEof);
        }
    }

    #[test]
    fn replaces_the_contents_of_an_existing_file() {
        let path = temp_file("replace");
        fs::write(&path, "something much longer than the new contents").unwrap();

        write!(create_private_file(&path).unwrap(), "new").unwrap();
        let contents = fs::read_to_string(&path).unwrap();
        fs::remove_file(&path).unwrap();

        assert_eq!(contents, "new");
    }

    // only runs on Linux and macOS, Windows does not have these permissions
    #[cfg(unix)]
    #[test]
    fn only_the_owner_can_read_the_file() {
        use std::os::unix::fs::PermissionsExt;
        let mode = |path: &Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;

        let new_file = temp_file("new");
        create_private_file(&new_file).unwrap();
        let new_mode = mode(&new_file);
        fs::remove_file(&new_file).unwrap();

        let old_file = temp_file("old");
        fs::write(&old_file, "").unwrap();
        fs::set_permissions(&old_file, fs::Permissions::from_mode(0o644)).unwrap();
        create_private_file(&old_file).unwrap();
        let old_mode = mode(&old_file);
        fs::remove_file(&old_file).unwrap();

        assert_eq!(new_mode, 0o600);
        assert_eq!(old_mode, 0o600);
    }
}
