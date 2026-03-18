use super::{
    card::{Card, Suit},
    deck::Deck,
    player::Player,
};
use std::{collections::HashSet, usize};

#[derive(Debug)]
pub struct GameState {
    pub players: Vec<Player>,
    pub deck: Deck,
    pub trump_suit: Suit,
    pub table: Vec<(Card, Option<Card>)>,
    pub discard: Vec<Card>,
    pub original_attacker: usize,
    pub last_attacker: usize,
    pub current_player: usize,
    pub transfer: bool,
}

impl GameState {
    pub fn new(n_players: usize, transfer: bool) -> Self {
        loop {
            let mut deck = Deck::new();
            let trump_suit = deck.cards.first().unwrap().suit;
            let players: Vec<Player> = (0..n_players)
                .map(|_| {
                    let mut player = Player::new();
                    deck.deal_to(&mut player, trump_suit);
                    player
                })
                .collect();

            let any_unbalanced_hands = players.iter().any(|p| p.has_unbalanced_hand());
            let no_one_has_trump = !players.iter().any(|p| p.has_suit(trump_suit));

            if any_unbalanced_hands || no_one_has_trump {
                continue;
            }

            let first_player_idx = players
                .iter()
                .enumerate()
                .filter_map(|(i, p)| {
                    p.hand
                        .iter()
                        .filter(|c| c.suit == trump_suit)
                        .map(|c| c.rank)
                        .min()
                        .map(|min_rank| (i, min_rank))
                })
                .min_by_key(|&(_, rank)| rank)
                .map(|(i, _)| i)
                .unwrap();

            return Self {
                players,
                deck,
                trump_suit,
                table: Vec::new(),
                discard: Vec::new(),
                original_attacker: first_player_idx,
                last_attacker: first_player_idx,
                current_player: first_player_idx,
                transfer,
            };
        }
    }

    pub fn play_cards(&mut self, plays: Vec<(usize, Option<usize>)>) -> Result<(), &'static str> {
        let play_type = self.can_play(&plays)?;
        let current_player = &mut self.players[self.current_player];

        match play_type {
            PlayType::Attack | PlayType::Transfer => {
                let mut hand_indices: Vec<usize> = plays.iter().map(|&(idx, _)| idx).collect();
                hand_indices.sort_unstable_by(|a, b| b.cmp(a));

                for idx in hand_indices {
                    let card = current_player.hand.remove(idx);
                    self.table.push((card, None));
                }
                self.last_attacker = self.current_player;
                self.current_player = self.next_defender()?;
            }
            PlayType::Defense => {
                let mut entries: Vec<(usize, usize)> =
                    plays.iter().map(|&(h, t)| (h, t.unwrap())).collect();
                entries.sort_unstable_by(|a, b| b.0.cmp(&a.0));

                for (hand_idx, table_idx) in entries {
                    let defense_card = current_player.hand.remove(hand_idx);
                    self.table[table_idx].1 = Some(defense_card);
                }

                if self.players[self.last_attacker].hand.is_empty()
                    || self.players[self.current_player].hand.is_empty()
                    || self.table.len() == 6
                {
                    self.discard.extend(
                        self.table
                            .drain(..)
                            .flat_map(|(atk, def)| std::iter::once(atk).chain(def)),
                    );
                    self.deal(self.current_player);
                    if self.players[self.current_player].hand.is_empty() {
                        self.current_player = self.next_defender()?;
                        self.original_attacker = self.current_player;
                        self.last_attacker = self.current_player;
                    } else {
                        self.original_attacker = self.current_player;
                        self.last_attacker = self.current_player;
                    }
                } else {
                    self.current_player = self.last_attacker;
                }
            }
            PlayType::Pass => {
                self.discard.extend(
                    self.table
                        .drain(..)
                        .flat_map(|(atk, def)| std::iter::once(atk).chain(def)),
                );
                let next_defender = self.next_defender()?;
                self.deal(next_defender);
                self.current_player = next_defender;
                self.original_attacker = self.current_player;
                self.last_attacker = self.current_player;
            }
            PlayType::Take => {
                self.players[self.current_player].hand.extend(
                    self.table
                        .drain(..)
                        .flat_map(|(atk, def)| std::iter::once(atk).chain(def)),
                );
                self.deal(self.current_player);
                self.current_player = self.next_defender()?;
                self.original_attacker = self.current_player;
                self.last_attacker = self.current_player;
            }
        }

        Ok(())
    }

    pub fn deal(&mut self, last_defender_idx: usize) {
        let n_players = self.players.len();

        for i in 0..n_players {
            let idx = (self.original_attacker + i) % n_players;

            if idx != last_defender_idx {
                self.deck.deal_to(&mut self.players[idx], self.trump_suit);
            }
        }
        self.deck
            .deal_to(&mut self.players[last_defender_idx], self.trump_suit);
    }

    pub fn can_play(&self, plays: &Vec<(usize, Option<usize>)>) -> Result<PlayType, &'static str> {
        let current_player = &self.players[self.current_player];
        let hand_len = current_player.hand.len();
        let mut play_indicies = HashSet::new();

        for &(card_idx, _) in plays {
            if card_idx >= hand_len {
                return Err("Hand index out of bounds.");
            }
            if !play_indicies.insert(card_idx) {
                return Err("Cannot play the same card twice.");
            }
        }

        let play_type = self.play_type(plays)?;
        match play_type {
            PlayType::Attack => {
                if self.table.len() + plays.len() > 6 {
                    return Err("Cannot place more than 6 cards on the table.");
                }

                let next_defender = self.next_defender()?;
                if plays.len() > self.players[next_defender].hand.len() {
                    return Err("Cannot place more than the defender has in their hand.");
                }

                if self.table.is_empty() {
                    let first_card_idx = plays[0].0;
                    let first_rank = current_player.hand[first_card_idx].rank;

                    if !plays
                        .iter()
                        .all(|&(idx, _)| current_player.hand[idx].rank == first_rank)
                    {
                        return Err("Initial attack must consist of cards of the same rank.");
                    }
                } else {
                    let mut valid_ranks = HashSet::new();
                    for (attacker, defender) in &self.table {
                        valid_ranks.insert(attacker.rank);
                        if let Some(def_card) = defender {
                            valid_ranks.insert(def_card.rank);
                        }
                    }

                    for &(hand_idx, _) in plays {
                        let card_rank = current_player.hand[hand_idx].rank;
                        if !valid_ranks.contains(&card_rank) {
                            return Err("Attack rank must match a card already on the table.");
                        }
                    }
                }
            }
            PlayType::Defense => {
                let current_player = &self.players[self.current_player];
                let mut seen_table = HashSet::new();

                let unbeaten_count = self.table.iter().filter(|(_, def)| def.is_none()).count();
                if plays.len() != unbeaten_count {
                    return Err("Cannot defend with less cards than are attacking.");
                }

                for &(hand_idx, table_target) in plays {
                    let table_idx = table_target.unwrap();

                    if table_idx >= self.table.len() {
                        return Err("Table index out of bounds.");
                    }
                    if !seen_table.insert(table_idx) {
                        return Err("Cannot target the same card twice.");
                    }

                    let (attack_card, existing_defender) = &self.table[table_idx];
                    if existing_defender.is_some() {
                        return Err("Target card is already defended.");
                    }

                    let defense_card = &current_player.hand[hand_idx];
                    if !defense_card.can_beat(attack_card, self.trump_suit) {
                        return Err(
                            "At least one defending card cannot beat the target attack card.",
                        );
                    }
                }
            }
            PlayType::Transfer => {
                if !self.transfer {
                    return Err("Cannot transfer.");
                }

                let table_rank = self.table[0].0.rank;

                for &(hand_idx, _) in plays {
                    if current_player.hand[hand_idx].rank != table_rank {
                        return Err("All transfer cards must match the rank on the table.");
                    }
                }

                let next_defender = self.next_defender()?;
                if self.table.len() + plays.len() > self.players[next_defender].hand.len() {
                    return Err("Cannot transfer more cards than the defender has in hand.");
                }
            }
            _ => {}
        }

        Ok(play_type)
    }

    pub fn next_defender(&self) -> Result<usize, &'static str> {
        let n_players = self.players.len();
        let next_player_idx = (1..n_players)
            .map(|offset| (self.current_player + offset) % n_players)
            .find(|&idx| !self.players[idx].hand.is_empty())
            .ok_or("Game is already over!")?;

        Ok(next_player_idx)
    }

    pub fn play_type(&self, plays: &Vec<(usize, Option<usize>)>) -> Result<PlayType, &'static str> {
        let has_attack = plays.iter().any(|(_, target)| target.is_none());
        let has_defense = plays.iter().any(|(_, target)| target.is_some());

        let is_table_empty = self.table.is_empty();
        let table_has_unbeaten = self.table.iter().any(|(_, def)| def.is_none());
        let table_has_beaten = self.table.iter().any(|(_, def)| def.is_some());

        match (has_attack, has_defense) {
            (true, true) => Err("Cannot mix both attack and defense."),
            (true, false) => {
                if !is_table_empty && !table_has_beaten {
                    Ok(PlayType::Transfer)
                } else if table_has_unbeaten {
                    Err("Cannot attack when being attacked.")
                } else {
                    Ok(PlayType::Attack)
                }
            }
            (false, true) => Ok(PlayType::Defense),
            (false, false) => {
                if is_table_empty {
                    Err("Cannot pass on attacking.")
                } else if table_has_unbeaten {
                    Ok(PlayType::Take)
                } else {
                    Ok(PlayType::Pass)
                }
            }
        }
    }
}

pub enum PlayType {
    Attack,
    Defense,
    Transfer,
    Pass,
    Take,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{card::Rank::*, card::Suit::*};

    impl GameState {
        pub fn from_deck(mut deck: Deck, n_players: usize, transfer: bool) -> Self {
            assert_eq!(
                deck.cards.len(),
                36,
                "A standard Durak game requires a 36-card deck"
            );

            let trump_suit = deck.cards.first().unwrap().suit;

            let players: Vec<Player> = (0..n_players)
                .map(|_| {
                    let mut player = Player::new();
                    for _ in 0..6 {
                        deck.deal_to(&mut player, trump_suit);
                    }
                    player
                })
                .collect();

            let first_player_idx = players
                .iter()
                .enumerate()
                .filter_map(|(i, p)| {
                    p.hand
                        .iter()
                        .filter(|c| c.suit == trump_suit)
                        .map(|c| c.rank)
                        .min()
                        .map(|min_rank| (i, min_rank))
                })
                .min_by_key(|&(_, rank)| rank)
                .map(|(i, _)| i)
                .expect("None of the players have trumps");

            Self {
                players,
                deck,
                trump_suit,
                table: Vec::new(),
                discard: Vec::new(),
                original_attacker: first_player_idx,
                last_attacker: first_player_idx,
                current_player: first_player_idx,
                transfer,
            }
        }
    }

    fn create_test_game(transfer: bool) -> GameState {
        let cards = vec![
            Card::new(Spades, Eight),
            Card::new(Hearts, Jack),
            Card::new(Clubs, Seven),
            Card::new(Diamonds, Ten),
            Card::new(Spades, Six),
            Card::new(Hearts, Ace),
            Card::new(Diamonds, Seven),
            Card::new(Clubs, King),
            Card::new(Hearts, Six),
            Card::new(Spades, Queen),
            Card::new(Diamonds, King),
            Card::new(Clubs, Ace),
            Card::new(Hearts, Eight),
            Card::new(Diamonds, Eight),
            Card::new(Clubs, Six),
            Card::new(Hearts, Seven),
            Card::new(Diamonds, Ace),
            Card::new(Clubs, Jack),
            // player 2
            Card::new(Spades, Ten),
            Card::new(Clubs, Ten),
            Card::new(Diamonds, Nine),
            Card::new(Spades, Seven),
            Card::new(Diamonds, Six),
            Card::new(Clubs, Eight),
            // player 1
            Card::new(Spades, King),
            Card::new(Hearts, Queen),
            Card::new(Diamonds, Jack),
            Card::new(Clubs, Queen),
            Card::new(Spades, Ace),
            Card::new(Hearts, King),
            // player 0
            Card::new(Diamonds, Queen),
            Card::new(Clubs, Nine),
            Card::new(Hearts, Nine),
            Card::new(Hearts, Ten),
            Card::new(Spades, Nine),
            Card::new(Spades, Jack),
        ];
        let deck = Deck { cards };
        GameState::from_deck(deck, 3, transfer)
    }

    pub fn get_card(game: &GameState, search_card: Card) -> Option<usize> {
        let current_player = &game.players[game.current_player];

        for (i, card) in current_player.hand.iter().enumerate() {
            if *card == search_card {
                return Some(i);
            }
        }

        return None;
    }

    mod invalid_moves {
        use super::*;

        #[test]
        #[should_panic(expected = "Hand index out of bounds.")]
        fn test_player_plays_card_oob() {
            let mut game = create_test_game(true);
            game.play_cards(vec![(8, None)]).unwrap();
        }

        #[test]
        #[should_panic(expected = "Table index out of bounds.")]
        fn test_player_defends_card_oob() {
            let mut game = create_test_game(true);
            game.play_cards(vec![(1, Some(0))]).unwrap();
        }

        #[test]
        #[should_panic(expected = "Initial attack must consist of cards of the same rank.")]
        fn test_initial_attack_w_different_rank() {
            let mut game = create_test_game(true);

            let cards_to_play = vec![Card::new(Spades, Ten), Card::new(Diamonds, Nine)]
                .iter()
                .map(|card| (get_card(&game, *card).unwrap(), None))
                .collect();
            game.play_cards(cards_to_play).unwrap();
        }

        #[test]
        #[should_panic(expected = "To transfer, the card rank must match the cards on the table.")]
        fn test_transfer_attempt_with_wrong_rank() {
            let mut game = create_test_game(true);

            let card_to_play = Card::new(Spades, Seven);
            let card_idx = get_card(&game, card_to_play).unwrap();
            game.play_cards(vec![(card_idx, None)]).unwrap();

            let card_to_play = Card::new(Diamonds, Queen);
            let card_idx = get_card(&game, card_to_play).unwrap();
            game.play_cards(vec![(card_idx, None)]).unwrap();
        }

        #[test]
        #[should_panic(expected = "Cannot attack when being attacked.")]
        fn test_transfer_when_disabled() {
            let mut game = create_test_game(false);

            let card_to_play = Card::new(Clubs, Ten);
            let card_idx = get_card(&game, card_to_play).unwrap();
            game.play_cards(vec![(card_idx, None)]).unwrap();

            let card_to_play = Card::new(Hearts, Ten);
            let card_idx = get_card(&game, card_to_play).unwrap();
            game.play_cards(vec![(card_idx, None)]).unwrap();
        }

        #[test]
        #[should_panic(expected = "Cannot attack with the same card more than once.")]
        fn test_attack_with_a_card_twice() {
            let mut game = create_test_game(true);

            let cards_to_play = vec![Card::new(Spades, Ten), Card::new(Spades, Ten)]
                .iter()
                .map(|card| (get_card(&game, *card).unwrap(), None))
                .collect();
            game.play_cards(cards_to_play).unwrap();
        }

        #[test]
        #[should_panic(expected = "Attack rank must match a card already on the table.")]
        fn test_attack_with_rank_not_played() {
            let mut game = create_test_game(true);

            let cards_to_play = vec![Card::new(Spades, Ten), Card::new(Clubs, Ten)]
                .iter()
                .map(|card| (get_card(&game, *card).unwrap(), None))
                .collect();
            game.play_cards(cards_to_play).unwrap();

            let cards_to_play = vec![Card::new(Spades, Jack), Card::new(Spades, Nine)]
                .iter()
                .enumerate()
                .map(|(i, card)| (get_card(&game, *card).unwrap(), Some(i)))
                .collect();
            game.play_cards(cards_to_play).unwrap();

            let card_to_play = Card::new(Spades, Seven);
            let card_idx = get_card(&game, card_to_play).unwrap();
            game.play_cards(vec![(card_idx, None)]).unwrap();
        }

        #[test]
        #[should_panic(expected = "Cannot defend the same card more than once.")]
        fn test_defend_a_card_twice() {
            let mut game = create_test_game(true);

            let card_to_play = Card::new(Spades, Ten);
            let card_idx = get_card(&game, card_to_play).unwrap();
            game.play_cards(vec![(card_idx, None)]).unwrap();

            let cards_to_play = vec![Card::new(Spades, Jack), Card::new(Spades, Nine)]
                .iter()
                .map(|card| (get_card(&game, *card).unwrap(), Some(0)))
                .collect();
            game.play_cards(cards_to_play).unwrap();
        }

        #[test]
        #[should_panic(expected = "Cannot defend an already defended table card.")]
        fn test_defend_a_defended_card() {
            let mut game = create_test_game(true);

            let card_to_play = Card::new(Clubs, Ten);
            let card_idx = get_card(&game, card_to_play).unwrap();
            game.play_cards(vec![(card_idx, None)]).unwrap();

            let card_to_play = Card::new(Spades, Nine);
            let card_idx = get_card(&game, card_to_play).unwrap();
            game.play_cards(vec![(card_idx, Some(0))]).unwrap();

            let card_to_play = Card::new(Spades, Ten);
            let card_idx = get_card(&game, card_to_play).unwrap();
            game.play_cards(vec![(card_idx, None)]).unwrap();

            let card_to_play = Card::new(Spades, Jack);
            let card_idx = get_card(&game, card_to_play).unwrap();
            game.play_cards(vec![(card_idx, Some(0))]).unwrap();
        }

        #[test]
        #[should_panic(
            expected = "At least one defending card cannot beat the target attack card(s)."
        )]
        fn test_defend_with_lesser_card() {
            let mut game = create_test_game(true);

            let cards_to_play = vec![Card::new(Spades, Ten), Card::new(Clubs, Ten)]
                .iter()
                .map(|card| (get_card(&game, *card).unwrap(), None))
                .collect();
            game.play_cards(cards_to_play).unwrap();

            let cards_to_play = vec![Card::new(Spades, Jack), Card::new(Hearts, Ten)]
                .iter()
                .enumerate()
                .map(|(i, card)| (get_card(&game, *card).unwrap(), Some(i)))
                .collect();
            game.play_cards(cards_to_play).unwrap();
        }

        #[test]
        #[should_panic(expected = "You must beat all cards on the table to complete your defense.")]
        fn test_defend_with_less_cards() {
            let mut game = create_test_game(true);

            let cards_to_play = vec![Card::new(Spades, Ten), Card::new(Clubs, Ten)]
                .iter()
                .map(|card| (get_card(&game, *card).unwrap(), None))
                .collect();
            game.play_cards(cards_to_play).unwrap();

            let card_to_play = Card::new(Spades, Jack);
            let card_idx = get_card(&game, card_to_play).unwrap();
            game.play_cards(vec![(card_idx, Some(0))]).unwrap();
        }
    }

    mod valid_moves {
        use super::*;

        #[test]
        fn test_transfer_not_defended() {
            let mut game = create_test_game(true);

            let card_to_play = Card::new(Clubs, Ten);
            let card_idx = get_card(&game, card_to_play).unwrap();
            game.play_cards(vec![(card_idx, None)]).unwrap();

            let card_to_play = Card::new(Hearts, Ten);
            let card_idx = get_card(&game, card_to_play).unwrap();
            game.play_cards(vec![(card_idx, None)]).unwrap();

            game.play_cards(vec![]).unwrap();

            assert_eq!(game.current_player, 2);
        }

        #[test]
        fn test_transfer_defended() {
            let mut game = create_test_game(true);

            let card_to_play = Card::new(Clubs, Ten);
            let card_idx = get_card(&game, card_to_play).unwrap();
            game.play_cards(vec![(card_idx, None)]).unwrap();

            let card_to_play = Card::new(Hearts, Ten);
            let card_idx = get_card(&game, card_to_play).unwrap();
            game.play_cards(vec![(card_idx, None)]).unwrap();

            let cards_to_play = vec![Card::new(Clubs, Queen), Card::new(Spades, King)]
                .iter()
                .enumerate()
                .map(|(i, card)| (get_card(&game, *card).unwrap(), Some(i)))
                .collect();
            game.play_cards(cards_to_play).unwrap();

            game.play_cards(vec![]).unwrap();

            assert_eq!(game.current_player, 1);
        }

        #[test]
        fn test_defend_one_card_and_take() {
            let mut game = create_test_game(true);

            let card_to_play = Card::new(Spades, Ten);
            let card_idx = get_card(&game, card_to_play).unwrap();
            game.play_cards(vec![(card_idx, None)]).unwrap();

            let card_to_play = Card::new(Spades, Jack);
            let card_idx = get_card(&game, card_to_play).unwrap();
            game.play_cards(vec![(card_idx, Some(0))]).unwrap();

            let card_to_play = Card::new(Clubs, Ten);
            let card_idx = get_card(&game, card_to_play).unwrap();
            game.play_cards(vec![(card_idx, None)]).unwrap();

            game.play_cards(vec![]).unwrap();

            assert_eq!(game.current_player, 1);
        }

        #[test]
        fn test_defend_one_card_successfully() {
            let mut game = create_test_game(true);

            let card_to_play = Card::new(Diamonds, Six);
            let card_idx = get_card(&game, card_to_play).unwrap();
            game.play_cards(vec![(card_idx, None)]).unwrap();

            let card_to_play = Card::new(Diamonds, Queen);
            let card_idx = get_card(&game, card_to_play).unwrap();
            game.play_cards(vec![(card_idx, Some(0))]).unwrap();

            game.play_cards(vec![]).unwrap();

            assert_eq!(game.current_player, 0);
        }

        #[test]
        fn test_defend_two_cards() {
            let mut game = create_test_game(true);

            let cards_to_play = vec![Card::new(Spades, Ten), Card::new(Clubs, Ten)]
                .iter()
                .map(|card| (get_card(&game, *card).unwrap(), None))
                .collect();
            game.play_cards(cards_to_play).unwrap();

            let cards_to_play = vec![Card::new(Spades, Jack), Card::new(Spades, Nine)]
                .iter()
                .enumerate()
                .map(|(i, card)| (get_card(&game, *card).unwrap(), Some(i)))
                .collect();
            game.play_cards(cards_to_play).unwrap();

            assert_eq!(game.current_player, 2);
        }
    }
}
