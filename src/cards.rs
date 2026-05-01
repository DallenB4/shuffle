use crate::{GOAL_NUMBER, MAGIC_NUMBER, rng::Rng};
use owo_colors::{OwoColorize};
use std::io::{self, Write};
use std::fmt::{self, Display, Formatter};

const DECK_SIZE: usize = 52;
const HAND_SIZE: usize = 16;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Suit {
    Clubs,
    Spades,
    Hearts,
    Diamonds,
}

impl Suit {
    pub fn name(&self) -> &'static str {
        match self {
            Suit::Clubs => "Clubs",
            Suit::Spades => "Spades",
            Suit::Hearts => "Hearts",
            Suit::Diamonds => "Diamonds",
        }
    }
}

#[derive(Default, Copy, Clone)]
pub struct Hand {
    cards: [Card; HAND_SIZE],
    count: usize,
    base_score: u8,
    ace_count: u8,
}

impl Hand {
    pub fn reset(&mut self) {
        self.count = 0;
        self.base_score = 0;
        self.ace_count = 0;
    }

    pub fn print_hand_with_first_hidden(&self) {
        let mut stdout = io::stdout().lock();
        let _ = writeln!(stdout, "- {}", "*Hidden Card*".bright_black());
        for card in &self.cards[1..self.count] {
            let _ = writeln!(stdout, "- {}", card);
        }
    }

    pub fn print_hand(&self) {
        let mut stdout = io::stdout().lock();
        for card in &self.cards[0..self.count] {
            let _ = writeln!(stdout, "- {}", card);
        }
    }

    pub fn first_card(&self) -> Card {
        self.cards[0]
    }

    pub fn calculate_score(&self) -> u8 {
        let base = self.base_score;

        match self.ace_count {
            0 => base,
            1 => {
                if base + 11 == GOAL_NUMBER || base + 11 == MAGIC_NUMBER {
                    base + 11
                } else if base + 1 == MAGIC_NUMBER {
                    MAGIC_NUMBER
                } else if base + 11 <= GOAL_NUMBER {
                    base + 11
                } else {
                    base + 1
                }
            }
            2 => base + 12,
            3 => {
                if base + 23 == GOAL_NUMBER || base + 23 == MAGIC_NUMBER {
                    base + 23
                } else if base + 13 == MAGIC_NUMBER {
                    MAGIC_NUMBER
                } else if base + 23 <= GOAL_NUMBER {
                    base + 23
                } else {
                    base + 13
                }
            }
            4 => base + 24,
            _ => unreachable!(),
        }
    }
}

impl Hand {
    pub fn add_card(&mut self, card: Card) {
        if self.count < HAND_SIZE {
            self.cards[self.count] = card;
            self.count += 1;

            if card.value == 1 {
                self.ace_count += 1;
            } else {
                self.base_score += std::cmp::min(card.value, 10)
            }
        }
    }
}

pub struct Deck {
    pub cards: [Card; DECK_SIZE],
    top_cursor: usize,
    rng: Rng,
}

impl Deck {
    pub fn reset(&mut self) {
        self.top_cursor = 0;
    }

    pub fn shuffle(&mut self) {
        for i in (1..self.cards.len()).rev() {
            let j = self.rng.next_range(0, i);
            self.cards.swap(i, j);
        }
    }

    pub fn draw(&mut self) -> Card {
        assert!(self.top_cursor < self.cards.len(), "Deck exhausted!");
        let card = self.cards[self.top_cursor];
        self.top_cursor += 1;
        card
    }

    pub fn new() -> Self {
        Self {
            cards: core::array::from_fn(|i| Card {
                suit: match i % 4 {
                    0 => Some(Suit::Clubs),
                    1 => Some(Suit::Spades),
                    2 => Some(Suit::Hearts),
                    3 => Some(Suit::Diamonds),
                    _ => unreachable!(),
                },
                value: i as u8 / 4 + 1,
            }),
            top_cursor: 0,
            rng: Rng::new(),
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Card {
    pub suit: Option<Suit>,
    pub value: u8,
}

impl Display for Card {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let suit = match self.suit {
            Some(s) => s,
            None => return Ok(()),
        };

        match self.value {
            1 => write!(f, "Ace of ")?,
            11 => write!(f, "Jack of ")?,
            12 => write!(f, "Queen of ")?,
            13 => write!(f, "King of ")?,
            2..=10 => write!(f, "{} of ", self.value)?,
            _ => unreachable!(),
        }

        let suit_name = suit.name();
        match suit {
            Suit::Clubs => write!(f, "{}", suit_name.white())?,
            Suit::Spades => write!(f, "{}", suit_name.bright_white())?,
            Suit::Hearts => write!(f, "{}", suit_name.red())?,
            Suit::Diamonds => write!(f, "{}", suit_name.bright_red())?,
        }
        Ok(())
    }
}
