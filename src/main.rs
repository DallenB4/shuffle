mod cards;
mod input;
mod messages;
mod rng;
mod time;
mod ui;

use std::{array, process::exit};

use messages::Message;
use time::Pacing;
use ui::*;
use getargs::{Opt, Options};

use cards::*;

use crate::input::{get_user_input_bool, get_user_input_i64, wait_for_input};

const GOAL_NUMBER: u8 = 31;
const MAGIC_NUMBER: u8 = 14;
const DEFAULT_STARTING_CASH: i64 = 100;
const MAX_PLAYERS: usize = 8;

struct GameOpts {
    deck_path: Option<&'static str>,
    players: usize,
    starting_cash: i64,
}

impl Default for GameOpts {
    fn default() -> Self {
        Self {
            deck_path: None,
            players: 1,
            starting_cash: DEFAULT_STARTING_CASH,
        }
    }
}

fn main() {

    println!("{}", Message::TitleArt);

    let args = argv::iter().skip(1).map(|os| {
        os.to_str().unwrap_or_else(|| {
            eprintln!("argument not UTF-8");
            exit(-1);
        })
    });

    let mut opts = Options::new(args);

    let mut game_opts = GameOpts::default();

    while let Some(opt) = opts.next_opt().unwrap_or_else(|_| {eprintln!("calling Options::next"); exit(-1) }) {
        match opt {
            Opt::Short('h') | Opt::Long("help") => {
                println!(
                    "
Usage:
-h --help      Display help page
-p --players   Supply players between 1 and {MAX_PLAYERS}
-d --deck      Supply a file containing a custom deck
    Deck is formatted <value><suit>, separated by newlines
    eg. 4s (4 of Spades)
                "
                );
                exit(0);
            }
            Opt::Short('p') | Opt::Long("players") => {
                game_opts.players = opts
                    .value()
                    .ok()
                    .and_then(|s| s.trim().parse::<usize>().ok())
                    .filter(|&n| (1..=MAX_PLAYERS).contains(&n))
                    .unwrap_or_else(|| { eprintln!("{}", Message::ArgsPlayersError); exit(-1) });
            }
            Opt::Short('c') | Opt::Long("cash") => {
                game_opts.starting_cash = opts
                    .value()
                    .ok()
                    .and_then(|s| s.trim().parse::<i64>().ok())
                    .filter(|&n| n.is_positive())
                    .unwrap_or_else(|| { eprintln!("{}", Message::ArgsCashError); exit(-1) });
            }
            Opt::Short('d') | Opt::Long("deck") => {
                game_opts.deck_path = opts.value().ok().map(|p| p.trim())
            }
            _ => eprintln!("'{}'", opt),
        };
    }

    game(game_opts);
}

fn game(game_opts: GameOpts) {
    let mut deck = match game_opts.deck_path {
        Some(deck_path) => Deck::from_file(deck_path),
        None => None,
    }
    .unwrap_or_else(Deck::new);
    deck.shuffle();
    let mut dealer = Hand::default();
    let mut players: [Player; MAX_PLAYERS] = array::from_fn(|i| -> Player {
        Player {
            number: i as u8 + 1,
            cash: game_opts.starting_cash,
            ..Default::default()
        }
    });
    let active_players = &mut players[..game_opts.players];
    print_header(Message::GameStart(game_opts, deck.count));

    let mut round_num = 1;
    // Game loop
    loop {
        let mut dealer_score: u8 = 0;
        print_header(Message::RoundStart(round_num));
        deck.shuffle();
        // Dealer
        dealer.add_card(deck.draw());
        // Player
        for player in active_players.iter_mut() {
            player.hand.add_card(deck.draw());
        }

        print_dealer_hand(&dealer, true);
        time::delay(Pacing::Fast);

        for player in active_players.iter_mut() {
            player.print_player_hand();
            time::delay(Pacing::Fast);
        }

        for player in active_players.iter_mut().filter(|p| !p.is_out()) {
            place_bets(player);
            player.print_stats();
            time::delay(Pacing::Dramatic);
        }

        let dealer_lost = dealer_turn(&mut dealer, &mut deck, &mut dealer_score);

        time::delay(Pacing::PhaseShift);

        if !dealer_lost {
            for player in active_players.iter_mut() {
                player.take_turn(&mut deck, dealer_score);
                time::delay(Pacing::PhaseShift);
            }

            time::delay(Pacing::Dramatic);

            print_dealer_hand(&dealer, false);

            print_header(Message::RoundEnd);

            for player in active_players.iter_mut().filter(|p| !p.is_out()) {
                let player_score = player.hand.calculate_score();
                let won = if player_score > GOAL_NUMBER {
                    false
                } else if dealer_score == MAGIC_NUMBER {
                    player_score == GOAL_NUMBER
                } else {
                    player_score == MAGIC_NUMBER || player_score > dealer_score
                };

                if won {
                    player.win();
                } else {
                    player.lose();
                }
            }
        } else {
            print_header(Message::RoundEnd);
            for player in active_players.iter_mut().filter(|p| !p.is_out()) {
                player.win();
                time::delay(Pacing::Standard);
            }
        }

        if active_players.iter().all(|p| p.is_out()) {
            print_section(Message::GameOver);
            break;
        }

        wait_for_input();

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
    print_header(Message::DealerTurn);
    print_fast(Message::HiddenCard);
    loop {
        time::delay(Pacing::Fast);
        let card = deck.draw();
        print_fast(Message::CardLine(card));
        dealer.add_card(card);
        *dealer_score = dealer.calculate_score();
        if *dealer_score == MAGIC_NUMBER {
            print_section(Message::DealerGotMagic(MAGIC_NUMBER));
            print_action(Message::DealerRevealHiddenCard(dealer.first_card()));
            print_action(Message::DealerFinalScore(*dealer_score));
            return false;
        } else if *dealer_score > GOAL_NUMBER {
            print_section(Message::DealerBusts);
            print_action(Message::DealerRevealHiddenCard(dealer.first_card()));
            print_action(Message::DealerFinalScore(*dealer_score));
            return true;
        }

        // If dealer is close enough to winning
        if GOAL_NUMBER - *dealer_score < 6 {
            print_action(Message::DealerStands);
            return false;
        }
    }
}

fn print_dealer_hand(hand: &Hand, keep_first_hidden: bool) {
    print_section(Message::DealerHandHeader);
    if keep_first_hidden {
        hand.print_hand_with_first_hidden();
    } else {
        hand.print_hand();
    }
    if !keep_first_hidden {
        print_action(Message::ScoreLabel(hand.calculate_score()));
    }
}

fn place_bets(player: &mut Player) {
    print_section(Message::PlayerCash {
        number: player.number,
        cash: player.cash,
    });
    if player.cash <= 0 {
        print_action(Message::PlayerNoBet);
        return;
    }
    let betting = get_user_input_i64(Message::BettingPrompt, 1, player.cash);
    clear_lines(3);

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
        print_section(Message::PlayerHandHeader(self.number));
        print_fast(Message::CashLabel(self.cash));
        print_fast(Message::BettingLabel(self.betting));
    }

    fn print_player_hand(&self) {
        if self.is_out() {
            print_section(Message::PlayerOut(self.number));
            return;
        }
        print_section(Message::PlayerHandHeader(self.number));
        self.hand.print_hand();
    }

    fn take_turn(&mut self, deck: &mut Deck, dealer_score: u8) {
        if self.is_out() {
            print_section(Message::PlayerSkipped(self.number));
            return;
        }
        let mut player_score = self.hand.calculate_score();
        self.print_player_hand();
        loop {
            print_action(Message::ScoreLabel(self.hand.calculate_score()));
            let hit = get_user_input_bool(Message::HitPrompt, Some(true));
            if hit {
                let card = deck.draw();
                self.hand.add_card(card);
                clear_lines(2);
                print_fast(Message::CardLine(card));
                player_score = self.hand.calculate_score();
                if player_score > GOAL_NUMBER {
                    print_section(Message::PlayerBusts(self.number));
                    break;
                } else if player_score == GOAL_NUMBER
                    || (player_score == MAGIC_NUMBER && dealer_score != MAGIC_NUMBER)
                {
                    print_section(Message::PlayerGotScore {
                        number: self.number,
                        score: player_score,
                    });
                    break;
                }
            } else {
                clear_lines(2);
                print_action(Message::PlayerStands(self.number));
                break;
            }
        }
        print_action(Message::PlayerScore {
            number: self.number,
            score: player_score,
        });
    }

    fn win(&mut self) {
        let cash_won = self.betting * 2;
        print_result(Message::PlayerWins {
            number: self.number,
            won: cash_won,
        });
        self.cash += cash_won;
        self.betting = 0;
    }

    fn lose(&mut self) {
        print_result(Message::PlayerLoses(self.number));
        self.betting = 0;
    }
}
