use std::{error::Error, fs};

fn main() -> Result<(), Box<dyn Error>> {
    let intro_text = fs::read_to_string("assets/intro.txt")?;
    println!("{intro_text}");
    Ok(())
}
