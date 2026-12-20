use std::{io, process::Command, time::Duration};

use crossterm::{
    event::{self, Event, KeyCode}, execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Gauge, Paragraph, Wrap},
    Terminal,
};

const INK: Color = Color::Rgb(222, 229, 226);
const MUTED: Color = Color::Rgb(126, 143, 138);
const PANEL: Color = Color::Rgb(19, 28, 28);
const EDGE: Color = Color::Rgb(43, 64, 61);
const MINT: Color = Color::Rgb(137, 225, 194);
const BLUE: Color = Color::Rgb(143, 190, 255);
const GOLD: Color = Color::Rgb(244, 202, 112);
const CORAL: Color = Color::Rgb(255, 139, 129);

fn command(program: &str, args: &[&str]) -> String {
    Command::new(program).args(args).output().ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| format!("{} is not connected", program))
}

fn status(name: &str) -> String {
    std::env::var(format!("LFAT_{}_STATUS", name.to_uppercase())).unwrap_or_else(|_| "not configured".into())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout))?;
    loop {
        terminal.draw(draw)?;
        if event::poll(Duration::from_secs(5))? {
            if let Event::Key(key) = event::read()? {
                if matches!(key.code, KeyCode::Char('q') | KeyCode::Esc) { break; }
            }
        }
    }
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}

fn draw(frame: &mut ratatui::Frame) {
    let root = Block::default().style(Style::default().bg(Color::Rgb(10, 16, 16)).fg(INK));
    frame.render_widget(root, frame.area());
    let outer = Layout::default().direction(Direction::Vertical)
        .margin(1).constraints([Constraint::Length(5), Constraint::Min(12), Constraint::Length(2)]).split(frame.area());

    let header = Layout::default().direction(Direction::Horizontal)
        .constraints([Constraint::Length(18), Constraint::Min(20), Constraint::Length(28)]).split(outer[0]);
    frame.render_widget(Paragraph::new(Text::from(vec![
        Line::from(Span::styled("LFAT", Style::default().fg(MINT).add_modifier(Modifier::BOLD))),
        Line::from(Span::styled("your day,\nin one place", Style::default().fg(INK))),
    ])).style(Style::default().bg(Color::Rgb(10, 16, 16))), header[0]);
    frame.render_widget(Paragraph::new(Text::from(vec![
        Line::from(Span::styled("SATURDAY · 20 DECEMBER 2026", Style::default().fg(MUTED).add_modifier(Modifier::BOLD))),
        Line::from(Span::styled("good morning, Tiago", Style::default().fg(INK).add_modifier(Modifier::BOLD))),
    ])).alignment(Alignment::Center).style(Style::default().bg(Color::Rgb(10, 16, 16))), header[1]);
    frame.render_widget(Paragraph::new(Text::from(vec![
        Line::from(Span::styled("●  ALL SYSTEMS QUIET", Style::default().fg(MINT).add_modifier(Modifier::BOLD))),
        Line::from(Span::styled("last refresh  just now", Style::default().fg(MUTED))),
    ])).alignment(Alignment::Right), header[2]);

    let columns = Layout::default().direction(Direction::Horizontal).constraints([Constraint::Percentage(58), Constraint::Percentage(42)]).split(outer[1]);
    let left = Layout::default().direction(Direction::Vertical).constraints([Constraint::Percentage(58), Constraint::Percentage(42)]).split(columns[0]);
    let right = Layout::default().direction(Direction::Vertical).constraints([Constraint::Percentage(52), Constraint::Percentage(48)]).split(columns[1]);

    frame.render_widget(card("TODAY'S RHYTHM", MINT, calendar()), left[0]);
    frame.render_widget(card("OPEN LOOPS", GOLD, tasks()), left[1]);
    frame.render_widget(card("SIGNALS", BLUE, signals()), right[0]);
    frame.render_widget(card("AT A GLANCE", CORAL, system()), right[1]);
    frame.render_widget(Paragraph::new(Line::from(vec![
        Span::styled(" r ", Style::default().fg(Color::Black).bg(MINT).add_modifier(Modifier::BOLD)),
        Span::styled(" refresh    ", Style::default().fg(INK)),
        Span::styled("q", Style::default().fg(MINT).add_modifier(Modifier::BOLD)),
        Span::styled(" quit", Style::default().fg(INK)),
        Span::styled("                                      lfat · personal dashboard", Style::default().fg(MUTED)),
    ])).style(Style::default().bg(Color::Rgb(10, 16, 16))), outer[2]);
}

fn card<'a>(title: &'a str, accent: Color, body: Paragraph<'a>) -> Paragraph<'a> {
    body.block(Block::default().title(Span::styled(format!("  {}  ", title), Style::default().fg(accent).add_modifier(Modifier::BOLD)))
        .borders(Borders::ALL).border_style(Style::default().fg(EDGE)).style(Style::default().bg(PANEL).fg(INK)).wrap(Wrap { trim: false })
}

fn calendar() -> Paragraph<'static> {
    let data = command("khal", &["list", "today", "tomorrow"]);
    let body = if data.contains("not connected") { "No calendar connected yet.\n\nSet up khal + vdirsyncer and your day will appear here.".into() } else { data };
    Paragraph::new(body)
}

fn tasks() -> Paragraph<'static> {
    let data = command("task", &["status:pending", "export"]);
    let body = if data.contains("not connected") { "A clear desk starts here.\n\nConnect Taskwarrior to see today's open loops.".into() } else { data };
    Paragraph::new(body)
}

fn signals() -> Paragraph<'static> {
    let btc = command("sh", &["-c", "curl -fsSL --max-time 3 'https://api.coinbase.com/v2/prices/BTC-USD/spot' | sed -n 's/.*amount\":\"\\([^\"]*\\).*/$\\1/p' || echo unavailable"]);
    Paragraph::new(Text::from(vec![
        Line::from(vec![Span::styled("BTC / USD   ", Style::default().fg(MUTED)), Span::styled(format!("{}", btc), Style::default().fg(GOLD).add_modifier(Modifier::BOLD))]),
        Line::from(""),
        Line::from(vec![Span::styled("X           ", Style::default().fg(MUTED)), Span::styled(status("x"), Style::default().fg(INK))]),
        Line::from(vec![Span::styled("Instagram   ", Style::default().fg(MUTED)), Span::styled(status("instagram"), Style::default().fg(INK))]),
        Line::from(vec![Span::styled("YouTube     ", Style::default().fg(MUTED)), Span::styled(status("youtube"), Style::default().fg(INK))]),
    ]))
}

fn system() -> Paragraph<'static> {
    let uptime = command("uptime", &["-p"]);
    Paragraph::new(Text::from(vec![
        Line::from(vec![Span::styled("machine     ", Style::default().fg(MUTED)), Span::styled(uptime, Style::default().fg(INK))]),
        Line::from(""),
        Line::from(vec![Span::styled("btop        ", Style::default().fg(MUTED)), Span::styled(command("btop", &["--version"]), Style::default().fg(INK))]),
        Line::from(""),
        Line::from(Span::styled("The useful stuff, without the noise.", Style::default().fg(MINT).add_modifier(Modifier::ITALIC))),
    ]))
}
