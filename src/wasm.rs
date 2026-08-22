//! The browser boundary: one object holding the engines, and JSON across the wire.
//!
//! Built with `./build-web.sh`. Everything here is a thin wrapper over
//! [`Analyst`] and the players — the reasoning all lives in
//! [`crate::analysis`], where it can be tested without a browser.
//!
//! Nothing in here may panic. The release profile aborts on panic, which in
//! wasm kills the module for the rest of the page rather than unwinding, so
//! every entry point validates its board and reports problems as `{"error":…}`.

use wasm_bindgen::prelude::*;

use crate::analysis::{Analysis, Analyst, MoveReport, Verdict, explain};
use crate::board::{Board, GameState, Move, calculate_determinant};
use crate::players::{Book, BruteForce, Player, Random, Sarrus};

/// The engines, built once and kept alive for the page's lifetime. The
/// transposition table inside [`Analyst`] is the reason: it is what makes every
/// analysis after the first one cheap.
#[wasm_bindgen]
pub struct Engine {
    analyst: Analyst,
    book: Book,
    counter: BruteForce,
}

#[wasm_bindgen]
impl Engine {
    /// Loads the shipped strategy and builds the permutation table. No solving
    /// happens here — the first `analyse` off the opening pays for that.
    #[wasm_bindgen(constructor)]
    pub fn new() -> Engine {
        Engine {
            analyst: Analyst::new(),
            book: Book::embedded(),
            counter: BruteForce::new(),
        }
    }

    /// Every legal move, ranked, with the reasons for the best one.
    pub fn analyse(&self, board: &[i32]) -> String {
        let state = match state_of(board) {
            Ok(state) => state,
            Err(message) => return error(&message),
        };

        match self.analyst.analyse(&state) {
            Some(analysis) => {
                let best = analysis.best().mv;
                let sentences = explain(&analysis, best, &state.board);
                analysis_json(&analysis, &sentences)
            }
            None => finished_json(&state.board),
        }
    }

    /// Why a particular move — the one the engine just played, or the one you
    /// are about to play — is worth what it is worth.
    pub fn explain_move(&self, board: &[i32], cell: usize, digit: i32) -> String {
        let state = match state_of(board) {
            Ok(state) => state,
            Err(message) => return error(&message),
        };

        let Some(analysis) = self.analyst.analyse(&state) else {
            return error("the board is already full");
        };

        let Some(report) = analysis.report((cell, digit)) else {
            return error("that move is not legal here");
        };

        let sentences = explain(&analysis, report.mv, &state.board);
        format!(
            "{{\"move\":{},\"sentences\":{}}}",
            move_json(report),
            strings(&sentences)
        )
    }

    /// The opponent's move. `difficulty` is one of `perfect`, `counting`,
    /// `sarrus` or `random`; anything else plays perfectly.
    pub fn engine_move(&self, board: &[i32], difficulty: &str) -> String {
        let state = match state_of(board) {
            Ok(state) => state,
            Err(message) => return error(&message),
        };

        if state.is_game_over() {
            return error("the board is already full");
        }

        let chosen = match difficulty {
            "counting" => self.counter.get_move(&state),
            "sarrus" => Sarrus::new().get_move(&state),
            "random" => Random {}.get_move(&state),
            // The book answers instantly wherever it applies, which is Positive
            // on its own winning line. Off it — playing Negative, or from a
            // position Positive has already lost — the book has nothing to say
            // and would fall back to the first legal move, so search instead.
            _ => self
                .book
                .lookup(&state.board)
                .filter(|_| state.is_pos_player_turn())
                .or_else(|| self.analyst.analyse(&state).map(|a| a.best().mv)),
        };

        match chosen {
            Some((cell, digit)) => format!("{{\"cell\":{cell},\"digit\":{digit}}}"),
            None => error("no legal move"),
        }
    }

    /// How many positions the transposition table is holding. Worth watching:
    /// it is why the first search of a position is the only slow one, and it is
    /// the only thing here that grows without bound.
    pub fn cached_positions(&self) -> usize {
        self.analyst.solver().cached_positions()
    }

    /// The determinant of a full board. Reported as `null` while it is still
    /// being filled, because it is not defined until then.
    pub fn determinant(&self, board: &[i32]) -> String {
        match state_of(board) {
            Err(message) => error(&message),
            Ok(state) => match state.get_determinant() {
                Some(det) => det.to_string(),
                None => "null".to_string(),
            },
        }
    }
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

/// `GameState::new` asserts rather than returning an error, and an assert here
/// would abort the module, so the checking happens before it is called.
fn state_of(board: &[i32]) -> Result<GameState, String> {
    if board.len() != 9 {
        return Err(format!("a board has 9 cells, not {}", board.len()));
    }

    let mut seen = [false; 10];
    for &value in board {
        if !(0..=9).contains(&value) {
            return Err(format!("{value} is not a digit"));
        }
        if value != 0 {
            if seen[value as usize] {
                return Err(format!("{value} appears twice"));
            }
            seen[value as usize] = true;
        }
    }

    let mut cells: Board = [0; 9];
    cells.copy_from_slice(board);
    Ok(GameState::new(cells))
}

fn verdict_name(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Win => "win",
        Verdict::Draw => "draw",
        Verdict::Loss => "loss",
    }
}

fn move_json(report: &MoveReport) -> String {
    format!(
        "{{\"cell\":{},\"digit\":{},\"verdict\":\"{}\",\"refutations\":{},\"replies\":{},\
         \"favourable\":{},\"completions\":{},\"estimate\":{}}}",
        report.cell(),
        report.digit(),
        verdict_name(report.verdict),
        report.refutations,
        report.replies,
        report.favourable,
        report.completions,
        report.estimate,
    )
}

fn analysis_json(analysis: &Analysis, sentences: &[String]) -> String {
    let moves: Vec<String> = analysis.moves.iter().map(move_json).collect();

    format!(
        "{{\"over\":false,\"positiveToMove\":{},\"verdict\":\"{}\",\"counts\":{{\"win\":{},\
         \"draw\":{},\"loss\":{}}},\"best\":{},\"trap\":{},\"moves\":[{}],\"sentences\":{}}}",
        analysis.positive_to_move,
        verdict_name(analysis.verdict),
        analysis.count(Verdict::Win),
        analysis.count(Verdict::Draw),
        analysis.count(Verdict::Loss),
        move_json(analysis.best()),
        cell_digit(analysis.trap),
        moves.join(","),
        strings(sentences),
    )
}

fn finished_json(board: &Board) -> String {
    format!(
        "{{\"over\":true,\"determinant\":{}}}",
        calculate_determinant(board)
    )
}

fn cell_digit(mv: Option<Move>) -> String {
    match mv {
        Some((cell, digit)) => format!("{{\"cell\":{cell},\"digit\":{digit}}}"),
        None => "null".to_string(),
    }
}

fn strings(values: &[String]) -> String {
    let quoted: Vec<String> = values.iter().map(|s| quote(s)).collect();
    format!("[{}]", quoted.join(","))
}

fn error(message: &str) -> String {
    format!("{{\"error\":{}}}", quote(message))
}

/// The explanations carry quotes, dashes and multiplication signs, so they need
/// escaping properly rather than wrapping.
fn quote(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');

    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }

    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The boundary must reject rather than assert: `GameState::new` panics on a
    /// bad board, and the release profile aborts on panic, which in wasm takes
    /// the module down for the rest of the page.
    #[test]
    fn test_a_bad_board_is_an_error_not_a_panic() {
        for (board, expected) in [
            (vec![1, 2, 3], "9 cells"),
            (vec![1, 1, 0, 0, 0, 0, 0, 0, 0], "appears twice"),
            (vec![10, 0, 0, 0, 0, 0, 0, 0, 0], "not a digit"),
            (vec![-1, 0, 0, 0, 0, 0, 0, 0, 0], "not a digit"),
        ] {
            let message = state_of(&board).expect_err("should be rejected");
            assert!(message.contains(expected), "{board:?} said {message:?}");
        }

        assert!(state_of(&[0; 9]).is_ok());
        assert!(state_of(&[1, 2, 3, 4, 5, 6, 7, 8, 9]).is_ok());
    }

    #[test]
    fn test_the_engine_reports_errors_rather_than_failing() {
        let engine = Engine::new();

        assert!(
            engine
                .analyse(&[1, 1, 0, 0, 0, 0, 0, 0, 0])
                .contains("error")
        );
        assert!(
            engine
                .engine_move(&[1, 2, 3, 4, 5, 6, 7, 8, 9], "perfect")
                .contains("error")
        );
        assert!(engine.explain_move(&[0; 9], 0, 1).starts_with("{\"move\""));
        assert!(
            engine
                .explain_move(&[1, 0, 0, 0, 0, 0, 0, 0, 0], 0, 2)
                .contains("not legal")
        );
    }

    #[test]
    fn test_quoting_escapes_what_json_needs() {
        assert_eq!(quote("plain"), "\"plain\"");
        assert_eq!(quote("a \"trap\""), "\"a \\\"trap\\\"\"");
        assert_eq!(quote("back\\slash"), "\"back\\\\slash\"");
        assert_eq!(quote("two\nlines"), "\"two\\nlines\"");
        // The explanations really do contain these, and they are legal as-is.
        assert_eq!(quote("4 × 5 — one"), "\"4 × 5 — one\"");
    }

    /// The one sentence carrying a quote character is the opening's, so the
    /// escaping is exercised by the payload the page actually loads first.
    #[test]
    fn test_the_opening_analysis_is_valid_json() {
        let json = Engine::new().analyse(&[0; 9]);

        assert!(json.contains("\\\"bigger is better\\\""), "{json}");
        assert!(json.contains("\"verdict\":\"win\""));
        assert!(json.contains("\"win\":45"));
        assert!(json.contains("\"loss\":36"));
        // 81 moves plus the repeat of the best one. No trap: the estimate rates
        // every opening at zero, so it cannot single one out.
        assert_eq!(json.matches("\"cell\":").count(), 82);
        assert!(json.contains("\"trap\":null"));
        assert!(balanced(&json), "unbalanced: {json}");
    }

    #[test]
    fn test_a_finished_board_reports_its_determinant() {
        let engine = Engine::new();
        let full = [1, 4, 8, 7, 2, 6, 5, 9, 3];

        assert_eq!(engine.analyse(&full), "{\"over\":true,\"determinant\":412}");
        assert_eq!(engine.determinant(&full), "412");
        assert_eq!(engine.determinant(&[0; 9]), "null");
    }

    /// Every difficulty has to answer with a legal move on a real position.
    #[test]
    fn test_every_difficulty_plays_something_legal() {
        let engine = Engine::new();
        let board = [1, 0, 4, 0, 6, 2, 0, 0, 7];

        for difficulty in ["perfect", "counting", "sarrus", "random", "nonsense"] {
            let json = engine.engine_move(&board, difficulty);
            let cell = field(&json, "cell");
            let digit = field(&json, "digit");

            assert_eq!(
                board[cell as usize], 0,
                "{difficulty} played on a full cell"
            );
            assert!(!board.contains(&digit), "{difficulty} reused {digit}");
        }
    }

    /// Perfect play from an empty board comes out of the book, so it costs no
    /// search — that is the whole point of shipping the table.
    #[test]
    fn test_perfect_play_opens_from_the_book() {
        let engine = Engine::new();
        let json = engine.engine_move(&[0; 9], "perfect");

        assert_eq!(engine.analyst.solver().cached_positions(), 0, "it searched");
        assert!(crate::players::WINNING_OPENINGS.contains(&field(&json, "digit")));
    }

    fn field(json: &str, name: &str) -> i32 {
        let key = format!("\"{name}\":");
        let start = json.find(&key).expect("field is present") + key.len();
        let rest = &json[start..];
        let end = rest
            .find(|c: char| !c.is_ascii_digit() && c != '-')
            .unwrap_or(rest.len());
        rest[..end].parse().expect("field is a number")
    }

    fn balanced(json: &str) -> bool {
        let mut depth = 0i32;
        let mut in_string = false;
        let mut escaped = false;

        for c in json.chars() {
            match c {
                _ if escaped => escaped = false,
                '\\' if in_string => escaped = true,
                '"' => in_string = !in_string,
                '{' | '[' if !in_string => depth += 1,
                '}' | ']' if !in_string => depth -= 1,
                _ => {}
            }
            if depth < 0 {
                return false;
            }
        }

        depth == 0 && !in_string
    }
}
