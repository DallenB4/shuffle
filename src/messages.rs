use owo_colors::OwoColorize;
use owo_colors::Style;
use std::fmt::{self, Display, Formatter};

use crate::GameOpts;
use crate::MAX_PLAYERS;

const OUT_STYLE: Style = Style::new().red().bold();
const CASH_STYLE: Style = Style::new().green().bold();
const BUST_STYLE: Style = Style::new().magenta().bold();
const SCORE_STYLE: Style = Style::new().cyan().bold();
const STAND_STYLE: Style = Style::new().yellow().bold();
const INPUT_STYLE: Style = Style::new().italic();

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
    DealerRevealHiddenCard(crate::cards::Card),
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
    InputAnyPrompt,
    InputReadError,
    PlayerBusts(u8),
    PlayerStands(u8),
    PlayerCash { number: u8, cash: i64 },
    PlayerGotScore { number: u8, score: u8 },
    PlayerHandHeader(u8),
    PlayerOut(u8),
    PlayerLoses(u8),
    PlayerNoBet,
    PlayerScore { number: u8, score: u8 },
    PlayerSkipped(u8),
    PlayerWins { number: u8, won: i64 },
    RoundStart(u32),
    RoundEnd,
    ScoreLabel(u8),
}

impl Display for Message {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Message::TitleArt => {
                write!(
                    f,
                    "
████████╗██╗  ██╗██╗██████╗ ████████╗██╗   ██╗      ██████╗ ███╗   ██╗███████╗
╚══██╔══╝██║  ██║██║██╔══██╗╚══██╔══╝╚██╗ ██╔╝     ██╔═══██╗████╗  ██║██╔════╝
   ██║   ███████║██║██████╔╝   ██║    ╚████╔╝█████╗██║   ██║██╔██╗ ██║█████╗  
   ██║   ██╔══██║██║██╔══██╗   ██║     ╚██╔╝ ╚════╝██║   ██║██║╚██╗██║██╔══╝  
   ██║   ██║  ██║██║██║  ██║   ██║      ██║        ╚██████╔╝██║ ╚████║███████╗
   ╚═╝   ╚═╝  ╚═╝╚═╝╚═╝  ╚═╝   ╚═╝      ╚═╝         ╚═════╝ ╚═╝  ╚═══╝╚══════╝\
"
                )
            }
            Message::RoundStart(round) => {
                writeln!(f, "===========")?;
                writeln!(f, "  Round {}", round)?;
                write!(f, "===========")
            }
            Message::RoundEnd => {
                writeln!(f, "==============")?;
                writeln!(f, " End of Round")?;
                write!(f, "==============")
            }
            Message::BettingPrompt => {
                write!(f, "{}", "Enter how much you would like to bet: ".style(INPUT_STYLE))
            }
            Message::CardLine(card) => write!(f, "- {}", card),
            Message::DealerTurn => write!(f, "==Dealer's Turn=="),
            Message::DealerGotMagic(magic) => {
                write!(f, "{}", "Dealer got a ".green())?;
                write!(f, "{}", magic.green())?;
                write!(f, "{}", "!".green())
            }
            Message::DealerBusts => write!(f, "{}", "Dealer busts!".style(BUST_STYLE)),
            Message::DealerStands => write!(f, "{}", "Dealer stands".style(STAND_STYLE)),
            Message::DealerFinalScore(score) => {
                write!(f, "Final Dealer Score: {}", score.style(SCORE_STYLE))
            }
            Message::DealerRevealHiddenCard(card) => {
                write!(f, "Dealer's hidden card was: {}", card)
            }
            Message::DealerHandHeader => write!(f, "==Dealer=="),
            Message::HiddenCard => write!(f, "- {}", "Hidden Card".bright_black()),
            Message::HitPrompt => write!(f, "{}", "Hit?".style(INPUT_STYLE)),
            Message::InputBoolError => write!(f, "{}", "Please enter 'y' or 'n'.".red()),
            Message::InputRangeError { min, max } => {
                write!(f, "Please enter a number between {} and {}.", min, max)
            }
            Message::InputReadError => write!(f, "{}", "Error reading input.".red()),
            Message::PlayerHandHeader(num) => write!(f, "~Player {}~", num),
            Message::PlayerCash { number, cash } => {
                write!(f, "Player {}, you have ", number)?;
                write!(f, "{}", "$".style(CASH_STYLE))?;
                write!(f, "{}", cash.style(CASH_STYLE))
            }
            Message::PlayerOut(num) => write!(f, "~Player {} {}~", num, "Out".style(OUT_STYLE)),
            Message::PlayerNoBet => write!(f, "{}", "You cannot bet this round.".style(OUT_STYLE)),
            Message::PlayerScore { number, score } => {
                write!(f, "Player {} ", number)?;
                write!(f, "{}", Message::ScoreLabel(*score))
            }
            Message::PlayerBusts(num) => {
                write!(f, "{}", "Player ".style(BUST_STYLE))?;
                write!(f, "{}", num.style(BUST_STYLE))?;
                write!(f, "{}", " busts!".style(BUST_STYLE))
            }
            Message::PlayerGotScore { number, score } => {
                write!(f, "{}", "Player ".green())?;
                write!(f, "{}", number.green())?;
                write!(f, "{}", " got a ".green())?;
                write!(f, "{}", score.green())
            }
            Message::PlayerWins { number, won } => {
                write!(f, "Player {} wins ", number)?;
                write!(f, "{}", "$".style(CASH_STYLE))?;
                write!(f, "{}", won.style(CASH_STYLE))
            }
            Message::PlayerLoses(num) => {
                write!(f, "Player {} {}.", num, "loses".style(OUT_STYLE))
            }
            Message::PlayerSkipped(num) => {
                write!(f, "Player {} is {}.", num, "skipped".style(OUT_STYLE))
            }
            Message::CashLabel(cash) => {
                write!(f, "Cash: ")?;
                write!(f, "{}", "$".style(CASH_STYLE))?;
                write!(f, "{}", cash.style(CASH_STYLE))
            }
            Message::BettingLabel(bet) => {
                write!(f, "Betting this round: ")?;
                write!(f, "{}", "$".style(CASH_STYLE))?;
                write!(f, "{}", bet.style(CASH_STYLE))
            }
            Message::GameOver => write!(f, "{}", "Game Over".style(OUT_STYLE)),
            Message::GameStart(opts, deck_size) => {
                writeln!(f, "Starting a new game")?;
                writeln!(f, "-------------------")?;
                write!(f, "Players: {} with ", opts.players)?;
                write!(f, "{}", "$".style(CASH_STYLE))?;
                writeln!(f, "{} each", opts.starting_cash.style(CASH_STYLE))?;
                if let Some(deck_path) = opts.deck_path {
                    write!(f, "Loaded custom deck '{deck_path}' with {deck_size} cards")
                } else {
                    write!(f, "Using standard deck")
                }
            }
            Message::ScoreLabel(score) => write!(f, "Score: {}", score.style(SCORE_STYLE)),
            Message::ArgsPlayersError => {
                write!(f, "Please provide a value between 1 and {MAX_PLAYERS}")
            }
            Message::ArgsCashError => write!(f, "Please provide a value greater than 0"),
            Message::DeckFileError => write!(f, "Failed to load deck!"),
            Message::PlayerStands(num) => {
                write!(f, "{}", "Player ".style(STAND_STYLE))?;
                write!(f, "{}", num.style(STAND_STYLE))?;
                write!(f, "{}", " stands".style(STAND_STYLE))
            }
            Message::InputAnyPrompt => write!(f, "{}", "Press Enter to continue.".style(INPUT_STYLE)),
        }
    }
}
