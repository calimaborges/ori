mod jsonl;
mod messages;
mod structs;

use jsonl::insert;
use messages::{send_message, user_message};
use std::error::Error;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use structs::{AnthropicModel, MessageContent, MessageRequest, MessageStopReason, StoredMessage};
use time::{OffsetDateTime, macros::format_description};

const MAX_TOKENS: u32 = 1024;
const DB_PATH: &str = "sessions/";

fn list_sessions() -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for item in fs::read_dir(DB_PATH)? {
        let entry = item?;
        let path = entry.path();
        if path.is_file() {
            files.push(path);
        }
    }
    files.sort();
    files.reverse();
    Ok(files)
}

fn new_session_id() -> Result<String, time::error::Format> {
    let now = OffsetDateTime::now_utc();
    let fmt =
        format_description!("[year]-[month]-[day]-[hour]-[minute]-[second]-[subsecond digits:3]");
    let formatted = now.format(&fmt)?;
    Ok(format!("session-{formatted}"))
}

fn print_session_list(sessions: &Vec<PathBuf>) {
    for (idx, session) in sessions.iter().enumerate() {
        println!("{}. {}", idx + 1, session.display());
    }
}

fn prompt(text: &str) -> io::Result<String> {
    print!("{}", text);
    io::stdout().flush()?;
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    Ok(input.trim().to_string())
}

fn prompt_u32(text: &str) -> io::Result<u32> {
    loop {
        let raw = prompt(text)?;
        match raw.parse::<u32>() {
            Ok(n) => return Ok(n),
            Err(_) => println!("Enter a number"),
        }
    }
}

fn path_from_session_id(session_id: &str) -> PathBuf {
    PathBuf::from(format!("{DB_PATH}/{session_id}.jsonl"))
}

fn select_session() -> Result<PathBuf, Box<dyn Error>> {
    let session_list = list_sessions()?;
    println!("0. new session");
    print_session_list(&session_list);
    let session_idx = prompt_u32("session: ")?;
    if session_idx == 0 {
        let session_id = new_session_id()?;
        println!("Starting {session_id}...");
        Ok(path_from_session_id(&session_id))
    } else {
        Ok(session_list[(session_idx - 1) as usize].clone())
    }
}

fn print_chat(message: &StoredMessage) {
    match message {
        StoredMessage::User { content, .. } => println!("? {content}"),
        StoredMessage::Assistant {
            content, thinking, ..
        } => {
            if let Some(thinking) = thinking {
                if !thinking.is_empty() {
                    println!("(thinking) {thinking}");
                }
            }
            println!("> {content}");
        }
    }
}

fn load_session_message_list(path: &Path) -> Result<Vec<StoredMessage>, Box<dyn Error>> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let mut messages = Vec::new();
    for line in jsonl::read(path)? {
        if line.trim().is_empty() {
            continue;
        }
        messages.push(serde_json::from_str(&line)?);
    }
    Ok(messages)
}

fn main() -> Result<(), Box<dyn Error>> {
    let session_path = select_session()?;
    let mut transcript = load_session_message_list(&session_path)?;
    for m in &transcript {
        print_chat(&m);
    }
    loop {
        let input = prompt("? ")?;
        let stored_user_message = StoredMessage::from(&user_message(&input));
        transcript.push(stored_user_message);
        let payload = MessageRequest {
            model: AnthropicModel::Haiku,
            max_tokens: MAX_TOKENS,
            messages: transcript.iter().map(MessageContent::from).collect(),
        };
        let assistant_message = send_message(payload)?;
        match assistant_message.stop_reason {
            MessageStopReason::EndTurn => {
                let stored_assistant_message = StoredMessage::from(&assistant_message);
                print_chat(&stored_assistant_message);
                insert(&session_path, transcript.last().expect("user turn"))?;
                insert(&session_path, &stored_assistant_message)?;
            },
            MessageStopReason::MaxTokens => {
                println!("Session reached max tokens limit. Start a new one.");
            },
            MessageStopReason::StopSequence => {
                println!(
                    "Stop Sequence triggered. Don't know how you reached that. We haven't implemented stop sequences yet."
                );
            },
            _ => {
                todo!()
            }
        }
    }
}
