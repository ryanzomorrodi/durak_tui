use crate::game::{card::Card, game_state::GameState};
use std::{collections::HashSet, usize};

pub struct BasicAI;

impl BasicAI {
    pub fn get_move(game: &GameState) -> Vec<(usize, Option<usize>)> {
        let hand = &game.players[game.current_player].hand;
        let table_contains_attack = game.table.iter().any(|(_, defender)| defender.is_none());
        let is_first_card = game.table.is_empty();

        if is_first_card {
            return vec![(0, None)];
        }

        if table_contains_attack {
            let mut moves = Vec::new();
            let mut used_indices = HashSet::new();

            let mut undefended: Vec<(usize, &Card)> = game
                .table
                .iter()
                .enumerate()
                .filter(|(_, (_, defender))| defender.is_none())
                .map(|(i, (attacker, _))| (i, attacker))
                .collect();
            undefended.sort_by(|(_, a), (_, b)| a.cmp(b, game.trump_suit));

            for (table_idx, atk_card) in undefended {
                let best_match = hand
                    .iter()
                    .enumerate()
                    .filter(|(hand_idx, card)| {
                        !used_indices.contains(hand_idx) && card.can_beat(atk_card, game.trump_suit)
                    })
                    .min_by(|(_, a), (_, b)| a.cmp(b, game.trump_suit));

                if let Some((hand_idx, _)) = best_match {
                    moves.push((hand_idx, Some(table_idx)));
                    used_indices.insert(hand_idx);
                } else {
                    return vec![];
                }
            }
            return moves;
        } else {
            let mut table_ranks = HashSet::new();
            for (attacker, defender) in &game.table {
                table_ranks.insert(attacker.rank);
                if let Some(def) = defender {
                    table_ranks.insert(def.rank);
                }
            }

            let best_attack = hand
                .iter()
                .enumerate()
                .filter(|(_, card)| table_ranks.contains(&card.rank))
                .min_by(|(_, a), (_, b)| a.cmp(b, game.trump_suit));

            if let Some((hand_idx, _)) = best_attack {
                return vec![(hand_idx, None)];
            }

            return vec![];
        }
    }
}
