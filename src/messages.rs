use std::fmt::{self, Display, Formatter};
use owo_colors::OwoColorize;

use crate::GameOpts;
use crate::MAX_PLAYERS;

pub enum Message {
    TitleArt,
    BettingLabel(i64),
    BettingPrompt,
    CardLine(crate::cards::Card),
    CashLabel(i64),
    DealerBusts,
    DealerFinalScore(u8),
    DealerGotMagic(u8),
    DealerHandHeader,
    DealerHiddenCard(crate::cards::Card),
    DealerStands,
    DealerTurn,
    GameOver,
    GameStart(GameOpts, usize),
    HiddenCard,
    HitPrompt,
    ArgsPlayersError,
    ArgsCashError,
    DeckFileError,
    InputBoolError,
    InputRangeError { min: i64, max: i64 },
    InputReadError,
    PlayerBusts(u8),
    PlayerCash { number: u8, cash: i64 },
    PlayerGotScore { number: u8, score: u8 },
    PlayerHandHeader(u8),
    PlayerLoses(u8),
    PlayerNoBet,
    PlayerScore { number: u8, score: u8 },
    PlayerSkipped(u8),
    PlayerWins { number: u8, won: i64 },
    RoundStart(u32),
    ScoreLabel(u8),
}

impl Display for Message {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Message::TitleArt => {
                write!(f, "
████████╗██╗  ██╗██╗██████╗ ████████╗██╗   ██╗      ██████╗ ███╗   ██╗███████╗
╚══██╔══╝██║  ██║██║██╔══██╗╚══██╔══╝╚██╗ ██╔╝     ██╔═══██╗████╗  ██║██╔════╝
   ██║   ███████║██║██████╔╝   ██║    ╚████╔╝█████╗██║   ██║██╔██╗ ██║█████╗  
   ██║   ██╔══██║██║██╔══██╗   ██║     ╚██╔╝ ╚════╝██║   ██║██║╚██╗██║██╔══╝  
   ██║   ██║  ██║██║██║  ██║   ██║      ██║        ╚██████╔╝██║ ╚████║███████╗
   ╚═╝   ╚═╝  ╚═╝╚═╝╚═╝  ╚═╝   ╚═╝      ╚═╝         ╚═════╝ ╚═╝  ╚═══╝╚══════╝\
")
            },
            Message::RoundStart(round) => {
                writeln!(f, "============")?;
                writeln!(f, "  Round {}  ", round)?;
                write!(f, "============")
            }
            Message::BettingPrompt => write!(f, "{}", "Enter how much you would like to bet: ".italic()),
            Message::CardLine(card) => write!(f, "- {}", card),
            Message::DealerTurn => write!(f, "==Dealer's Turn=="),
            Message::DealerGotMagic(magic) => {
                write!(f, "{}", "Dealer got a ".bold().green())?;
                write!(f, "{}", magic.bold().green())?;
                write!(f, "{}", "!".bold().green())
            }
            Message::DealerBusts => write!(f, "{}", "Dealer busts!".bold().magenta()),
            Message::DealerStands => write!(f, "{}", "Dealer stands".bold().yellow()),
            Message::DealerFinalScore(score) => {
                write!(f, "Final Dealer Score: {}", score.cyan())
            }
            Message::DealerHiddenCard(card) => {
                write!(f, "Dealer's hidden card was: {}", card)
            }
            Message::DealerHandHeader => write!(f, "==Dealer=="),
            Message::HiddenCard => write!(f, "{}", "*Hidden Card*".bright_black()),
            Message::HitPrompt => write!(f, "{}", "Hit?".italic()),
            Message::InputBoolError => write!(f, "{}", "Please enter 'y' or 'n'.".red()),
            Message::InputRangeError { min, max } => {
                write!(f, "Please enter a number between {} and {}.", min, max)
            }
            Message::InputReadError => write!(f, "{}", "Error reading input.".red()),
            Message::PlayerHandHeader(num) => write!(f, "==Player {}==", num),
            Message::PlayerCash { number, cash } => {
                write!(f, "Player {}, you have ", number)?;
                write!(f, "{}", "$".green())?;
                write!(f, "{}", cash.green())
            }
            Message::PlayerNoBet => write!(f, "{}", "You cannot bet this round.".red()),
            Message::PlayerScore { number, score } => {
                write!(f, "Player {} ", number)?;
                write!(f, "{}", Message::ScoreLabel(*score))
            }
            Message::PlayerBusts(num) => {
                write!(f, "{}", "Player ".bold().magenta())?;
                write!(f, "{}", num.bold().magenta())?;
                write!(f, "{}", " busts!".bold().magenta())
            }
            Message::PlayerGotScore { number, score } => {
                write!(f, "{}", "Player ".green())?;
                write!(f, "{}", number.green())?;
                write!(f, "{}", " got a ".green())?;
                write!(f, "{}", score.green())
            }
            Message::PlayerWins { number, won } => {
                write!(f, "Player {} wins ", number)?;
                write!(f, "{}", "$".green())?;
                write!(f, "{}", won.green())
            }
            Message::PlayerLoses(num) => {
                write!(f, "Player {} {}", num, "loses.".red())
            }
            Message::PlayerSkipped(num) => {
                write!(f, "Player {} is {}", num, "skipped.".red())
            }
            Message::CashLabel(cash) => {
                write!(f, "Cash: ")?;
                write!(f, "{}", "$".green())?;
                write!(f, "{}", cash.green())
            }
            Message::BettingLabel(bet) => {
                write!(f, "Betting this round: ")?;
                write!(f, "{}", "$".green())?;
                write!(f, "{}", bet.bright_green().green())
            }
            Message::GameOver => write!(f, "{}", "Game Over".red()),
            Message::GameStart(opts, deck_size) => {
                writeln!(f, "Starting a new game")?;
                writeln!(f, "-------------------")?;
                write!(f, "Players: {} with ", opts.players)?;
                write!(f, "{}", "$".green())?;
                writeln!(f, "{} each", opts.starting_cash.green())?;
                if let Some(deck_path) = opts.deck_path {
                    write!(f, "Loaded custom deck '{deck_path}' with {deck_size} cards") 
                } else {
                    write!(f, "Using standard deck")
                }
            },
            Message::ScoreLabel(score) => write!(f, "Score: {}", score.cyan()),
            Message::ArgsPlayersError => write!(f, "Please provide a value between 1 and {MAX_PLAYERS}"),
            Message::ArgsCashError => write!(f, "Please provide a value greater than 0"),
            Message::DeckFileError => write!(f, "Failed to load deck!"),
        }
    }
}
