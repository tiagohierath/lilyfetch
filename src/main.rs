use std::{io, process::Command, time::Duration};
use crossterm::{event::{self, Event, KeyCode}, execute, terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen}};
use ratatui::{backend::CrosstermBackend, layout::{Constraint, Direction, Layout}, style::{Color, Style}, text::{Line, Span}, widgets::{Block, Borders, Paragraph, Wrap}, Terminal};

fn command(program: &str, args: &[&str]) -> String { Command::new(program).args(args).output().ok().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).filter(|s| !s.is_empty()).unwrap_or_else(|| format!("{} unavailable", program)) }
fn status(name: &str) -> String { std::env::var(format!("LFAT_{}_STATUS", name.to_uppercase())).unwrap_or_else(|_| "not configured".into()) }
fn panel(title: &str, body: String) -> Paragraph<'static> { Paragraph::new(body).block(Block::default().title(format!(" {} ", title)).borders(Borders::ALL)).wrap(Wrap { trim: false }) }
fn draw(frame: &mut ratatui::Frame) {
    let chunks = Layout::default().direction(Direction::Vertical).constraints([Constraint::Length(3), Constraint::Min(10), Constraint::Length(1)]).split(frame.area());
    frame.render_widget(Paragraph::new(Line::from(vec![Span::styled(" lfat ", Style::default().fg(Color::Black).bg(Color::LightCyan)), Span::raw(" today")])).block(Block::default().borders(Borders::BOTTOM)), chunks[0]);
    let cols = Layout::default().direction(Direction::Horizontal).constraints([Constraint::Percentage(50), Constraint::Percentage(50)]).split(chunks[1]);
    let left = Layout::default().direction(Direction::Vertical).constraints([Constraint::Percentage(52), Constraint::Percentage(48)]).split(cols[0]);
    let right = Layout::default().direction(Direction::Vertical).constraints([Constraint::Percentage(52), Constraint::Percentage(48)]).split(cols[1]);
    frame.render_widget(panel("CALENDAR", command("khal", &["list", "today", "tomorrow"])), left[0]);
    frame.render_widget(panel("TASKS", command("task", &["+today", "list"])), left[1]);
    frame.render_widget(panel("STATUS", format!("BTC  {}\nX       {}\nInstagram {}\nYouTube {}", command("sh", &["-c", "curl -fsSL --max-time 3 'https://api.coinbase.com/v2/prices/BTC-USD/spot' | sed -n 's/.*amount\":\"\\([^\"]*\\).*/$\\1/p' || echo unavailable"]), status("x"), status("instagram"), status("youtube"))), right[0]);
    frame.render_widget(panel("SYSTEM", command("btop", &["--version"])), right[1]);
    frame.render_widget(Paragraph::new(" r refresh   q quit   adapters: khal · taskwarrior · btop · curl"), chunks[2]);
}
fn main() -> Result<(), Box<dyn std::error::Error>> { enable_raw_mode()?; let mut out = io::stdout(); execute!(out, EnterAlternateScreen)?; let mut terminal = Terminal::new(CrosstermBackend::new(out))?; loop { terminal.draw(draw)?; if event::poll(Duration::from_secs(5))? { if let Event::Key(k) = event::read()? { if matches!(k.code, KeyCode::Char('q') | KeyCode::Esc) { break; } } } } disable_raw_mode()?; execute!(terminal.backend_mut(), LeaveAlternateScreen)?; terminal.show_cursor()?; Ok(()) }
