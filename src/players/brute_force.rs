use itertools::Itertools;
use rayon::prelude::*;
use std::sync::Arc;

use crate::board::{Digit, GameState, Move, calculate_determinant};
use crate::players::Player;

pub type MemoTable = Arc<Vec<([Digit; 9], Digit)>>;

/// Every one of the 9! full boards paired with its determinant. Costs about
/// 10ms and 14MB, so build it once and share it.
pub fn create_memo_table() -> MemoTable {
    [1, 2, 3, 4, 5, 6, 7, 8, 9]
        .iter()
        .permutations(9)
        .map(|perm| {
            let vec: Vec<Digit> = perm.into_iter().copied().collect();
            let det = calculate_determinant(&vec);
            (vec.try_into().unwrap(), det)
        })
        .collect::<Vec<([Digit; 9], Digit)>>()
        .into()
}

/// How a candidate move looks to the player about to make it: how many
/// completions of the board still end in their favour, and the best determinant
/// they could still reach.
///
/// `best_det` is normalised to the mover's sign, so on both fields bigger is
/// better for whoever is to move and the ordering derives correctly. It is
/// `Digit::MIN` when no completion favours them at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct MoveScore {
    pub favourable: usize,
    pub best_det: Digit,
}

#[derive(Clone, Copy, Debug)]
pub struct MoveAnalysis {
    pub best_move: Move,
    pub best_score: MoveScore,
    pub worst_move: Move,
    pub worst_score: MoveScore,
}

impl MoveAnalysis {
    pub fn report(&self) {
        println!("=== Move Analysis Summary ===");
        println!(
            "Best move: Place {} at position {} ({} favourable completions)",
            self.best_move.1, self.best_move.0, self.best_score.favourable
        );
        println!(
            "Worst move: Place {} at position {} ({} favourable completions)",
            self.worst_move.1, self.worst_move.0, self.worst_score.favourable
        );
    }
}

/// Scores a move by counting, over every full board it could still lead to, how
/// many end in the mover's favour. Cheap and reasonable, but not perfect play:
/// it assumes the opponent picks uniformly rather than well.
pub struct BruteForce {
    memo: MemoTable,
}

impl BruteForce {
    pub fn new() -> Self {
        Self {
            memo: create_memo_table(),
        }
    }

    pub fn score_move(&self, state: &GameState, (pos, num): Move) -> MoveScore {
        // Flips the sign of every determinant for the Negative player, so that
        // "favourable" and "best" mean the same thing for both sides.
        let sign = if state.is_pos_player_turn() { 1 } else { -1 };

        let mut mask = state.board;
        mask[pos] = num;

        let mut score = MoveScore {
            favourable: 0,
            best_det: Digit::MIN,
        };

        for (matrix, det) in self.memo.iter() {
            if !mask.iter().zip(matrix).all(|(m, k)| *m == 0 || m == k) {
                continue;
            }

            let det = sign * det;

            if det > 0 {
                score.favourable += 1;
                score.best_det = score.best_det.max(det);
            }
        }

        score
    }

    /// Scores every legal move, returning the best and worst for the player to
    /// move. `None` once the board is full.
    pub fn analyse(&self, state: &GameState) -> Option<MoveAnalysis> {
        let scored: Vec<(Move, MoveScore)> = state
            .get_possible_moves()
            .into_par_iter()
            .map(|candidate| (candidate, self.score_move(state, candidate)))
            .collect();

        // `reduce` keeps the earlier element on a tie, so the choice does not
        // depend on the order rayon happened to finish the scores in.
        let &(best_move, best_score) = scored
            .iter()
            .reduce(|best, current| if current.1 > best.1 { current } else { best })?;

        let &(worst_move, worst_score) = scored
            .iter()
            .reduce(|worst, current| if current.1 < worst.1 { current } else { worst })
            .expect("scored is non-empty, the best move was just found in it");

        Some(MoveAnalysis {
            best_move,
            best_score,
            worst_move,
            worst_score,
        })
    }
}

impl Default for BruteForce {
    fn default() -> Self {
        Self::new()
    }
}

impl Player for BruteForce {
    fn get_move(&self, state: &GameState) -> Option<Move> {
        self.analyse(state).map(|analysis| analysis.best_move)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Outcome;
    use crate::players::play_out;

    #[test]
    fn test_create_memo_table() {
        let memo = create_memo_table();
        assert_eq!(memo.len(), 362880); // 9! possible permutations
        let max_det = memo.iter().map(|(_, det)| *det).max().unwrap();
        assert_eq!(max_det, 412);
        let min_det = memo.iter().map(|(_, det)| *det).min().unwrap();
        assert_eq!(min_det, -412);
    }

    /// The worst move used to be whichever candidate was scored first, because
    /// the comparison that was meant to find it could never fire.
    #[test]
    fn test_worst_move_is_actually_the_worst() {
        let player = BruteForce::new();
        let state = GameState::new([0, 0, 0, 0, 7, 0, 0, 0, 0]);
        let analysis = player.analyse(&state).unwrap();

        assert_ne!(analysis.best_move, analysis.worst_move);
        assert!(analysis.worst_score < analysis.best_score);

        for candidate in state.get_possible_moves() {
            let score = player.score_move(&state, candidate);
            assert!(score >= analysis.worst_score, "{candidate:?} scores lower");
            assert!(score <= analysis.best_score, "{candidate:?} scores higher");
        }
    }

    /// Fixing any one digit anywhere leaves the same number of favourable
    /// completions, so the opening is the one position where best and worst
    /// cannot be told apart.
    #[test]
    fn test_every_opening_move_scores_the_same() {
        let player = BruteForce::new();
        let state = GameState::new([0; 9]);
        let moves = state.get_possible_moves();
        assert_eq!(moves.len(), 81);

        for candidate in moves {
            assert_eq!(player.score_move(&state, candidate).favourable, 20008);
        }
    }

    #[test]
    fn test_analyse_is_none_on_a_full_board() {
        let player = BruteForce::new();
        let state = GameState::new([1, 2, 3, 4, 5, 6, 7, 8, 9]);
        assert!(player.analyse(&state).is_none());
    }

    #[test]
    fn test_self_play_from_centre_7() {
        let player = BruteForce::new();
        let state = play_out(GameState::new([0, 0, 0, 0, 7, 0, 0, 0, 0]), &player, &player);
        state.report_state();
        // Counting favourable completions is not perfect play, but here it does
        // reach the outcome perfect play gives.
        assert_eq!(
            Outcome::from_determinant(state.get_determinant().unwrap()),
            Outcome::PositiveWins
        );
    }
}
