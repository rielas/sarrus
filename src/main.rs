use dashmap::DashMap;
use itertools::Itertools;
use std::sync::Arc;

type Digit = i32;
type Move = (usize, Digit);
type Board = [Digit; 9];

#[derive(Clone, Debug)]
struct GameState {
    board: Board,
    is_pos_player_turn: bool,
    moves_made: Vec<Move>,
}

impl GameState {
    fn new(board: Board) -> Self {
        let non_zero = board.iter().filter(|&&x| x != 0).cloned().collect::<Vec<Digit>>();
        assert!(non_zero.iter().all(|&x| x >= 1 && x <= 9), "Numbers must be between 1 and 9");
        assert!(non_zero.iter().unique().count() == non_zero.len(), "Numbers must be unique except 0");
        GameState {
            board,
            is_pos_player_turn: board.iter().filter(|&&x| x != 0).count() % 2 == 0,
            moves_made: Vec::new(),
        }
    }

    fn is_game_over(&self) -> bool {
        self.board.iter().all(|&x| x != 0)
    }

    fn get_determinant(&self) -> Option<i32> {
        if self.board.iter().any(|&x| x == 0) {
            return None;
        }

        Some(calculate_determinant(&self.board))
    }

    fn make_move(&self, position: usize, number: i32) -> GameState {
        let mut new_state = self.clone();
        new_state.board[position] = number;
        new_state.is_pos_player_turn = new_state.board.iter().filter(|&&x| x != 0).count() % 2 == 0;
        new_state.moves_made.push((position, number));
        new_state
    }

    fn left_numbers(&self) -> Vec<Digit> {
        (1..=9).filter(|n| !self.board.contains(n)).collect()
    }
}

type MemoTable = Arc<Vec<([i32; 9], i32)>>;

fn create_memo_table() -> MemoTable {
    use itertools::Itertools;
    [1, 2, 3, 4, 5, 6, 7, 8, 9]
        .iter()
        .permutations(9)
        .map(|perm| {
            let vec: Vec<i32> = perm.into_iter().copied().collect();
            let det = calculate_determinant(&vec);
            (vec.try_into().unwrap(), det)
        })
        .collect::<Vec<([i32; 9], i32)>>()
        .into()
}

fn find_best_move_with_memo(state: &GameState, memo: &MemoTable) -> Option<(usize, i32)> {
    let left_numbers = state.left_numbers();

    if left_numbers.is_empty() {
        println!("No moves left");
        println!("Determinant: {:?}", state.get_determinant());
        return None;
    }

    let mut best_move_score = 0;
    let mut worst_move_score = 0;
    let mut best_det = if state.is_pos_player_turn {
        i32::MIN
    } else {
        i32::MAX
    };
    let mut best_move: Option<(usize, i32)> = None;
    let mut worst_move: Option<(usize, i32)> = None;

    for (i, &value) in state.board.iter().enumerate() {
        if value != 0 {
            continue;
        }

        for &num in &left_numbers {
            let mut mask = state.board;
            mask[i] = num;
            let mut score = 0;
            let mut best_move_det = if state.is_pos_player_turn {
                i32::MIN
            } else {
                i32::MAX
            };

            for (matrix, det) in memo.iter() {
                if mask.iter().zip(matrix).all(|(m, k)| *m == 0 || *m == *k) {
                    if state.is_pos_player_turn && *det > 0 || !state.is_pos_player_turn && *det < 0
                    {
                        score += 1;

                        if *det > best_move_det && state.is_pos_player_turn
                            || *det < best_move_det && !state.is_pos_player_turn
                        {
                            best_move_det = *det;
                        }
                    }
                }
            }

            if score > best_move_score
                || (score == best_move_score
                    && (best_move_det > best_det && state.is_pos_player_turn
                        || best_move_det < best_det && !state.is_pos_player_turn))
            {
                println!(
                    "  New best move: Place {num} at pos {i} → score: {score} with det: {best_move_det} (previous best: {best_move_score} with det {best_det})",
                );
                best_move_score = score;
                best_det = best_move_det;
                best_move = Some((i, num));
            }

            if score < worst_move_score {
                println!(
                    "  New worst move: Place {} at pos {} → score: {} (previous worst: {})",
                    num, i, score, worst_move_score
                );
                worst_move_score = score;
                worst_move = Some((i, num));
            }
        }
    }

    println!("\n=== Move Analysis Summary ===");

    if let Some((pos, num)) = best_move {
        println!(
            "Best move: Place {} at position {} with score {}",
            num, pos, best_move_score
        );
    }

    if let Some((pos, num)) = worst_move {
        println!(
            "Worst move: Place {} at position {} with score {}",
            num, pos, worst_move_score
        );
    }

    best_move
}

fn calculate_determinant(data: &[Digit]) -> Digit {
    let a = data[0];
    let b = data[1];
    let c = data[2];
    let d = data[3];
    let e = data[4];
    let f = data[5];
    let g = data[6];
    let h = data[7];
    let i = data[8];

    a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g)
}

fn main() {
    let memo = create_memo_table();
    find_best_move_with_memo(&GameState::new([0, 0, 0, 0, 0, 0, 0, 0, 0]), &memo);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_determinant() {
        let matrix = [1, 2, 3, 4, 5, 6, 7, 8, 9];
        assert_eq!(calculate_determinant(&matrix), 0);
    }

    #[test]
    fn test_game_state_is_game_over() {
        let state = GameState::new([1, 2, 3, 4, 5, 6, 7, 8, 9]);
        assert!(state.is_game_over());

        let state = GameState::new([1, 2, 3, 4, 5, 0, 7, 8, 9]);
        assert!(!state.is_game_over());
    }

    #[test]
    #[should_panic]
    fn test_non_unique_numbers_panics() {
        let _state = GameState::new([1, 2, 2, 4, 5, 6, 7, 8, 9]);
    }

    #[test]
    fn test_create_memo_table() {
        let memo = create_memo_table();
        assert_eq!(memo.len(), 362880); // 9! possible permutations
        let max_det = memo.iter().map(|(_, det)| *det).max().unwrap();
        assert_eq!(max_det, 412);
        let min_det = memo.iter().map(|(_, det)| *det).min().unwrap();
        assert_eq!(min_det, -412);
    }
}
