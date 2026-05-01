mod cards;
mod input;
mod rng;
mod time;
use std::{
    array,
    io::{Write, stdout},
};

use owo_colors::OwoColorize;

use cards::*;

use crate::{
    input::{get_user_input_bool, get_user_input_i64},
    time::delay,
};

const GOAL_NUMBER: u8 = 31;
const MAGIC_NUMBER: u8 = 14;
const STARTING_CASH: i64 = 100;
const MAX_PLAYERS: usize = 8;

fn main() {
    let num_players = std::env::args()
        .nth(1)
        .and_then(|s| s.parse::<usize>().ok())
        .filter(|&n| (1..=MAX_PLAYERS).contains(&n))
        .unwrap_or_else(|| {
            eprintln!("Usage: shuffle <number_of_players> (1-{})", MAX_PLAYERS);
            std::process::exit(1);
        });

    let mut deck = Deck::new();
    let mut dealer = Hand::default();
    let mut players: [Player; MAX_PLAYERS] = array::from_fn(|i| -> Player {
        Player {
            number: i as u8 + 1,
            cash: STARTING_CASH,
            ..Default::default()
        }
    });
    let active_players = &mut players[..num_players];
    let mut round_num = 1;
    // Game loop
    loop {
        let mut dealer_score: u8 = 0;
        println!("\n\n===Round {}===", round_num);
        deck.shuffle();
        // Dealer
        dealer.add_card(deck.draw());
        // Player
        for player in active_players.iter_mut() {
            player.hand.add_card(deck.draw());
        }

        print_dealer_hand(&dealer, true);
        delay(200);

        for player in active_players.iter_mut() {
            player.print_player_hand(true);
            delay(200);
        }

        for player in active_players.iter_mut() {
            place_bets(player);
            player.print_stats();
            delay(1000);
        }

        let skip_players = dealer_turn(&mut dealer, &mut deck, &mut dealer_score);

        delay(2000);

        if !skip_players {
            for player in active_players.iter_mut() {
                player.take_turn(&mut deck, dealer_score);
                delay(2000);
            }

            // Print Dealer final deck
            print_dealer_hand(&dealer, false);

            delay(1000);

            for player in active_players.iter_mut() {
                // Player already won, skip
                if player.betting == 0 {
                    continue;
                }
                let player_score = player.hand.calculate_score();
                let won = if dealer_score == MAGIC_NUMBER {
                    player_score == GOAL_NUMBER
                } else {
                    player_score > dealer_score
                };

                if won {
                    player.win();
                } else {
                    println!("Player {} {}", player.number, "loses.".red());
                    player.lose();
                }
            }
        } else {
            for player in active_players.iter_mut() {
                if !player.is_out() {
                    player.win();
                    delay(500);
                }
            }
        }

        // Cleanup, reset all hands and deck
        deck.reset();
        dealer.reset();
        for player in active_players.iter_mut() {
            player.hand.reset();
        }
        round_num += 1;
    }
}

fn dealer_turn(dealer: &mut Hand, deck: &mut Deck, dealer_score: &mut u8) -> bool {
    // ==== Dealer's turn
    println!("\n\n==Dealer's Turn==");
    delay(200);
    println!("{}", "*Hidden Card*".bright_black());
    loop {
        delay(200);
        let card = deck.draw();
        println!("- {}", card);
        dealer.add_card(card);
        *dealer_score = dealer.calculate_score();
        if *dealer_score == MAGIC_NUMBER {
            let mut stdout = stdout().lock();
            let _ = writeln!(
                stdout,
                "\n{}",
                format!("Dealer got a {MAGIC_NUMBER}!").bold().green()
            );
            let _ = writeln!(stdout, "Dealer's hidden card was: {}", dealer.first_card());
            let _ = writeln!(stdout, "Final Dealer Score: {}", dealer_score.cyan());
            return false;
        } else if *dealer_score > GOAL_NUMBER {
            let mut stdout = stdout().lock();
            let _ = writeln!(stdout, "\n{}", "Dealer busts!".bold().magenta());
            let _ = writeln!(stdout, "Dealer's hidden card was: {}", dealer.first_card());
            let _ = writeln!(stdout, "Final Dealer Score: {}", dealer_score.cyan());
            return true;
        }

        // If dealer is close enough to winning
        if GOAL_NUMBER - *dealer_score < 6 {
            println!("{}", "Dealer stays".bold().yellow());
            return false;
        }
    }
}

fn print_dealer_hand(hand: &Hand, keep_first_hidden: bool) {
    println!("\n==Dealer==");
    if keep_first_hidden {
        hand.print_hand_with_first_hidden();
    } else {
        hand.print_hand();
    }
    if !keep_first_hidden {
        println!("Score: {}\n", hand.calculate_score().cyan());
    }
}

fn place_bets(player: &mut Player) {
    println!(
        "\nPlayer {}, you have {}",
        player.number,
        format!("${}", player.cash).green()
    );
    if player.cash <= 0 {
        println!("{}", "You cannot bet this round.".red());
        return;
    }
    let betting = get_user_input_i64("Enter how much you would like to bet: ", 1, player.cash);

    player.betting = betting;
    player.cash -= betting;
}

#[derive(Default, Copy, Clone)]
struct Player {
    number: u8,
    hand: Hand,
    cash: i64,
    betting: i64,
}

impl Player {
    fn is_out(&self) -> bool {
        self.cash <= 0 && self.betting <= 0
    }

    fn print_stats(&self) {
        let mut stdout = stdout().lock();
        let _ = writeln!(stdout, "\n==Player {}==", self.number);
        let _ = writeln!(stdout, "Cash: {}", format!("${}", self.cash).green());
        let _ = writeln!(
            stdout,
            "Betting this round: {}",
            format!("${}", self.betting.bright_green()).green()
        );
    }

    fn print_player_hand(&self, with_title: bool) {
        if with_title {
            println!("\n==Player {}==", self.number);
        }
        self.hand.print_hand();
    }

    fn take_turn(&mut self, deck: &mut Deck, dealer_score: u8) {
        if self.is_out() {
            println!("\nPlayer 1 is {}", "skipped.".red());
            return;
        }
        let mut stdout = stdout().lock();
        let _ = writeln!(stdout, "\n==Player {}'s Turn==", self.number);
        let mut player_score = self.hand.calculate_score();
        loop {
            self.print_player_hand(false);
            let _ = writeln!(stdout, "Score: {}", self.hand.calculate_score().cyan());
            let hit = get_user_input_bool("\nHit?");
            if hit {
                let card = deck.draw();
                self.hand.add_card(card);
                player_score = self.hand.calculate_score();
                if player_score > GOAL_NUMBER {
                    let _ = writeln!(
                        stdout,
                        "\n{}",
                        format!("Player {} busts!", self.number).bold().magenta()
                    );
                    self.lose();
                    break;
                } else if player_score == GOAL_NUMBER
                    || (player_score == MAGIC_NUMBER && dealer_score != MAGIC_NUMBER)
                {
                    println!("{}", format!("Player {} got a {}", self.number, player_score).green());
                    self.win();
                    break;
                }
            } else {
                break;
            }
        }
        let _ = writeln!(
            stdout,
            "Player {} Score: {}",
            self.number,
            player_score.cyan()
        );
    }

    fn win(&mut self) {
        let cash_won = self.betting * 2;
        println!(
            "Player {} wins {}",
            self.number,
            format!("${}", cash_won).green()
        );
        self.cash += cash_won;
        self.betting = 0;
    }

    fn lose(&mut self) {
        self.betting = 0;
    }
}
