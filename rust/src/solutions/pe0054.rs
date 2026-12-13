//! PROBLEM
//!
//! In the card game poker, a hand consists of five cards and are ranked, from lowest to highest, in the following way:
//!
//! High Card, One Pair, Two Pairs, Three of a Kind, Straight, Flush, Full House,
//! Four of a Kind, Straight Flush, Royal Flush.
//!
//! The file, poker.txt, contains one-thousand random hands dealt to two players. Each line of the file contains
//! ten cards (separated by a single space): the first five are Player 1's cards and the last five are Player 2's cards.
//!
//! How many hands does Player 1 win?
//!
//! ANSWER: 376

use std::fs;
use std::path::Path;

use crate::util::problem_data_path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Card {
    value: u8,
    suit: u8,
}

impl Card {
    fn parse(token: &str) -> Self {
        let bytes = token.as_bytes();
        let value = match bytes[0] {
            b'2'..=b'9' => bytes[0] - b'0',
            b'T' => 10,
            b'J' => 11,
            b'Q' => 12,
            b'K' => 13,
            b'A' => 14,
            other => panic!("unexpected card value: {}", other as char),
        };
        let suit = bytes[1];
        Self { value, suit }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum HandType {
    HighCard,
    OnePair,
    TwoPairs,
    ThreeOfAKind,
    Straight,
    Flush,
    FullHouse,
    FourOfAKind,
    StraightFlush,
    RoyalFlush,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct HandRank {
    hand_type: HandType,
    /// Card values ordered by (multiplicity descending, value descending).
    grouped_values: Vec<u8>,
}

fn evaluate_hand(cards: &[Card]) -> HandRank {
    let mut counts = [0u8; 15];
    for card in cards {
        counts[card.value as usize] += 1;
    }

    let mut groups: Vec<(u8, u8)> = counts
        .iter()
        .enumerate()
        .filter_map(|(val, &cnt)| (cnt > 0).then_some((cnt, val as u8)))
        .collect();
    groups.sort_unstable_by(|a, b| b.cmp(a));

    let is_same_suit = cards.iter().all(|c| c.suit == cards[0].suit);
    let distinct = groups.len();
    let max_val = cards.iter().map(|c| c.value).max().unwrap();
    let min_val = cards.iter().map(|c| c.value).min().unwrap();
    let is_straight = distinct == 5 && max_val - min_val == 4;
    let is_royal = is_straight && min_val == 10;

    let hand_type = if is_royal && is_same_suit {
        HandType::RoyalFlush
    } else if is_straight && is_same_suit {
        HandType::StraightFlush
    } else if groups[0].0 == 4 {
        HandType::FourOfAKind
    } else if groups[0].0 == 3 && groups[1].0 == 2 {
        HandType::FullHouse
    } else if is_same_suit {
        HandType::Flush
    } else if is_straight {
        HandType::Straight
    } else if groups[0].0 == 3 {
        HandType::ThreeOfAKind
    } else if groups[0].0 == 2 && groups[1].0 == 2 {
        HandType::TwoPairs
    } else if groups[0].0 == 2 {
        HandType::OnePair
    } else {
        HandType::HighCard
    };

    let grouped_values = groups.into_iter().map(|(_, val)| val).collect();
    HandRank {
        hand_type,
        grouped_values,
    }
}

pub fn solve(path: &Path) -> usize {
    let contents = fs::read_to_string(path).expect("failed to read poker data file");
    let mut p1_wins = 0usize;
    for line in contents.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let cards: Vec<Card> = trimmed.split_whitespace().map(Card::parse).collect();
        let h1 = evaluate_hand(&cards[..5]);
        let h2 = evaluate_hand(&cards[5..10]);
        if h1 > h2 {
            p1_wins += 1;
        }
    }
    p1_wins
}

pub fn solve_default() -> String {
    solve(&problem_data_path("p054_poker.txt")).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("376", solve_default());
    }
}
