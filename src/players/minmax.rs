use crate::board::{Board, GameState, Move, Outcome, board_key, calculate_determinant};
use crate::players::Player;
use table::Table;

/// The transposition table, behind interior mutability either way so that
/// `solve` can take `&self` and still fill it in.
#[cfg(not(target_arch = "wasm32"))]
mod table {
    use crate::board::Outcome;
    use dashmap::DashMap;

    #[derive(Default)]
    pub struct Table(DashMap<u64, Outcome>);

    impl Table {
        pub fn get(&self, key: u64) -> Option<Outcome> {
            self.0.get(&key).map(|cached| *cached)
        }

        pub fn insert(&self, key: u64, outcome: Outcome) {
            self.0.insert(key, outcome);
        }

        pub fn len(&self) -> usize {
            self.0.len()
        }
    }
}

/// `DashMap` needs `parking_lot_core`, and so atomics, which the browser build
/// does not have. It is also not needed there: wasm runs the search on one
/// thread, where a plain map behind a `RefCell` is both enough and smaller.
#[cfg(target_arch = "wasm32")]
mod table {
    use crate::board::Outcome;
    use std::cell::RefCell;
    use std::collections::HashMap;

    #[derive(Default)]
    pub struct Table(RefCell<HashMap<u64, Outcome>>);

    impl Table {
        pub fn get(&self, key: u64) -> Option<Outcome> {
            self.0.borrow().get(&key).copied()
        }

        pub fn insert(&self, key: u64, outcome: Outcome) {
            self.0.borrow_mut().insert(key, outcome);
        }

        pub fn len(&self) -> usize {
            self.0.borrow().len()
        }
    }
}

/// Perfect play, by searching the game to the end. Outcomes are cached per
/// board, so the table is worth keeping between calls.
#[derive(Default)]
pub struct MinMax {
    table: Table,
}

impl MinMax {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cached_positions(&self) -> usize {
        self.table.len()
    }

    /// Outcome of `board` under perfect play by both sides.
    ///
    /// Takes the board as `&mut` and undoes each move rather than cloning a
    /// `GameState` per node, since this is called tens of millions of times.
    /// The board is left exactly as it was found.
    pub fn solve(&self, board: &mut Board) -> Outcome {
        let filled = board.iter().filter(|&&x| x != 0).count();

        if filled == 9 {
            return Outcome::from_determinant(calculate_determinant(board));
        }

        let key = board_key(board);
        if let Some(cached) = self.table.get(key) {
            return cached;
        }

        let positive_to_move = filled % 2 == 0;

        // `ideal` is the best result the side to move could possibly get. Once
        // reached, nothing else can improve on it, so the rest of the subtree
        // is skipped. Cutting off only at the extreme keeps every stored
        // outcome exact, unlike an alpha-beta window.
        let (mut best, ideal) = if positive_to_move {
            (Outcome::NegativeWins, Outcome::PositiveWins)
        } else {
            (Outcome::PositiveWins, Outcome::NegativeWins)
        };

        let used = board.iter().fold(0u16, |mask, &n| mask | (1 << n));

        'search: for pos in 0..9 {
            if board[pos] != 0 {
                continue;
            }

            for num in 1..=9 {
                if used & (1 << num) != 0 {
                    continue;
                }

                board[pos] = num;
                let outcome = self.solve(board);
                board[pos] = 0;

                best = if positive_to_move {
                    best.max(outcome)
                } else {
                    best.min(outcome)
                };

                if best == ideal {
                    break 'search;
                }
            }
        }

        self.table.insert(key, best);
        best
    }
}

impl Player for MinMax {
    fn get_move(&self, state: &GameState) -> Option<Move> {
        // Outcomes are expressed from the Positive player's side, so Negative
        // has to take the smallest one, not the largest.
        let positive_to_move = state.is_pos_player_turn();
        let mut board = state.board;
        let mut best: Option<(Move, Outcome)> = None;

        for (pos, num) in state.get_possible_moves() {
            board[pos] = num;
            let outcome = self.solve(&mut board);
            board[pos] = 0;

            let improves = match best {
                None => true,
                Some((_, current)) => {
                    if positive_to_move {
                        outcome > current
                    } else {
                        outcome < current
                    }
                }
            };

            if improves {
                best = Some(((pos, num), outcome));
            }
        }

        best.map(|(chosen, _)| chosen)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::players::play_out;

    /// The whole game, from nothing on the board. Positive moves first and wins.
    #[test]
    fn test_solves_empty_board() {
        let mut board = [0; 9];
        assert_eq!(MinMax::new().solve(&mut board), Outcome::PositiveWins);
    }

    /// Negative moves first here and still cannot stop Positive.
    #[test]
    fn test_solves_centre_7() {
        let mut board = [0, 0, 0, 0, 7, 0, 0, 0, 0];
        assert_eq!(MinMax::new().solve(&mut board), Outcome::PositiveWins);
    }

    #[test]
    fn test_solve_leaves_board_untouched() {
        let mut board = [1, 2, 3, 4, 5, 6, 0, 0, 0];
        MinMax::new().solve(&mut board);
        assert_eq!(board, [1, 2, 3, 4, 5, 6, 0, 0, 0]);
    }

    #[test]
    fn test_self_play_reaches_the_solved_outcome() {
        let player = MinMax::new();
        let state = play_out(
            GameState::new([0, 0, 0, 0, 7, 0, 0, 0, 0]),
            &player,
            &player,
        );
        state.report_history();
        assert_eq!(
            Outcome::from_determinant(state.get_determinant().unwrap()),
            Outcome::PositiveWins
        );
    }

    /// Two cells and the digits 7 and 8 are left, so there are only two
    /// completions: 7 then 8 gives det -9, 8 then 7 gives det 0. Negative moves
    /// first and has to take the win rather than the draw.
    #[test]
    fn test_endgame_two_cells() {
        let player = MinMax::new();
        let mut state = GameState::new([1, 2, 3, 4, 5, 6, 9, 0, 0]);
        let move_neg = player.get_move(&state).unwrap();
        assert_eq!(move_neg, (7, 7));
        state = state.make_move(move_neg.0, move_neg.1);
        let move_pos = player.get_move(&state).unwrap();
        state = state.make_move(move_pos.0, move_pos.1);
        assert_eq!(move_pos, (8, 8));
        state.report_history();
        assert_eq!(state.get_determinant().unwrap(), -9);
    }

    #[test]
    fn test_endgame_three_cells() {
        let player = MinMax::new();
        let mut state = GameState::new([1, 2, 3, 4, 5, 6, 0, 0, 0]);
        let move_pos = player.get_move(&state).unwrap();
        state = state.make_move(move_pos.0, move_pos.1);
        assert_eq!(move_pos, (7, 9));
        let move_neg = player.get_move(&state).unwrap();
        assert_eq!(move_neg, (6, 7));
        state = state.make_move(move_neg.0, move_neg.1);
        let move_pos = player.get_move(&state).unwrap();
        state = state.make_move(move_pos.0, move_pos.1);
        assert_eq!(move_pos, (8, 8));
        state.report_history();
        assert!(state.get_determinant().unwrap() > 0);
    }

    #[test]
    fn test_solve_matches_endgame() {
        let mut board = [1, 2, 3, 4, 5, 6, 0, 9, 0];
        assert_eq!(MinMax::new().solve(&mut board), Outcome::PositiveWins);
    }

    /// Negative to move must pick the move that is worst for Positive, not the
    /// best one. Regression test for the search picking a losing move here.
    #[test]
    fn test_negative_does_not_hand_over_the_win() {
        let state = GameState::new([2, 0, 9, 6, 5, 0, 0, 0, 7]);
        assert!(!state.is_pos_player_turn(), "Negative should be to move");

        let player = MinMax::new();
        let (pos, num) = player.get_move(&state).unwrap();

        let mut board = state.board;
        board[pos] = num;
        assert_eq!(player.solve(&mut board), Outcome::NegativeWins);
    }

    /// Whenever a side can still force a win, it must pick a move that keeps it.
    #[test]
    fn test_both_sides_keep_a_winnable_position() {
        let player = MinMax::new();

        for board in [
            [2, 0, 9, 6, 5, 0, 0, 0, 7],
            [9, 5, 6, 3, 0, 0, 8, 0, 0],
            [1, 0, 4, 0, 6, 2, 0, 0, 7],
            [0, 1, 7, 3, 0, 4, 0, 8, 0],
            [1, 2, 3, 4, 5, 6, 0, 0, 0],
        ] {
            let state = GameState::new(board);
            let mut before = state.board;
            let value = player.solve(&mut before);

            let (pos, num) = player.get_move(&state).unwrap();
            let mut after = state.board;
            after[pos] = num;

            assert_eq!(
                player.solve(&mut after),
                value,
                "{board:?}: playing {:?} threw away a {value:?}",
                (pos, num)
            );
        }
    }

    #[test]
    fn test_table_is_reused_between_calls() {
        let player = MinMax::new();
        let mut board = [0, 0, 0, 0, 7, 0, 0, 0, 0];
        player.solve(&mut board);
        let after_first = player.cached_positions();

        player.solve(&mut board);
        assert_eq!(player.cached_positions(), after_first);
        assert!(after_first > 1000, "expected a populated table");
    }
}
