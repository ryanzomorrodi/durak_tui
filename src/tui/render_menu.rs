use super::app::{App, MenuSelection};
use crate::tui::app::Screen;
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout},
    style::{Color, Style, Stylize},
};
use tui_big_text::{BigText, PixelSize};

pub fn render_menu(frame: &mut Frame, app: &App) {
    let main_layout = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(8),
        Constraint::Length(2),
        Constraint::Length(8),
        Constraint::Length(3),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .split(frame.area());

    let (player_color, transfer_color) = match app.screen {
        Screen::Menu(MenuSelection::PlayerCount) => (Color::Green, Color::White),
        Screen::Menu(MenuSelection::Transfers) => (Color::White, Color::Green),
        _ => (Color::White, Color::White),
    };

    let title = BigText::builder()
        .pixel_size(PixelSize::Full)
        .style(Style::default().fg(Color::Red).bold())
        .centered()
        .lines(vec!["DURAK".into()])
        .build();

    let left_arrow = if app.player_count > 2 { "<" } else { " " };
    let right_arrow = if app.player_count < 6 { ">" } else { " " };

    let selector = BigText::builder()
        .pixel_size(PixelSize::Full)
        .style(Style::default().fg(player_color))
        .centered()
        .lines(vec![
            format!("{} {} {}", left_arrow, app.player_count, right_arrow).into(),
        ])
        .build();

    let label = ratatui::widgets::Paragraph::new("CHOOSE NUMBER OF PLAYERS")
        .alignment(Alignment::Center)
        .style(Style::default().fg(player_color).bold());

    let transfer_status = if app.transferable { "ON" } else { "OFF" };

    let transfer_toggle =
        ratatui::widgets::Paragraph::new(format!("TRANSFERS: {:<3}", transfer_status))
            .alignment(Alignment::Center)
            .style(Style::default().fg(transfer_color).bold());

    let footer =
        ratatui::widgets::Paragraph::new("↑/↓ to navigate • ←/→ to change • 'Enter' to start")
            .alignment(Alignment::Center)
            .dark_gray();

    frame.render_widget(title, main_layout[1]);
    frame.render_widget(label, main_layout[2]);
    frame.render_widget(selector, main_layout[3]);
    frame.render_widget(transfer_toggle, main_layout[4]);
    frame.render_widget(footer, main_layout[6]);
}
