use std::{
    error::Error,
    fs,
    io::{self, Write},
};

use bugmirt::parser;

fn main() -> Result<(), Box<dyn Error>> {
    let intro_text = fs::read_to_string("assets/intro.txt")?;
    println!("{intro_text}");

    loop {
        let input = take_input();
        let command = parser::get_command(&input);

        match command {
            parser::Commands::Confused => println!("I am afraid I don't understand you!"),
            parser::Commands::Quit => {
                println!("Have a nice day!");
                break;
            }
        }
    }

    Ok(())
}

fn take_input() -> String {
    print!("> ");
    io::stdout().flush().unwrap();

    let mut input = String::new();

    match io::stdin().read_line(&mut input) {
        Ok(_) => input.trim().to_lowercase(),
        Err(error) => {
            println!("Failed to take input: {error}");
            "".to_string()
        }
    }
}
