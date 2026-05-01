use crate::messages::Message;
use crate::ui::print_fast;
use crate::{GOAL_NUMBER, MAGIC_NUMBER, rng::Rng};
use owo_colors::{OwoColorize};
use std::fmt::{self, Display, Formatter};
use std::process::exit;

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
        println!("{}", Message::HiddenCard);
        for card in &self.cards[1..self.count] {
            println!("{}", Message::CardLine(*card));
        }
    }

    pub fn print_hand(&self) {
        for card in &self.cards[0..self.count] {
            print_fast(Message::CardLine(*card));
        }
    }

    pub fn first_card(&self) -> Card {
        self.cards[0]
    }

    pub fn calculate_score(&self) -> u8 {
        let base = self.base_score;
        let pairs = self.ace_count / 2;
        let remainder = self.ace_count % 2;

        let score_from_pairs = pairs * 12;
        let total_base = base + score_from_pairs;

        if remainder == 0 {
            total_base
        } else {
            let option_11 = total_base + 11;
            let option_1 = total_base + 1;

            if option_11 == GOAL_NUMBER || option_11 == MAGIC_NUMBER {
                option_11
            } else if option_1 == MAGIC_NUMBER {
                option_1
            } else if option_11 <= GOAL_NUMBER {
                option_11
            } else {
                option_1
            }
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
    pub count: usize,
    rng: Rng,
}

impl Deck {
    pub fn reset(&mut self) {
        self.top_cursor = 0;
    }

    pub fn shuffle(&mut self) {
        for i in (1..self.count).rev() {
            let j = self.rng.next_range(0, i);
            self.cards.swap(i, j);
        }
    }

    pub fn draw(&mut self) -> Card {
        assert!(self.top_cursor < self.count, "Deck exhausted!");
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
            count: DECK_SIZE,
            rng: Rng::new(),
        }
    }

    pub fn from_file(filename: &str) -> Option<Self> {
        use std::fs::File;
        use std::io::Read;

        let mut file = File::open(filename)
            .unwrap_or_else(|_| {
                eprintln!("{}", Message::DeckFileError);
                exit(-1);
            });
        let mut buffer = [0u8; 1024];
        let n = file.read(&mut buffer).ok()?;

        let mut deck = Self {
            cards: [Card::default(); DECK_SIZE],
            top_cursor: 0,
            count: 0,
            rng: Rng::new(),
        };

        let mut i = 0;
        while i < n && deck.count < DECK_SIZE {
            // Skip non-digits
            while i < n && !(buffer[i] as char).is_ascii_digit() {
                i += 1;
            }
            if i >= n {
                break;
            }

            let mut value = 0;
            while i < n && (buffer[i] as char).is_ascii_digit() {
                value = value * 10 + (buffer[i] - b'0');
                i += 1;
            }

            if i >= n {
                break;
            }
            let suit_char = buffer[i] as char;
            i += 1;

            let suit = match suit_char {
                'c' | 'C' => Some(Suit::Clubs),
                's' | 'S' => Some(Suit::Spades),
                'h' | 'H' => Some(Suit::Hearts),
                'd' | 'D' => Some(Suit::Diamonds),
                _ => None,
            };

            if let Some(s) = suit {
                deck.cards[deck.count] = Card {
                    suit: Some(s),
                    value,
                };
                deck.count += 1;
            }
        }

        if deck.count == 0 {
            return None;
        }
        Some(deck)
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
            s => write!(f, "{} of ", s)?,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{GOAL_NUMBER, MAGIC_NUMBER};

    #[test]
    fn test_score_no_aces() {
        let mut hand = Hand::default();
        hand.add_card(Card { suit: None, value: 10 }); // King
        hand.add_card(Card { suit: None, value: 5 });
        assert_eq!(hand.calculate_score(), 15);
    }

    #[test]
    fn test_score_one_ace() {
        let mut hand = Hand::default();
        hand.add_card(Card { suit: None, value: 1 }); // Ace
        assert_eq!(hand.calculate_score(), 11);

        hand.add_card(Card { suit: None, value: 10 }); // 11 + 10 = 21
        assert_eq!(hand.calculate_score(), 21);

        hand.add_card(Card { suit: None, value: 10 }); // 21 + 10 = 31 (GOAL)
        assert_eq!(hand.calculate_score(), GOAL_NUMBER);

        let mut hand2 = Hand::default();
        hand2.add_card(Card { suit: None, value: 1 }); // Ace
        hand2.add_card(Card { suit: None, value: 3 }); // 11 + 3 = 14 (MAGIC)
        assert_eq!(hand2.calculate_score(), MAGIC_NUMBER);

        let mut hand3 = Hand::default();
        hand3.add_card(Card { suit: None, value: 1 }); // Ace
        hand3.add_card(Card { suit: None, value: 13 }); // King (10)
        hand3.add_card(Card { suit: None, value: 12 }); // Queen (10)
        hand3.add_card(Card { suit: None, value: 11 }); // Jack (10)
        // 10 + 10 + 10 = 30. Ace can be 1 (31) or 11 (41). Should pick 1.
        assert_eq!(hand3.calculate_score(), GOAL_NUMBER);
    }

    #[test]
    fn test_score_two_aces() {
        let mut hand = Hand::default();
        hand.add_card(Card { suit: None, value: 1 });
        hand.add_card(Card { suit: None, value: 1 });
        // 1 + 11 = 12
        assert_eq!(hand.calculate_score(), 12);

        hand.add_card(Card { suit: None, value: 2 }); // 12 + 2 = 14 (MAGIC)
        assert_eq!(hand.calculate_score(), MAGIC_NUMBER);
    }

    #[test]
    fn test_score_three_aces() {
        let mut hand = Hand::default();
        hand.add_card(Card { suit: None, value: 1 });
        hand.add_card(Card { suit: None, value: 1 });
        hand.add_card(Card { suit: None, value: 1 });
        // 12 + (1 or 11) = 13 or 23. Should pick 23.
        assert_eq!(hand.calculate_score(), 23);

        hand.add_card(Card { suit: None, value: 8 }); // 23 + 8 = 31
        assert_eq!(hand.calculate_score(), GOAL_NUMBER);
    }

    #[test]
    fn test_score_four_aces() {
        let mut hand = Hand::default();
        hand.add_card(Card { suit: None, value: 1 });
        hand.add_card(Card { suit: None, value: 1 });
        hand.add_card(Card { suit: None, value: 1 });
        hand.add_card(Card { suit: None, value: 1 });
        // 12 + 12 = 24
        assert_eq!(hand.calculate_score(), 24);
    }

    #[test]
    fn test_score_many_aces() {
        let mut hand = Hand::default();
        for _ in 0..5 {
            hand.add_card(Card { suit: None, value: 1 });
        }
        // 24 + (1 or 11) = 25 or 35. Should pick 25.
        assert_eq!(hand.calculate_score(), 25);

        let mut hand2 = Hand::default();
        for _ in 0..6 {
            hand2.add_card(Card { suit: None, value: 1 });
        }
        // 12 * 3 = 36.
        assert_eq!(hand2.calculate_score(), 36);
    }

    #[test]
    fn test_deck_from_file() {
        use std::io::Write;
        let mut temp_file = std::fs::File::create("test_deck.txt").unwrap();
        writeln!(temp_file, "1h\n13d\n10s\n1c").unwrap();

        let deck = Deck::from_file("test_deck.txt").unwrap();
        assert_eq!(deck.count, 4);
        assert_eq!(deck.cards[0].value, 1);
        assert_eq!(deck.cards[0].suit, Some(Suit::Hearts));
        assert_eq!(deck.cards[1].value, 13);
        assert_eq!(deck.cards[1].suit, Some(Suit::Diamonds));
        assert_eq!(deck.cards[2].value, 10);
        assert_eq!(deck.cards[2].suit, Some(Suit::Spades));
        assert_eq!(deck.cards[3].value, 1);
        assert_eq!(deck.cards[3].suit, Some(Suit::Clubs));

        std::fs::remove_file("test_deck.txt").unwrap();
    }
}
