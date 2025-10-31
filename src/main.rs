use dashmap::DashMap;
use std::sync::Arc;

#[derive(Clone, Debug)]
struct GameState {
    board: [i32; 9], // 0 means empty, 1-9 are placed digits
    is_pos_player_turn: bool,
}

impl GameState {
    fn new(board: [i32; 9]) -> Self {
        GameState {
            board,
            is_pos_player_turn: board.iter().filter(|&&x| x != 0).count() % 2 == 0,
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
        new_state.is_pos_player_turn = !new_state.is_pos_player_turn;
        new_state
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
    let left_numbers: Vec<i32> = (1..=9).filter(|n| !state.board.contains(n)).collect();
    dbg!(&left_numbers);

    if left_numbers.is_empty() {
        println!("No moves left");
        println!("Determinant: {:?}", state.get_determinant());
        return None;
    }

    let mut best_move_score = 0;
    let mut worst_move_score = i32::MAX;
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

            for (matrix, det) in memo.iter() {
                if mask.iter().zip(matrix).all(|(m, k)| *m == 0 || *m == *k) {
                    if state.is_pos_player_turn && *det > 0 || !state.is_pos_player_turn && *det < 0
                    {
                        score += 1;
                    }
                }
            }

            if score > best_move_score {
                println!(
                    "  New best move: Place {} at pos {} → score: {} (previous best: {})",
                    num, i, score, best_move_score
                );
                best_move_score = score;
                best_move = Some((i, num));
            }

            if score < worst_move_score {
                println!(
                    "  New worst move: Place {} at pos {} → score: {} (previous worst: {})",
                    num, i, score, if worst_move_score == i32::MAX { 0 } else { worst_move_score }
                );
                worst_move_score = score;
                worst_move = Some((i, num));
            }
        }
    }

    println!("\n=== Move Analysis Summary ===");
    if let Some((pos, num)) = best_move {
        println!("Best move: Place {} at position {} with score {}", num, pos, best_move_score);
    }
    if let Some((pos, num)) = worst_move {
        println!("Worst move: Place {} at position {} with score {}", num, pos, worst_move_score);
    }
    println!("Score difference: {}", best_move_score - worst_move_score);

    best_move
}

fn calculate_determinant(data: &[i32]) -> i32 {
    // Calculate determinant of 3x3 matrix
    // det = a(ei - fh) - b(di - fg) + c(dh - eg)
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
    find_best_move_with_memo(&GameState::new([4, 1, 3, 8, 5, 2, 9, 7, 6]), &memo);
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
    fn test_create_memo_table() {
        let memo = create_memo_table();
        assert_eq!(memo.len(), 362880); // 9! possible permutations
    }
}
