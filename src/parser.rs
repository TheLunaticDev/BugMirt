#[derive(Debug, PartialEq)]
pub enum Commands {
    Confused,
    Quit,
}

pub fn get_command(input: &str) -> Commands {
    if input.eq("quit") {
        Commands::Quit
    } else {
        Commands::Confused
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn parse_command_quit() {
        assert_eq!(get_command("quit"), Commands::Quit);
    }

    #[test]
    fn parse_command_confused() {
        assert_eq!(get_command(" Edfaserhbxo sdofe "), Commands::Confused);
        assert_eq!(get_command(""), Commands::Confused);
    }
}
