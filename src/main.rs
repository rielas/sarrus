use dashmap::DashMap;
use std::sync::Arc;

#[derive(Clone, Debug)]
struct GameState {
    board: [i32; 9], // 0 means empty, 1-9 are placed digits
    available_numbers: Vec<i32>,
    is_player1_turn: bool,
}

impl GameState {
    fn new(board: [i32; 9]) -> Self {
        GameState {
            board,
            available_numbers: (1..=9).filter(|&n| !board.contains(&n)).collect(),
            is_player1_turn: board.iter().filter(|&&x| x != 0).count() % 2 == 0,
        }
    }

    fn is_game_over(&self) -> bool {
        self.available_numbers.is_empty()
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
        new_state.available_numbers.retain(|&x| x != number);
        new_state.is_player1_turn = !new_state.is_player1_turn;
        new_state
    }

    fn get_possible_moves(&self) -> Vec<(usize, i32)> {
        let mut moves = Vec::new();

        for pos in 0..9 {
            if self.board[pos] == 0 {
                // Empty position
                for &num in &self.available_numbers {
                    moves.push((pos, num));
                }
            }
        }

        moves
    }
}

type MemoTable = Arc<DashMap<[i32; 9], i32>>;

fn create_memo_table() -> MemoTable {
    Arc::new(DashMap::new())
}

fn minimax_with_memo(state: &GameState, depth: i32, is_maximizing: bool, memo: &MemoTable) -> i32 {
    let filled_positions = state.board.iter().filter(|&&x| x != 0).count();

    if filled_positions <= 3 {
        if let Some(cached_result) = memo.get(&state.board) {
            return *cached_result;
        }
    }

    if state.is_game_over() {
        let result = if let Some(det) = state.get_determinant() {
            if det > 0 {
                1000 - depth
            }
            // Prefer shorter wins
            else if det < 0 {
                -1000 + depth
            }
            // Prefer longer losses
            else {
                0
            }
        } else {
            0
        };

        if filled_positions <= 3 {
            memo.insert(state.board, result);
        }

        return result;
    }

    let moves = state.get_possible_moves();

    let result = if is_maximizing {
        let mut max_eval = i32::MIN;

        for (pos, num) in moves {
            let new_state = state.make_move(pos, num);
            let eval = minimax_with_memo(&new_state, depth + 1, false, memo);
            max_eval = max_eval.max(eval);
        }

        max_eval
    } else {
        let mut min_eval = i32::MAX;

        for (pos, num) in moves {
            let new_state = state.make_move(pos, num);
            let eval = minimax_with_memo(&new_state, depth + 1, true, memo);
            min_eval = min_eval.min(eval);
        }

        min_eval
    };

    if filled_positions <= 3 {
        memo.insert(state.board, result);
    }

    result
}

fn find_best_move_with_memo(state: &GameState, memo: &MemoTable) -> Option<(usize, i32)> {
    let moves = state.get_possible_moves();
    let total_moves = moves.len();
    let mut best_move = None;
    let mut best_value = i32::MIN;

    println!("  Analyzing {} possible first-order moves...", total_moves);

    for (i, (pos, num)) in moves.iter().enumerate() {
        let new_state = state.make_move(*pos, *num);
        let move_value = minimax_with_memo(&new_state, 0, false, memo);

        if move_value > best_value {
            best_value = move_value;
            best_move = Some((*pos, *num));
        }

        println!(
            "    Move {}/{}: Place {} at pos {} → score: {} (best so far: {})",
            i + 1,
            total_moves,
            num,
            pos,
            move_value,
            best_value
        );
    }

    println!("  Analysis complete. Best move has score: {}", best_value);
    best_move
}

fn count_outcomes_with_memo(state: &GameState, memo: &MemoTable) -> (i32, i32, i32) {
    if state.is_game_over() {
        if let Some(det) = state.get_determinant() {
            if det > 0 {
                return (1, 0, 0);
            }
            if det < 0 {
                return (0, 1, 0);
            }
            return (0, 0, 1);
        }
        return (0, 0, 0);
    }

    let moves = state.get_possible_moves();
    let mut total_positive = 0;
    let mut total_negative = 0;
    let mut total_zero = 0;

    for (pos, num) in moves {
        let new_state = state.make_move(pos, num);
        let (pos_count, neg_count, zero_count) = count_outcomes_with_memo(&new_state, memo);
        total_positive += pos_count;
        total_negative += neg_count;
        total_zero += zero_count;
    }

    (total_positive, total_negative, total_zero)
}

fn play_optimal_game_parallel() -> Vec<(usize, i32, bool)> {
    let mut state = GameState::new([1, 2, 0, 0, 0, 0, 0, 0, 0]);
    let mut moves_history = Vec::new();
    let memo = create_memo_table();

    while !state.is_game_over() {
        // Count outcomes before making the move
        let (positive_outcomes, negative_outcomes, zero_outcomes) =
            count_outcomes_with_memo(&state, &memo);
        let total_outcomes = positive_outcomes + negative_outcomes + zero_outcomes;

        println!(
            "\nTurn {} - Player {}'s turn:",
            moves_history.len() + 1,
            if state.is_player1_turn { 1 } else { 2 }
        );
        println!("  Possible outcomes: {} total", total_outcomes);
        println!(
            "  Positive (Player 1 wins): {} ({:.1}%)",
            positive_outcomes,
            if total_outcomes > 0 {
                100.0 * positive_outcomes as f64 / total_outcomes as f64
            } else {
                0.0
            }
        );
        println!(
            "  Negative (Player 2 wins): {} ({:.1}%)",
            negative_outcomes,
            if total_outcomes > 0 {
                100.0 * negative_outcomes as f64 / total_outcomes as f64
            } else {
                0.0
            }
        );
        println!(
            "  Zero (Draw): {} ({:.1}%)",
            zero_outcomes,
            if total_outcomes > 0 {
                100.0 * zero_outcomes as f64 / total_outcomes as f64
            } else {
                0.0
            }
        );

        // Print memo table size
        println!("  Memo table size: {} cached states", memo.len());

        if let Some((pos, num)) = find_best_move_with_memo(&state, &memo) {
            moves_history.push((pos, num, state.is_player1_turn));
            state = state.make_move(pos, num);

            println!(
                "  Chosen move: Place {} at position {} (row {}, col {})",
                num,
                pos,
                pos / 3 + 1,
                pos % 3 + 1
            );
        } else {
            break;
        }
    }

    moves_history
}

fn calculate_determinant(data: &[i32; 9]) -> i32 {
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
    println!("Finding optimal strategy for Player 1 (using parallel processing)...");

    let start_time = std::time::Instant::now();
    let optimal_moves = play_optimal_game_parallel();
    let elapsed = start_time.elapsed();

    println!("\nOptimal game sequence (found in {:.2?}):", elapsed);
    for (i, (pos, num, is_player1)) in optimal_moves.iter().enumerate() {
        let player = if *is_player1 { "Player 1" } else { "Player 2" };
        println!(
            "Move {}: {} places {} at position {} (row {}, col {})",
            i + 1,
            player,
            num,
            pos,
            pos / 3 + 1,
            pos % 3 + 1
        );
    }

    // Verify the result
    let mut final_board = [0; 9];
    for (pos, num, _) in optimal_moves {
        final_board[pos] = num;
    }

    let final_det = calculate_determinant(&final_board);
    println!("\nFinal determinant: {}", final_det);
    println!("Final board:");
    for row in 0..3 {
        println!(
            "{} {} {}",
            final_board[row * 3],
            final_board[row * 3 + 1],
            final_board[row * 3 + 2]
        );
    }

    if final_det > 0 {
        println!("Player 1 wins with this strategy!");
    } else if final_det < 0 {
        println!("Player 2 wins - Player 1 cannot guarantee a win.");
    } else {
        println!("Game ends in a draw.");
    }
}
