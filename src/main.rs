use itertools::Itertools;
use std::sync::Arc;

type Digit = i32;
type Move = (usize, Digit);
type Board = [Digit; 9];

#[derive(Clone, Debug)]
struct GameState {
    board: Board,
    moves_made: Vec<Move>,
}

impl GameState {
    fn new(board: Board) -> Self {
        let non_zero = board
            .iter()
            .filter(|&&x| x != 0)
            .cloned()
            .collect::<Vec<Digit>>();
        assert!(
            non_zero.iter().all(|&x| x >= 1 && x <= 9),
            "Numbers must be between 1 and 9"
        );
        assert!(
            non_zero.iter().unique().count() == non_zero.len(),
            "Numbers must be unique except 0"
        );
        GameState {
            board,
            moves_made: Vec::new(),
        }
    }

    fn is_game_over(&self) -> bool {
        self.board.iter().all(|&x| x != 0)
    }

    fn is_pos_player_turn(&self) -> bool {
        self.board.iter().filter(|&&x| x != 0).count() % 2 == 0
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
        new_state.moves_made.push((position, number));
        new_state
    }

    fn left_numbers(&self) -> Vec<Digit> {
        (1..=9).filter(|n| !self.board.contains(n)).collect()
    }

    fn get_emoji(number: Digit) -> String {
        match number {
            1 => "1️⃣ ".to_string(),
            2 => "2️⃣ ".to_string(),
            3 => "3️⃣ ".to_string(),
            4 => "4️⃣ ".to_string(),
            5 => "5️⃣ ".to_string(),
            6 => "6️⃣ ".to_string(),
            7 => "7️⃣ ".to_string(),
            8 => "8️⃣ ".to_string(),
            9 => "9️⃣ ".to_string(),
            _ => "⬜".to_string(),
        }
    }

    fn report_state(&self) {
        for row in self.board.chunks(3) {
            let row_str: String = row.iter().map(|&x| Self::get_emoji(x)).collect();
            println!("{}", row_str);
        }

        if let Some(det) = self.get_determinant() {
            println!("Determinant: {}", det);
        } else {
            let player = if self.is_pos_player_turn() {
                "Positive"
            } else {
                "Negative"
            };
            println!("It's {} player's turn.", player);
        }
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

trait Player {
    fn get_move(&self, state: &GameState) -> Option<(usize, i32)>;
}

struct BruteForce {
    memo: MemoTable,
}

impl BruteForce {
    fn new() -> Self {
        Self {
            memo: create_memo_table(),
        }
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
        let mut best_det = if state.is_pos_player_turn() {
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
                if best_move.is_none() {
                    best_move = Some((i, num));
                }

                if worst_move.is_none() {
                    worst_move = Some((i, num));
                }

                let mut mask = state.board;
                mask[i] = num;
                let mut score = 0;
                let mut best_move_det = if state.is_pos_player_turn() {
                    i32::MIN
                } else {
                    i32::MAX
                };

                for (matrix, det) in memo.iter() {
                    if mask.iter().zip(matrix).all(|(m, k)| *m == 0 || *m == *k) {
                        if state.is_pos_player_turn() && *det > 0
                            || !state.is_pos_player_turn() && *det < 0
                        {
                            score += 1;

                            if *det > best_move_det && state.is_pos_player_turn()
                                || *det < best_move_det && !state.is_pos_player_turn()
                            {
                                best_move_det = *det;
                            }
                        }
                    }
                }

                if score > best_move_score
                    || (score == best_move_score
                        && (best_move_det > best_det && state.is_pos_player_turn()
                            || best_move_det < best_det && !state.is_pos_player_turn()))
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
}

impl Player for BruteForce {
    fn get_move(&self, state: &GameState) -> Option<(usize, i32)> {
        Self::find_best_move_with_memo(state, &self.memo)
    }
}

struct Random {}

impl Player for Random {
    fn get_move(&self, state: &GameState) -> Option<(usize, i32)> {
        use rand::seq::SliceRandom;
        use rand::thread_rng;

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

fn run_simulation(games: usize) -> (usize, usize, usize) {
    let mut pos_wins = 0;
    let mut neg_wins = 0;
    let mut draws = 0;

    println!("Running {} simulations...", games);

    for game in 1..=games {
        let player_2 = BruteForce::new();
        let player_1 = Random {};
        let mut state = GameState::new([0, 0, 0, 0, 0, 0, 0, 0, 0]);

        while !state.is_game_over() {
            if let Some(move1) = player_1.get_move(&state) {
                state = state.make_move(move1.0, move1.1);
                if state.is_game_over() {
                    break;
                }
            }

            if let Some(move2) = player_2.get_move(&state) {
                state = state.make_move(move2.0, move2.1);
                if state.is_game_over() {
                    break;
                }
            }
        }

        if let Some(det) = state.get_determinant() {
            if det > 0 {
                pos_wins += 1;
            } else if det < 0 {
                neg_wins += 1;
            } else {
                draws += 1;
            }
        }

        if game % 100 == 0 {
            println!(
                "Completed {} games - Pos: {}, Neg: {}, Draws: {}",
                game, pos_wins, neg_wins, draws
            );
        }
    }

    (pos_wins, neg_wins, draws)
}

fn main() {
    let (pos_wins, neg_wins, draws) = run_simulation(10000);

    println!("\n=== Simulation Results (10000 games) ===");
    println!(
        "Positive player wins: {} ({:.1}%)",
        pos_wins,
        100.0 * pos_wins as f64 / 10000.0
    );
    println!(
        "Negative player wins: {} ({:.1}%)",
        neg_wins,
        100.0 * neg_wins as f64 / 10000.0
    );
    println!("Draws: {} ({:.1}%)", draws, 100.0 * draws as f64 / 10000.0);

    if neg_wins > 0 {
        println!("\n🎉 Negative player won {} out of 1000 games!", neg_wins);
    } else {
        println!("\n😔 Negative player never.");
    }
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
