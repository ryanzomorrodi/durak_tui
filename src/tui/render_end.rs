use super::app::{App, Screen};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout},
    style::{Color, Style, Stylize},
};
use tui_big_text::{BigText, PixelSize};

pub fn render_end(frame: &mut Frame, app: &App) {
    let position = match app.screen {
        Screen::GameOver { position } => position,
        _ => 0,
    };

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

    let is_durak = position == app.player_count;
    let theme_color = if is_durak { Color::Red } else { Color::Green };

    let title = BigText::builder()
        .pixel_size(PixelSize::Full)
        .style(Style::default().fg(theme_color).bold())
        .centered()
        .lines(vec!["THE END".into()])
        .build();

    let rank_text = if is_durak {
        "FOOL".into()
    } else {
        format!("#{}", position).into()
    };

    let status_display = BigText::builder()
        .pixel_size(PixelSize::Full)
        .style(Style::default().fg(theme_color))
        .centered()
        .lines(vec![rank_text])
        .build();

    let label = ratatui::widgets::Paragraph::new("YOUR FINAL STATUS")
        .alignment(Alignment::Center)
        .style(Style::default().fg(theme_color).bold());

    let description = if is_durak {
        "You were the last one left with cards!"
    } else {
        "You successfully avoided being the fool."
    };

    let desc_widget = ratatui::widgets::Paragraph::new(description)
        .alignment(Alignment::Center)
        .white()
        .bold();

    let footer = ratatui::widgets::Paragraph::new("'enter' to restart • 'esc' to quit")
        .alignment(Alignment::Center)
        .dark_gray();

    frame.render_widget(title, main_layout[1]);
    frame.render_widget(label, main_layout[2]);
    frame.render_widget(status_display, main_layout[3]);
    frame.render_widget(desc_widget, main_layout[4]);
    frame.render_widget(footer, main_layout[6]);
}
