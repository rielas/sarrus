use rand::seq::SliceRandom;
use rand::thread_rng;

use crate::board::{GameState, Move};
use crate::players::Player;

#[derive(Default)]
pub struct Random {}

impl Player for Random {
    fn get_move(&self, state: &GameState) -> Option<Move> {
        let left_numbers = state.left_numbers();
        if left_numbers.is_empty() {
            return None;
        }

        let empty_positions: Vec<usize> = state
            .board
            .iter()
            .enumerate()
            .filter_map(|(i, &value)| if value == 0 { Some(i) } else { None })
            .collect();

        if empty_positions.is_empty() {
            return None;
        }

        let mut rng = thread_rng();
        let random_position = *empty_positions.choose(&mut rng)?;
        let random_number = *left_numbers.choose(&mut rng)?;

        Some((random_position, random_number))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::players::play_out;

    #[test]
    fn test_only_picks_legal_moves() {
        let player = Random {};
        let state = GameState::new([1, 0, 3, 0, 5, 0, 7, 0, 9]);

        for _ in 0..100 {
            let (pos, num) = player.get_move(&state).unwrap();
            assert_eq!(state.board[pos], 0, "position {pos} was taken");
            assert!(!state.board.contains(&num), "{num} was already placed");
        }
    }

    #[test]
    fn test_none_on_a_full_board() {
        let state = GameState::new([1, 2, 3, 4, 5, 6, 7, 8, 9]);
        assert!(Random {}.get_move(&state).is_none());
    }

    #[test]
    fn test_fills_the_board() {
        let player = Random {};
        let state = play_out(GameState::new([0; 9]), &player, &player);
        assert!(state.is_game_over());
        assert!(state.get_determinant().is_some());
    }
}
