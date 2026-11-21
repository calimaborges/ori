mod messages;
mod structs;

use std::io::{self, Write};
use std::error::Error;
use messages::{send_message, user_message};
use structs::{AnthropicModel, MessageRequest};

const MAX_TOKENS: u32 = 1024;

fn prompt() -> io::Result<String> {
    print!("? ");
    io::stdout().flush()?;
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    Ok(input.trim().to_string())
}

fn main() -> Result<(), Box<dyn Error>> {
    let message = prompt()?;
    let payload = MessageRequest {
        model: AnthropicModel::Haiku,
        max_tokens: MAX_TOKENS,
        messages: vec![user_message(&message)],
    };
    let parsed = send_message(payload)?;
    println!("> {}", parsed.content[0].text);
    // println!("{:?}", parsed);
    Ok(())
}
