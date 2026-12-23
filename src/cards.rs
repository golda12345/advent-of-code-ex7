use std::{
    cmp::Ordering::{self, Equal},
    collections::HashMap,
};

use crate::cards::HandType::{
    FiveOfAKind, FourOfAKind, FullHouse, HighCard, OnePair, ThreeOfAKind, TwoPair,
};

fn find_first_diff(s1: &str, s2: &str) -> Option<(char, char)> {
    s1.chars().zip(s2.chars()).find(|(c1, c2)| c1 != c2)
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum HandType {
    HighCard,
    OnePair,
    TwoPair,
    ThreeOfAKind,
    FullHouse,
    FourOfAKind,
    FiveOfAKind,
}

impl HandType {
    pub(crate) fn from_cards(cards: &str) -> Self {
        let mut cards_count: HashMap<char, u8> = HashMap::new();

        for card in cards.chars() {
            *cards_count.entry(card).or_default() += 1;
        }

        if cards_count.values().any(|&c| c == 5) {
            FiveOfAKind
        } else if cards_count.values().any(|&c| c == 4) {
            FourOfAKind
        } else if cards_count.values().any(|&c| c == 3) && cards_count.values().any(|&c| c == 2) {
            FullHouse
        } else if cards_count.values().any(|&c| c == 3) {
            ThreeOfAKind
        } else if cards_count.values().filter(|&&c| c == 2).count() == 2 {
            TwoPair
        } else if cards_count.values().any(|&c| c == 2) {
            OnePair
        } else {
            HighCard
        }
    }
}

#[derive(Debug)]
pub(crate) struct Hand {
    cards: String,
    hand_type: HandType,
}

impl Hand {
    pub(crate) fn new(cards_str: &str) -> Self {
        let cards = String::from(cards_str);
        Self {
            hand_type: HandType::from_cards(&cards),
            cards,
        }
    }
}

impl Eq for Hand {}

impl Ord for Hand {
    fn cmp(&self, other: &Self) -> Ordering {
        let card_types = HashMap::from([
            ('2', 2),
            ('3', 3),
            ('4', 4),
            ('5', 5),
            ('6', 6),
            ('7', 7),
            ('8', 8),
            ('9', 9),
            ('T', 10),
            ('J', 11),
            ('Q', 12),
            ('K', 13),
            ('A', 14),
        ]);

        if self.hand_type == other.hand_type {
            if let Some((self_diff_card, other_diff_card)) =
                find_first_diff(&self.cards, &other.cards)
            {
                return card_types[&self_diff_card].cmp(&card_types[&other_diff_card]);
            } else {
                return Equal;
            }
        }

        self.hand_type.cmp(&other.hand_type)
    }
}

impl PartialEq for Hand {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl PartialOrd for Hand {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
