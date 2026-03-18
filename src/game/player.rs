use super::card::{Card, Suit};

#[derive(Debug)]
pub struct Player {
    pub hand: Vec<Card>,
}

impl Player {
    pub fn new() -> Self {
        Self { hand: Vec::new() }
    }

    pub fn has_suit(&self, suit: Suit) -> bool {
        self.hand.iter().any(|c| c.suit == suit)
    }

    pub fn has_unbalanced_hand(&self) -> bool {
        if self.hand.is_empty() {
            return false;
        }

        let mut suit_counts = std::collections::HashMap::new();
        let mut red_count = 0;

        for card in &self.hand {
            *suit_counts.entry(card.suit).or_insert(0) += 1;
            if card.suit.is_red() {
                red_count += 1;
            }
        }

        let five_of_suit = suit_counts.values().any(|&count| count >= 5);
        let all_same_color = red_count == 0 || red_count == self.hand.len();

        five_of_suit || all_same_color
    }
}
