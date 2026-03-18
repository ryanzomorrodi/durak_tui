mod game;
mod tui;

use ratatui::Frame;
use tui::{
    app::{App, Screen},
    render_end::render_end,
    render_game::render_game,
    render_menu::render_menu,
};

fn main() -> std::io::Result<()> {
    let mut terminal = ratatui::init();
    let mut app = App::new();

    while !app.should_quit {
        terminal.draw(|f| ui(f, &app))?;
        app.update()?;
    }

    ratatui::restore();
    Ok(())
}

fn ui(frame: &mut Frame, app: &App) {
    match app.screen {
        Screen::Menu(_) => render_menu(frame, app),
        Screen::Game {
            cursor: _,
            selection: _,
        } => render_game(frame, app),
        Screen::GameOver { position: _ } => render_end(frame, app),
    }
}
