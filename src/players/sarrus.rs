//! The determinant as a person can hold it, and a player built on that alone.
//!
//! Sarrus' rule splits the determinant into three products running one way
//! through the grid minus three running the other:
//!
//! ```text
//! a b c        + lines:  aei   bfg   cdh
//! d e f        - lines:  ceg   bdi   afh
//! g h i        det = (sum of + lines) - (sum of - lines)
//! ```
//!
//! Two facts about that split are what make it usable, and both are checked in
//! this module's tests: every cell lies on exactly one `+` line and exactly one
//! `-` line, so every digit placed does one thing for you and one against you;
//! and every `+` line crosses every `-` line in exactly one cell.

use crate::board::{Board, Digit, GameState, Move};
use crate::players::Player;

/// The three products Sarrus' rule adds.
pub const PLUS: [[usize; 3]; 3] = [[0, 4, 8], [1, 5, 6], [2, 3, 7]];
/// The three products it subtracts.
pub const MINUS: [[usize; 3]; 3] = [[2, 4, 6], [1, 3, 8], [0, 5, 7]];

/// The product of a line, counting every empty cell as `fill`.
pub fn line_product(board: &Board, line: &[usize; 3], fill: Digit) -> Digit {
    line.iter()
        .map(|&c| if board[c] == 0 { fill } else { board[c] })
        .product()
}

/// The determinant a player would guess at if every gap were an average digit.
pub fn estimate(board: &Board) -> Digit {
    let left: Vec<Digit> = (1..=9).filter(|n| !board.contains(n)).collect();
    let fill = if left.is_empty() {
        0
    } else {
        left.iter().sum::<Digit>() / left.len() as Digit
    };

    PLUS.iter()
        .map(|l| line_product(board, l, fill))
        .sum::<Digit>()
        - MINUS
            .iter()
            .map(|l| line_product(board, l, fill))
            .sum::<Digit>()
}

/// Which `+` line `cell` sits on. Total, because every cell lies on exactly one.
pub fn plus_line_of(cell: usize) -> usize {
    PLUS.iter()
        .position(|l| l.contains(&cell))
        .expect("every cell lies on exactly one + line")
}

/// Which `-` line `cell` sits on. Total, for the same reason.
pub fn minus_line_of(cell: usize) -> usize {
    MINUS
        .iter()
        .position(|l| l.contains(&cell))
        .expect("every cell lies on exactly one - line")
}

/// The `a`-`i` name of a cell, as the README writes the grid.
pub fn cell_name(cell: usize) -> char {
    (b'a' + cell as u8) as char
}

/// A line named by its cells, as in `c-d-h`.
pub fn line_name(line: &[usize; 3]) -> String {
    let [x, y, z] = line.map(cell_name);
    format!("{x}-{y}-{z}")
}

/// Plays by the Sarrus estimate alone: open with a safe digit, then take
/// whichever move leaves the estimate best for your side.
///
/// With `use_reply_rule`, move three also plays the proven answering digit.
/// That rule is complete about *what* to play and silent about *where*, and
/// forcing the digit while guessing the cell does worse than counting lines —
/// 0.85% losses against 0.70%. `examples/human.rs` measures both.
pub struct Sarrus {
    pub use_reply_rule: bool,
}

impl Sarrus {
    pub fn new() -> Self {
        Self {
            use_reply_rule: false,
        }
    }
}

impl Default for Sarrus {
    fn default() -> Self {
        Self::new()
    }
}

impl Player for Sarrus {
    fn get_move(&self, state: &GameState) -> Option<Move> {
        if state.board.iter().all(|&x| x == 0) {
            return Some((4, 5));
        }

        let positive = state.is_pos_player_turn();
        let filled = state.board.iter().filter(|&&x| x != 0).count();

        // After 5 in the centre, the digit to answer with depends only on what
        // Negative played, never on where. The cell is left to the estimate.
        if self.use_reply_rule && positive && filled == 2 {
            let theirs = state.board.iter().find(|&&x| x != 0 && x != 5).copied()?;
            let answer = match theirs {
                7 | 9 => 8,
                8 => 7,
                _ => 9,
            };
            return state
                .get_possible_moves()
                .into_iter()
                .filter(|&(_, num)| num == answer)
                .max_by_key(|&(pos, num)| {
                    let mut b = state.board;
                    b[pos] = num;
                    estimate(&b)
                });
        }

        state
            .get_possible_moves()
            .into_iter()
            .max_by_key(|&(pos, num)| {
                let mut b = state.board;
                b[pos] = num;
                let score = estimate(&b);
                if positive { score } else { -score }
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::calculate_determinant;

    /// The split really is the determinant, on boards picked to have nothing in
    /// common with each other.
    #[test]
    fn test_sarrus_decomposition_is_the_determinant() {
        for board in [
            [2, 7, 4, 9, 5, 1, 6, 3, 8],
            [1, 2, 3, 4, 5, 6, 7, 8, 9],
            [9, 1, 8, 2, 7, 3, 6, 4, 5],
        ] {
            let plus: Digit = PLUS.iter().map(|l| line_product(&board, l, 0)).sum();
            let minus: Digit = MINUS.iter().map(|l| line_product(&board, l, 0)).sum();
            assert_eq!(plus - minus, calculate_determinant(&board));
        }
    }

    /// What makes the split usable: one line of each kind per cell, so a digit
    /// always does exactly one thing for you and one against you.
    #[test]
    fn test_every_cell_lies_on_one_line_of_each_kind() {
        for cell in 0..9 {
            assert_eq!(PLUS.iter().filter(|l| l.contains(&cell)).count(), 1);
            assert_eq!(MINUS.iter().filter(|l| l.contains(&cell)).count(), 1);

            assert!(PLUS[plus_line_of(cell)].contains(&cell));
            assert!(MINUS[minus_line_of(cell)].contains(&cell));
        }
    }

    #[test]
    fn test_every_plus_line_meets_every_minus_line_once() {
        for p in &PLUS {
            for m in &MINUS {
                assert_eq!(p.iter().filter(|c| m.contains(c)).count(), 1);
            }
        }
    }

    /// The best board in the game has 7, 8 and 9 on one + line, which is what
    /// the fourth rule tells you to aim for.
    #[test]
    fn test_the_best_board_puts_seven_eight_nine_on_one_plus_line() {
        let board: Board = [1, 4, 8, 7, 2, 6, 5, 9, 3];
        assert_eq!(calculate_determinant(&board), 412);

        let top: Vec<usize> = (0..9).filter(|&c| board[c] >= 7).collect();
        assert!(PLUS.iter().any(|l| top.iter().all(|c| l.contains(c))));
    }

    #[test]
    fn test_names_match_the_readme_grid() {
        assert_eq!(cell_name(0), 'a');
        assert_eq!(cell_name(8), 'i');
        assert_eq!(line_name(&PLUS[0]), "a-e-i");
        assert_eq!(line_name(&PLUS[2]), "c-d-h");
        assert_eq!(line_name(&MINUS[1]), "b-d-i");
    }

    #[test]
    fn test_opens_with_a_winning_digit() {
        let (_, num) = Sarrus::new().get_move(&GameState::new([0; 9])).unwrap();
        assert!(crate::players::WINNING_OPENINGS.contains(&num));
    }

    #[test]
    fn test_only_picks_legal_moves() {
        let player = Sarrus::new();
        let state = GameState::new([1, 0, 3, 0, 5, 0, 7, 0, 9]);
        let (pos, num) = player.get_move(&state).unwrap();

        assert_eq!(state.board[pos], 0);
        assert!(!state.board.contains(&num));
    }

    #[test]
    fn test_none_on_a_full_board() {
        assert!(
            Sarrus::new()
                .get_move(&GameState::new([1, 2, 3, 4, 5, 6, 7, 8, 9]))
                .is_none()
        );
    }
}
