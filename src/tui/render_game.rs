use super::app::{App, Cursor, Screen};
use crate::game::card::Card;
use crate::game::game_state::GameState;
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Flex, Layout, Rect},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, Paragraph},
};
use tui_big_text::{BigText, PixelSize};

pub fn render_game(frame: &mut Frame, app: &App) {
    let Some(state) = &app.game_state else { return };
    let (cursor, selection) = match &app.screen {
        Screen::Game { cursor, selection } => (cursor.as_ref(), selection),
        _ => (None, &vec![]),
    };

    let area = frame.area();
    let main_layout = Layout::vertical([
        Constraint::Length(7),
        Constraint::Fill(1),
        Constraint::Length(7),
    ])
    .split(area);

    let play_area_layout = Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Length(60),
        Constraint::Fill(1),
    ])
    .split(main_layout[1]);

    render_cpu_info(frame, state, main_layout[0]);
    render_table(frame, state, play_area_layout[1], cursor, selection);
    render_deck_trump(frame, state, play_area_layout[2]);
    render_deck_card(frame, state, play_area_layout[2]);
    render_hand(frame, state, main_layout[2], cursor, selection);
}

fn render_cpu_info(frame: &mut Frame, state: &GameState, area: Rect) {
    let cpus: Vec<_> = state
        .players
        .iter()
        .enumerate()
        .filter(|(idx, _)| *idx != 0)
        .collect();

    if cpus.is_empty() {
        return;
    }

    let cpu_cols = Layout::horizontal(vec![Constraint::Fill(1); cpus.len()])
        .horizontal_margin(1)
        .split(area);

    for (idx, (player_idx, player)) in cpus.into_iter().enumerate() {
        let col_area = cpu_cols[idx];
        let card_count = player.hand.len();

        let theme_color = match card_count {
            0..=2 => Color::Red,
            3..=5 => Color::Yellow,
            _ => Color::Green,
        };

        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme_color))
            .title(
                Line::from(format!(" CPU {} ", player_idx))
                    .centered()
                    .bold(),
            );

        let inner = block.inner(col_area);
        let count_str = card_count.to_string();
        let big_area = Layout::horizontal([
            Constraint::Fill(1),
            Constraint::Length((count_str.len() * 8) as u16),
            Constraint::Fill(1),
        ])
        .split(inner)[1];

        let big_count = BigText::builder()
            .pixel_size(PixelSize::HalfHeight)
            .style(Style::default().fg(theme_color).bold())
            .lines(vec![count_str.into()])
            .build();

        frame.render_widget(block, col_area); // Draw the container
        frame.render_widget(big_count, big_area); // Draw the number inside
    }
}

fn render_deck_card(frame: &mut Frame, state: &GameState, area: Rect) {
    if state.deck.len() < 2 {
        return;
    }

    let horizontal_area = Layout::horizontal([Constraint::Length(10)])
        .flex(Flex::Start)
        .split(area)[0];

    let card_area = Layout::vertical([Constraint::Length(7)])
        .flex(Flex::Center)
        .split(horizontal_area)[0];

    frame.render_widget(Clear, card_area);

    let deck_widget = Paragraph::new(vec![
        Line::from(""),
        Line::from(""),
        Line::from(state.deck.len().to_string())
            .alignment(Alignment::Center)
            .bold(),
        Line::from(""),
        Line::from(""),
    ])
    .block(Block::bordered().border_type(BorderType::Rounded));

    frame.render_widget(deck_widget, card_area);
}

fn render_deck_trump(frame: &mut Frame, state: &GameState, area: Rect) {
    let horizontal_area = Layout::horizontal([Constraint::Length(16)])
        .flex(Flex::Start)
        .split(area)[0];

    let card_area = Layout::vertical([Constraint::Length(5)])
        .flex(Flex::Center)
        .split(horizontal_area)[0];

    frame.render_widget(Clear, card_area);

    let deck_widget = if let Some(card) = state.deck.cards.first() {
        let suit_color = if card.suit.is_red() {
            Color::Red
        } else {
            Color::White
        };

        Paragraph::new(vec![
            Line::from(format!("{} {}", card.rank.symbol(), card.suit.symbol()))
                .alignment(Alignment::Right)
                .style(Style::default().fg(suit_color)),
            Line::from(""),
            Line::from(""),
        ])
    } else {
        let suit_color = if state.trump_suit.is_red() {
            Color::Red
        } else {
            Color::White
        };

        Paragraph::new(vec![
            Line::from(vec![
                Span::styled("Trump: ", Style::default().add_modifier(Modifier::BOLD)),
                Span::styled(state.trump_suit.symbol(), Style::default().fg(suit_color)),
            ])
            .alignment(Alignment::Right),
            Line::from(""),
            Line::from(""),
        ])
    }
    .block(Block::bordered().border_type(BorderType::Rounded));

    frame.render_widget(deck_widget, card_area);
}

fn render_table(
    frame: &mut Frame,
    state: &GameState,
    area: Rect,
    cursor: Option<&Cursor>,
    selection: &[(usize, Option<usize>)],
) {
    let slots = Layout::horizontal(vec![Constraint::Length(10); 6])
        .flex(Flex::Center)
        .split(area);

    for i in 0..6 {
        let slot_area = Layout::vertical([Constraint::Length(7)])
            .flex(Flex::Center)
            .split(slots[i])[0];

        if let Some((attack_card, defender_card)) = state.table.get(i) {
            render_single_card(frame, slot_area, attack_card, Color::Reset);

            if let Some(def_card) = defender_card {
                let mut def_area = slot_area;
                def_area.y = def_area.y.saturating_add(3);
                render_single_card(frame, def_area, def_card, Color::Reset);
            }
        } else {
            render_empty_slot(frame, slot_area, false);
        }

        for (sel_idx, (hand_idx, table_idx)) in selection.iter().enumerate() {
            if *table_idx == Some(i) {
                let mut card_area = slot_area;
                let is_last = sel_idx == selection.len() - 1;

                let is_occupied = state.table.get(i).is_some();

                if is_last && cursor.is_none() {
                    card_area.y = card_area.y.saturating_sub(3);
                } else if is_occupied {
                    card_area.y = card_area.y.saturating_add(3);
                }

                if let Some(card) = state.players[0].hand.get(*hand_idx) {
                    let is_hovered =
                        cursor.map_or(false, |c| !c.in_hand && Some(c.index) == *table_idx);

                    let border_color = if is_hovered { Color::Red } else { Color::Green };
                    render_single_card(frame, card_area, card, border_color);
                }
            }
        }
    }
}

fn render_hand(
    frame: &mut Frame,
    state: &GameState,
    area: Rect,
    cursor: Option<&Cursor>,
    selection: &[(usize, Option<usize>)],
) {
    let hand = &state.players[0].hand;
    let cards = Layout::horizontal(vec![Constraint::Length(10); hand.len()])
        .flex(Flex::Center)
        .split(area);

    for (i, card) in hand.iter().enumerate() {
        let card_area = cards[i];
        let is_hovered = cursor.map_or(false, |c| c.in_hand && c.index == i);

        let selection_info = selection
            .iter()
            .enumerate()
            .find(|(_, (h_idx, _))| *h_idx == i);

        match selection_info {
            Some((idx_in_selection, (_, table_idx))) => {
                if table_idx.is_some() {
                    render_empty_slot(frame, card_area, is_hovered);
                } else {
                    let mut elevated_area = card_area;
                    let is_last = idx_in_selection == selection.len() - 1;
                    if is_last {
                        elevated_area.y = elevated_area.y.saturating_sub(2);
                    }
                    render_single_card(frame, elevated_area, card, Color::Green);
                }
            }
            None => {
                let border_color = if is_hovered {
                    Color::Green
                } else {
                    Color::Reset
                };
                render_single_card(frame, card_area, card, border_color);
            }
        }
    }
}

fn render_single_card(frame: &mut Frame, area: Rect, card: &Card, border_color: Color) {
    frame.render_widget(Clear, area);

    let suit_color = if card.suit.is_red() {
        Color::Red
    } else {
        Color::White
    };

    let border_style = Style::default().fg(border_color);

    let suit_symbol = card.suit.symbol();
    let rank_symbol = card.rank.symbol();

    let card_widget = Paragraph::new(vec![
        Line::from(format!("{:<2}", rank_symbol))
            .alignment(Alignment::Left)
            .style(Style::default().fg(suit_color)),
        Line::from(format!("{:<2}", suit_symbol))
            .alignment(Alignment::Left)
            .style(Style::default().fg(suit_color)),
        Line::from(""),
        Line::from(format!("{:>2}", suit_symbol))
            .alignment(Alignment::Right)
            .style(Style::default().fg(suit_color)),
        Line::from(format!("{:>2}", rank_symbol))
            .alignment(Alignment::Right)
            .style(Style::default().fg(suit_color)),
    ])
    .block(
        Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(border_style),
    );

    frame.render_widget(card_widget, area);
}

fn render_empty_slot(frame: &mut Frame, area: Rect, is_hovered: bool) {
    let style = if is_hovered {
        Style::new().fg(Color::Green)
    } else {
        Style::new().fg(Color::DarkGray)
    };
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .style(style);
    frame.render_widget(block, area);
}
