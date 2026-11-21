mod jsonl;
mod messages;
mod structs;

use jsonl::insert;
use messages::{send_message, user_message};
use std::error::Error;
use std::io::{self, Write};
use std::path::Path;
use structs::{AnthropicModel, MessageRequest};
use time::{OffsetDateTime, macros::format_description};

const MAX_TOKENS: u32 = 1024;
const DB_PATH: &str = "sessions/";

fn new_session_id() -> Result<String, time::error::Format> {
    let now = OffsetDateTime::now_utc();
    let fmt =
        format_description!("[year]-[month]-[day]-[hour]-[minute]-[second]-[subsecond digits:3]");
    let formatted = now.format(&fmt)?;
    Ok(format!("session-{formatted}"))
}

fn prompt() -> io::Result<String> {
    print!("? ");
    io::stdout().flush()?;
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    Ok(input.trim().to_string())
}

fn main() -> Result<(), Box<dyn Error>> {
    let session_id = new_session_id()?;
    println!("Starting {session_id}...");
    let input = prompt()?;
    let message = user_message(&input);
    let session_path = format!("{DB_PATH}/{session_id}.jsonl");
    let session_path = Path::new(&session_path);
    insert(&session_path, &message)?;
    let payload = MessageRequest {
        model: AnthropicModel::Haiku,
        max_tokens: MAX_TOKENS,
        messages: vec![message],
    };
    let parsed = send_message(payload)?;
    insert(&session_path, &parsed)?;
    println!("> {}", parsed.content[0].text);
    // println!("{:?}", parsed);
    Ok(())
}
