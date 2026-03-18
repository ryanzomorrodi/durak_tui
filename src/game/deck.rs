use std::usize;

use super::card::{Card, Rank, Suit};
use crate::game::player::Player;
use rand::{rng, seq::SliceRandom};

#[derive(Debug, Clone)]
pub struct Deck {
    pub cards: Vec<Card>,
}

impl Deck {
    pub fn new() -> Self {
        let mut cards = Vec::with_capacity(36);

        for suit in Suit::all() {
            for rank in Rank::all() {
                cards.push(Card::new(suit, rank));
            }
        }

        let mut rng = rng();
        cards.shuffle(&mut rng);

        Self { cards }
    }

    pub fn deal_to(&mut self, player: &mut Player, trump_suit: Suit) {
        while player.hand.len() < 6 {
            if let Some(card) = self.cards.pop() {
                player.hand.push(card);
            } else {
                break;
            }
        }

        player.hand.sort_by(|a, b| a.cmp(b, trump_suit));
    }

    pub fn len(&self) -> usize {
        self.cards.len()
    }
}
