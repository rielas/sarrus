pub mod book;
pub mod brute_force;
pub mod minmax;
pub mod opening;
pub mod random;
pub mod sarrus;

pub use book::Book;
pub use brute_force::{BruteForce, MoveAnalysis, MoveScore};
pub use minmax::MinMax;
pub use opening::{OPENING_MOVE, Opening, WINNING_OPENINGS};
pub use random::Random;
pub use sarrus::{MINUS, PLUS, Sarrus, estimate, line_product};

use crate::board::{GameState, Move};

pub trait Player {
    fn get_move(&self, state: &GameState) -> Option<Move>;
}

/// Plays `state` out to a full board, asking whichever player is to move. Pass
/// the same player twice for self-play. Stops early if a player has no move,
/// which only happens on a board that is already full.
pub fn play_out(state: GameState, positive: &dyn Player, negative: &dyn Player) -> GameState {
    let mut state = state;

    while !state.is_game_over() {
        let player = if state.is_pos_player_turn() {
            positive
        } else {
            negative
        };

        let Some((pos, num)) = player.get_move(&state) else {
            break;
        };

        state = state.make_move(pos, num);
    }

    state
}
