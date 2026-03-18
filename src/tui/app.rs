use std::usize;

use crate::game::{ai::BasicAI, game_state::GameState};
use crossterm::event::{self, Event, KeyCode};

pub enum MenuSelection {
    PlayerCount,
    Transfers,
}

pub struct Cursor {
    pub index: usize,
    pub in_hand: bool,
}

pub enum Screen {
    Menu(MenuSelection),
    Game {
        cursor: Option<Cursor>,
        selection: Vec<(usize, Option<usize>)>,
    },
    GameOver {
        position: usize,
    },
}

pub struct App {
    pub screen: Screen,
    pub player_count: usize,
    pub transferable: bool,
    pub should_quit: bool,
    pub game_state: Option<GameState>,
}

impl App {
    pub fn new() -> Self {
        Self {
            screen: Screen::Menu(MenuSelection::PlayerCount),
            player_count: 2,
            transferable: true,
            should_quit: false,
            game_state: None,
        }
    }

    pub fn update(&mut self) -> std::io::Result<()> {
        if event::poll(std::time::Duration::from_millis(16))? {
            if let Event::Key(key) = event::read()? {
                match &mut self.screen {
                    Screen::GameOver { position: _ } => match key.code {
                        KeyCode::Enter => {
                            let new_game = GameState::new(self.player_count, self.transferable);
                            self.game_state = Some(new_game);
                            self.screen = Screen::Game {
                                cursor: Some(Cursor {
                                    index: 0,
                                    in_hand: true,
                                }),
                                selection: vec![],
                            };
                        }
                        KeyCode::Esc => self.should_quit = true,
                        _ => {}
                    },
                    Screen::Menu(selection) => match key.code {
                        KeyCode::Enter => {
                            let new_game = GameState::new(self.player_count, self.transferable);
                            self.game_state = Some(new_game);
                            self.screen = Screen::Game {
                                cursor: Some(Cursor {
                                    index: 0,
                                    in_hand: true,
                                }),
                                selection: vec![],
                            };
                        }
                        KeyCode::Esc => self.should_quit = true,
                        KeyCode::Up | KeyCode::Char('k') => {
                            self.screen = Screen::Menu(MenuSelection::PlayerCount);
                        }
                        KeyCode::Down | KeyCode::Char('j') => {
                            self.screen = Screen::Menu(MenuSelection::Transfers);
                        }
                        KeyCode::Left | KeyCode::Char('h') => match selection {
                            MenuSelection::PlayerCount => {
                                if self.player_count > 2 {
                                    self.player_count -= 1
                                }
                            }
                            MenuSelection::Transfers => self.transferable = !self.transferable,
                        },
                        KeyCode::Right | KeyCode::Char('l') => match selection {
                            MenuSelection::PlayerCount => {
                                if self.player_count < 6 {
                                    self.player_count += 1
                                }
                            }
                            MenuSelection::Transfers => self.transferable = !self.transferable,
                        },
                        _ => {}
                    },
                    Screen::Game { cursor, selection } => match key.code {
                        KeyCode::Esc => self.screen = Screen::Menu(MenuSelection::PlayerCount),
                        KeyCode::Left | KeyCode::Char('h') => {
                            if let Some(c) = cursor {
                                if c.in_hand && c.index > 0 {
                                    let next_available = (0..c.index).rev().find(|&i| {
                                        !selection.iter().any(|(hand_idx, _)| *hand_idx == i)
                                    });

                                    if let Some(target_idx) = next_available {
                                        c.index = target_idx;
                                    }
                                } else if !c.in_hand && c.index > 0 {
                                    c.index -= 1;
                                }
                            }
                        }
                        KeyCode::Right | KeyCode::Char('l') => {
                            if let Some(c) = cursor {
                                if c.in_hand {
                                    let game = self.game_state.as_ref().unwrap();
                                    let hand_len = game.players[0].hand.len();

                                    let next_available = ((c.index + 1)..hand_len).find(|&i| {
                                        !selection.iter().any(|(hand_idx, _)| *hand_idx == i)
                                    });

                                    if let Some(target_idx) = next_available {
                                        c.index = target_idx;
                                    }
                                } else if !c.in_hand && c.index < 5 {
                                    c.index += 1;
                                }
                            }
                        }
                        KeyCode::Up | KeyCode::Char('k') => {
                            if let Some(c) = cursor {
                                let min_selection_idx = selection
                                    .iter()
                                    .filter_map(|(_, table_idx)| *table_idx)
                                    .min();

                                if let Some(target_idx) = min_selection_idx {
                                    c.in_hand = false;
                                    c.index = target_idx;
                                }
                            } else {
                                let game = self.game_state.as_ref().unwrap();

                                let mut plays = if let Some((_, rest)) = selection.split_last() {
                                    rest.iter()
                                        .map(|(hand_idx, table_idx_opt)| {
                                            let t_idx = table_idx_opt.unwrap();
                                            if game.table.get(t_idx).is_some() {
                                                (*hand_idx, Some(t_idx))
                                            } else {
                                                (*hand_idx, None)
                                            }
                                        })
                                        .collect()
                                } else {
                                    vec![]
                                };

                                let taken_indices: Vec<usize> = selection
                                    .iter()
                                    .filter_map(|(_, table_idx_opt)| *table_idx_opt)
                                    .collect();

                                let first_empty_idx = (0..6).find(|&i| {
                                    game.table.get(i).is_none() && !taken_indices.contains(&i)
                                });

                                let last_item = selection.last_mut().unwrap();
                                let card_to_play_idx = last_item.0;
                                if let Some(target_idx) = first_empty_idx {
                                    plays.push((card_to_play_idx, None));
                                    if game.can_play(&plays).is_ok() {
                                        last_item.1 = Some(target_idx);
                                        return Ok(());
                                    }
                                    plays.pop();
                                }

                                for (i, _) in game.table.iter().enumerate() {
                                    plays.push((card_to_play_idx, Some(i)));
                                    if game.can_play(&plays).is_ok() {
                                        last_item.1 = Some(i);
                                        return Ok(());
                                    }
                                    plays.pop();
                                }
                            }
                        }
                        KeyCode::Down | KeyCode::Char('j') => {
                            if let Some(c) = cursor {
                                c.in_hand = true;
                                let hand_len =
                                    self.game_state.as_ref().unwrap().players[0].hand.len();
                                c.index = c.index.min(hand_len.saturating_sub(1));
                            } else if let Some(last_sel) = selection.last_mut() {
                                last_sel.1 = None
                            }
                        }
                        KeyCode::Char(' ') => {
                            if let Some(c) = cursor.as_ref() {
                                if c.in_hand {
                                    selection.push((c.index, None));
                                    *cursor = None;
                                } else {
                                    let found_hand_idx = selection
                                        .iter()
                                        .find(|(_, t_idx)| t_idx.as_ref() == Some(&c.index))
                                        .map(|(h_idx, _)| *h_idx);

                                    selection.retain(|(_, t_idx)| t_idx.as_ref() != Some(&c.index));

                                    if let Some(h_idx) = found_hand_idx {
                                        *cursor = Some(Cursor {
                                            index: h_idx,
                                            in_hand: true,
                                        });
                                    }
                                }
                            } else if let Some(last_sel) = selection.last_mut() {
                                if last_sel.1.is_none() {
                                    selection.pop();
                                }

                                let hand_len =
                                    self.game_state.as_ref().unwrap().players[0].hand.len();
                                let first_available = (0..hand_len).find(|&i| {
                                    !selection.iter().any(|(hand_idx, _)| *hand_idx == i)
                                });

                                *cursor = Some(Cursor {
                                    index: first_available.unwrap_or(0),
                                    in_hand: true,
                                });
                            }
                        }
                        KeyCode::Enter => {
                            if cursor.is_some() {
                                let game = self.game_state.as_mut().unwrap();
                                let plays: Vec<_> = selection
                                    .iter()
                                    .map(|(hand_idx, table_idx_opt)| {
                                        let t_idx = table_idx_opt.unwrap();
                                        if game.table.get(t_idx).is_some() {
                                            (*hand_idx, Some(t_idx))
                                        } else {
                                            (*hand_idx, None)
                                        }
                                    })
                                    .collect();

                                let _ = game.play_cards(plays);
                                selection.clear();
                                *cursor = Some(Cursor {
                                    index: 0,
                                    in_hand: true,
                                });
                            }
                        }

                        _ => {}
                    },
                }
            }
        }

        if let Some(game) = &mut self.game_state {
            let finished_count = game.players.iter().filter(|p| p.hand.is_empty()).count();
            let user_finished = game.players[0].hand.is_empty();

            if (finished_count == game.players.len() - 1 || user_finished) && game.deck.len() == 0 {
                let players_left = game.players.iter().filter(|p| !p.hand.is_empty()).count();

                if players_left == 1 && !game.players[0].hand.is_empty() {
                    self.screen = Screen::GameOver {
                        position: game.players.len(),
                    };
                } else {
                    self.screen = Screen::GameOver {
                        position: finished_count,
                    };
                }
                return Ok(());
            }

            if game.current_player != 0 {
                let plays = BasicAI::get_move(&game);
                if let Err(e) = game.play_cards(plays.clone()) {
                    panic!("Bot Error: {:?}\nFull Game State: {:#?}", e, game);
                }
            }
        }

        Ok(())
    }
}
