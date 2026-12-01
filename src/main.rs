mod jsonl;
mod messages;
mod structs;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use jsonl::insert;
use messages::{send_message, user_message};
use ratatui::{
    DefaultTerminal, Frame,
    buffer::Buffer,
    layout::Rect,
    style::Stylize,
    symbols::border,
    text::{Line, Text},
    widgets::{Block, Paragraph, Widget},
};
use std::error::Error;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use structs::{AnthropicModel, MessageContent, MessageRequest, MessageStopReason, StoredMessage};
use time::{OffsetDateTime, macros::format_description};
use color_eyre::{
    eyre::{bail, WrapErr},
    Result,
};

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

fn app(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    loop {
        terminal.draw(render)?;
        if crossterm::event::read()?.is_key_press() {
            break Ok(());
        }
    }
}

#[derive(Debug, Default)]
pub struct App {
    counter: u8,
    exit: bool,
}

impl App {
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events().wrap_err("handle events failed")?;
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    fn handle_events(&mut self) -> Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => self
                .handle_key_event(key_event)
                .wrap_err_with(|| format!("handling key event failed:\n {key_event:#?}")),
            _ => Ok(())
        };
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) -> Result<()> {
        match key_event.code {
            KeyCode::Char('q') => self.exit(),
            KeyCode::Left => self.decrement_counter()?,
            KeyCode::Right => self.increment_counter()?,
            _ => {}
        }
    }

    fn exit(&mut self) {
        self.exit = true;
    }

    fn increment_counter(&mut self) {
        self.counter += 1;
        if self.counter > 2 {
            bail!("counter overflow");
        }
    }

    fn decrement_counter(&mut self) {
        self.counter -= 1;
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let title = Line::from(" Counter App Tutorial ".bold());
        let instructions = Line::from(vec![
            " Decrement ".into(),
            "<Left>".blue().bold(),
            " Increment ".into(),
            "<Right>".blue().bold(),
            " Quit ".into(),
            "<Q> ".blue().bold(),
        ]);
        let block = Block::bordered()
            .title(title.centered())
            .title_bottom(instructions.centered())
            .border_set(border::THICK);
        let counter_text = Text::from(vec![Line::from(vec![
            "Value: ".into(),
            self.counter.to_string().yellow(),
        ])]);
        Paragraph::new(counter_text).centered().block(block).render(area, buf)
    }
}

fn render(frame: &mut Frame) {
    frame.render_widget("hello world", frame.area())
}

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let mut terminal = ratatui::init();
    let app_result = App::default().run(&mut terminal);
    ratatui::restore();
    app_result
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::style::Style;

    #[test]
    fn render() {
        let app = App::default();
        let mut buf = Buffer::empty(Rect::new(0, 0, 50, 4));

        app.render(buf.area, &mut buf);
        let mut expected = Buffer::with_lines(vec![
            "┏━━━━━━━━━━━━━ Counter App Tutorial ━━━━━━━━━━━━━┓",
            "┃                    Value: 0                    ┃",
            "┃                                                ┃",
            "┗━ Decrement <Left> Increment <Right> Quit <Q> ━━┛",
        ]);
        let title_style = Style::new().bold();
        let counter_style = Style::new().yellow();
        let key_style = Style::new().blue().bold();

        expected.set_style(Rect::new(14, 0, 22, 1), title_style);
        expected.set_style(Rect::new(28, 1, 1, 1), counter_style);
        expected.set_style(Rect::new(13, 3, 6, 1), key_style);
        expected.set_style(Rect::new(30, 3, 7, 1), key_style);
        expected.set_style(Rect::new(43, 3, 4, 1), key_style);

        assert_eq!(buf, expected);
    }

    #[test]
    fn handle_key_event() {
        let mut app = App::default();
        app.handle_key_event(KeyCode::Right.into());
        assert_eq!(app.counter, 1);
        app.handle_key_event(KeyCode::Left.into());
        assert_eq!(app.counter, 0);
        let mut app = App::default();
        app.handle_key_event(KeyCode::Char('q').into());
        assert!(app.exit);
    }
}


fn oldmain() -> Result<(), Box<dyn Error>> {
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
            }
            MessageStopReason::MaxTokens => {
                println!("Session reached max tokens limit. Start a new one.");
            }
            MessageStopReason::StopSequence => {
                println!(
                    "Stop Sequence triggered. Don't know how you reached that. We haven't implemented stop sequences yet."
                );
            }
            _ => {
                todo!()
            }
        }
    }
}
