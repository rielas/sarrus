use crate::board::{Digit, GameState, Move};
use crate::players::Player;

/// The digits that win as an opening move. Positive to move on an empty board
/// wins with any of these and loses with 1, 2, 3 or 9.
pub const WINNING_OPENINGS: [Digit; 5] = [4, 5, 6, 7, 8];

/// The opening move played, out of the 45 that win. The cell is arbitrary: row
/// and column 3-cycles are even permutations, so they leave the determinant
/// alone while mapping any cell onto any other, which makes every cell
/// equivalent on move one. Only the digit decides the game.
pub const OPENING_MOVE: Move = (4, 5);

/// Plays a winning first move, then hands over to `inner`.
///
/// This exists because counting favourable completions cannot see the opening:
/// all 81 opening moves leave exactly 20008 of them, so [`BruteForce`] breaks
/// the tie on the best determinant still reachable and opens with a 1, which
/// loses against perfect play. One move is all this fixes — after that the
/// inner engine is on its own, and wrapping an imperfect one does not make it
/// perfect.
///
/// [`BruteForce`]: crate::players::BruteForce
pub struct Opening<P> {
    pub inner: P,
}

impl<P> Opening<P> {
    pub fn new(inner: P) -> Self {
        Self { inner }
    }
}

impl<P: Default> Default for Opening<P> {
    fn default() -> Self {
        Self::new(P::default())
    }
}

impl<P: Player> Player for Opening<P> {
    fn get_move(&self, state: &GameState) -> Option<Move> {
        // The board is only empty on Positive's first move, so there is no need
        // to check whose turn it is.
        if state.board.iter().all(|&x| x == 0) {
            return Some(OPENING_MOVE);
        }

        self.inner.get_move(state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{Board, Outcome};
    use crate::players::{BruteForce, MinMax, Random, play_out};

    /// The whole point: the move played is one perfect play wins from.
    #[test]
    fn test_opening_move_is_a_proven_win() {
        let player = Opening::new(Random {});
        let (pos, num) = player.get_move(&GameState::new([0; 9])).unwrap();
        assert_eq!((pos, num), OPENING_MOVE);

        let mut board: Board = [0; 9];
        board[pos] = num;
        assert_eq!(MinMax::new().solve(&mut board), Outcome::PositiveWins);
    }

    /// The classification the opening move is chosen from: 4 to 8 win, and the
    /// four digits left over lose. No opening is drawn.
    #[test]
    fn test_winning_digits_are_exactly_four_to_eight() {
        let solver = MinMax::new();

        for num in 1..=9 {
            let mut board: Board = [0; 9];
            board[4] = num;
            let outcome = solver.solve(&mut board);

            let expected = if WINNING_OPENINGS.contains(&num) {
                Outcome::PositiveWins
            } else {
                Outcome::NegativeWins
            };
            assert_eq!(outcome, expected, "opening with {num}");
        }
    }

    /// Every cell is equivalent on move one, so `OPENING_MOVE` may use any of
    /// them and the digit carries the whole decision.
    #[test]
    fn test_the_cell_does_not_change_the_outcome() {
        let solver = MinMax::new();

        for num in [3, 5] {
            let outcomes: Vec<Outcome> = (0..9)
                .map(|pos| {
                    let mut board: Board = [0; 9];
                    board[pos] = num;
                    solver.solve(&mut board)
                })
                .collect();

            assert!(
                outcomes.iter().all(|o| *o == outcomes[0]),
                "{num} placed in different cells gave {outcomes:?}"
            );
        }
    }

    /// The bug being fixed. `BruteForce` alone opens with a losing move.
    #[test]
    fn test_brute_force_alone_opens_into_a_loss() {
        let solver = MinMax::new();
        let empty = GameState::new([0; 9]);

        let (pos, num) = BruteForce::new().get_move(&empty).unwrap();
        let mut board: Board = [0; 9];
        board[pos] = num;
        assert_eq!(solver.solve(&mut board), Outcome::NegativeWins);

        let (pos, num) = Opening::new(BruteForce::new()).get_move(&empty).unwrap();
        let mut board: Board = [0; 9];
        board[pos] = num;
        assert_eq!(solver.solve(&mut board), Outcome::PositiveWins);
    }

    /// Only the first move is overridden; the rest is the inner engine's.
    #[test]
    fn test_delegates_once_a_digit_is_down() {
        let inner = MinMax::new();
        let state = GameState::new([0, 0, 0, 0, 7, 0, 0, 0, 0]);

        assert_eq!(
            Opening::new(MinMax::new()).get_move(&state),
            inner.get_move(&state)
        );
    }

    /// Wrapping `MinMax` cannot cost anything, since the move forced on move
    /// one is one `MinMax` would have been happy to play.
    #[test]
    fn test_wrapping_perfect_play_still_wins() {
        let player = Opening::new(MinMax::new());
        let opponent = MinMax::new();
        let state = play_out(GameState::new([0; 9]), &player, &opponent);

        assert_eq!(
            Outcome::from_determinant(state.get_determinant().unwrap()),
            Outcome::PositiveWins
        );
    }

    /// Against perfect defence the opening is what decides the game, so the
    /// wrapper turns a guaranteed loss into a guaranteed win.
    #[test]
    fn test_opening_decides_the_game_against_minmax() {
        let defender = MinMax::new();

        let lost = play_out(GameState::new([0; 9]), &BruteForce::new(), &defender);
        assert_eq!(
            Outcome::from_determinant(lost.get_determinant().unwrap()),
            Outcome::NegativeWins,
            "BruteForce should lose after opening with a 1"
        );

        let won = play_out(
            GameState::new([0; 9]),
            &Opening::new(MinMax::new()),
            &defender,
        );
        assert_eq!(
            Outcome::from_determinant(won.get_determinant().unwrap()),
            Outcome::PositiveWins
        );
    }
}
