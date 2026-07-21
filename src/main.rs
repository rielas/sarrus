use dashmap::DashMap;
use itertools::Itertools;
use rayon::prelude::*;
use std::cmp::Ordering;
use std::sync::Arc;

type Digit = i32;
type Move = (usize, Digit);
type Board = [Digit; 9];

/// How a finished game turned out, always from the Positive player's point of
/// view. Ordered so that `max` favours Positive and `min` favours Negative.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Outcome {
    NegativeWins,
    Draw,
    PositiveWins,
}

impl Outcome {
    fn from_determinant(det: Digit) -> Self {
        match det.cmp(&0) {
            Ordering::Greater => Outcome::PositiveWins,
            Ordering::Less => Outcome::NegativeWins,
            Ordering::Equal => Outcome::Draw,
        }
    }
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

    fn get_possible_moves(&self) -> Vec<Move> {
        let mut moves = Vec::new();
        let left_numbers = self.left_numbers();

        for (i, &value) in self.board.iter().enumerate() {
            if value == 0 {
                for &num in &left_numbers {
                    moves.push((i, num));
                }
            }
        }

        moves
    }

    fn report_state(&self) {
        for row in self.board.chunks(3) {
            let row_str: String = row.iter().map(|&x| get_emoji(x)).collect();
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

    fn report_history(&self) {
        println!("Game History:");

        let initial_pieces = self.board.iter().filter(|&&x| x != 0).count() - self.moves_made.len();
        let first_move_is_positive = initial_pieces % 2 == 0;

        for (i, &(pos, num)) in self.moves_made.iter().enumerate() {
            let player = if (i % 2 == 0) == first_move_is_positive {
                "Positive"
            } else {
                "Negative"
            };
            println!(
                "Move {}: {player} player placed {} at position {pos}",
                i + 1,
                get_emoji(num)
            );
        }

        self.report_state();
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
    fn get_move(&self, state: &GameState) -> Option<Move>;
}

/// How a candidate move looks to the player about to make it: how many
/// completions of the board still end in their favour, and the best determinant
/// they could still reach.
///
/// `best_det` is normalised to the mover's sign, so on both fields bigger is
/// better for whoever is to move and the ordering derives correctly. It is
/// `Digit::MIN` when no completion favours them at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct MoveScore {
    favourable: usize,
    best_det: Digit,
}

#[derive(Clone, Copy, Debug)]
struct MoveAnalysis {
    best_move: Move,
    best_score: MoveScore,
    worst_move: Move,
    worst_score: MoveScore,
}

impl MoveAnalysis {
    fn report(&self) {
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

struct BruteForce {
    memo: MemoTable,
}

impl BruteForce {
    fn new() -> Self {
        Self {
            memo: create_memo_table(),
        }
    }

    fn score_move(state: &GameState, memo: &MemoTable, (pos, num): Move) -> MoveScore {
        // Flips the sign of every determinant for the Negative player, so that
        // "favourable" and "best" mean the same thing for both sides.
        let sign = if state.is_pos_player_turn() { 1 } else { -1 };

        let mut mask = state.board;
        mask[pos] = num;

        let mut score = MoveScore {
            favourable: 0,
            best_det: Digit::MIN,
        };

        for (matrix, det) in memo.iter() {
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
    fn analyse(state: &GameState, memo: &MemoTable) -> Option<MoveAnalysis> {
        let scored: Vec<(Move, MoveScore)> = state
            .get_possible_moves()
            .into_par_iter()
            .map(|candidate| (candidate, Self::score_move(state, memo, candidate)))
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

impl Player for BruteForce {
    fn get_move(&self, state: &GameState) -> Option<Move> {
        Self::analyse(state, &self.memo).map(|analysis| analysis.best_move)
    }
}

/// Packs a board into the low 36 bits of a `u64`, four bits per cell.
fn board_key(board: &Board) -> u64 {
    board.iter().fold(0, |key, &n| (key << 4) | n as u64)
}

struct MinMax {
    table: DashMap<u64, Outcome>,
}

impl MinMax {
    fn new() -> Self {
        Self {
            table: DashMap::new(),
        }
    }

    /// Outcome of `board` under perfect play by both sides.
    ///
    /// Takes the board by value on the stack and undoes each move rather than
    /// cloning a `GameState` per node, since this is called tens of millions of
    /// times.
    fn solve(&self, board: &mut Board) -> Outcome {
        let filled = board.iter().filter(|&&x| x != 0).count();

        if filled == 9 {
            return Outcome::from_determinant(calculate_determinant(board));
        }

        let key = board_key(board);
        if let Some(cached) = self.table.get(&key) {
            return *cached;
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

struct Random {}

impl Player for Random {
    fn get_move(&self, state: &GameState) -> Option<Move> {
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

#[derive(Debug, Default)]
struct SimulationResults {
    played: usize,
    pos_wins: usize,
    neg_wins: usize,
    draws: usize,
}

impl SimulationResults {
    fn record(&mut self, outcome: Outcome) {
        self.played += 1;

        match outcome {
            Outcome::PositiveWins => self.pos_wins += 1,
            Outcome::NegativeWins => self.neg_wins += 1,
            Outcome::Draw => self.draws += 1,
        }
    }

    fn percentage(&self, wins: usize) -> f64 {
        if self.played == 0 {
            0.0
        } else {
            100.0 * wins as f64 / self.played as f64
        }
    }

    fn report(&self) {
        println!("\n=== Simulation Results ({} games) ===", self.played);
        println!(
            "Positive player wins: {} ({:.1}%)",
            self.pos_wins,
            self.percentage(self.pos_wins)
        );
        println!(
            "Negative player wins: {} ({:.1}%)",
            self.neg_wins,
            self.percentage(self.neg_wins)
        );
        println!("Draws: {} ({:.1}%)", self.draws, self.percentage(self.draws));
    }
}

fn play_game(positive: &dyn Player, negative: &dyn Player) -> GameState {
    let mut state = GameState::new([0; 9]);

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

fn run_simulation(games: usize, positive: &dyn Player, negative: &dyn Player) -> SimulationResults {
    let mut results = SimulationResults::default();

    println!("Running {} simulations...", games);

    for game in 1..=games {
        let state = play_game(positive, negative);

        if let Some(det) = state.get_determinant() {
            results.record(Outcome::from_determinant(det));
        }

        if game % 100 == 0 {
            println!(
                "Completed {} games - Pos: {}, Neg: {}, Draws: {}",
                game, results.pos_wins, results.neg_wins, results.draws
            );
        }
    }

    results
}

fn main() {
    // The permutation table costs ~10ms and 14MB to build, so the players are
    // created once here and shared by every game rather than rebuilt in the loop.
    let random = Random {};
    let brute_force = BruteForce::new();

    // Every one of the 81 opening moves leaves exactly 20008 favourable
    // completions, so the empty board tells us nothing. One digit placed is
    // enough to spread the scores out.
    let opening = GameState::new([0, 0, 0, 0, 7, 0, 0, 0, 0]);
    opening.report_state();
    BruteForce::analyse(&opening, &brute_force.memo)
        .expect("the board is not full")
        .report();

    run_simulation(10000, &random, &brute_force).report();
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

    /// Lets `player` take both sides until the board is full.
    fn play_out(player: &dyn Player, mut state: GameState) -> GameState {
        while !state.is_game_over() {
            let Some((pos, num)) = player.get_move(&state) else {
                break;
            };
            state = state.make_move(pos, num);
        }

        state
    }

    /// The worst move used to be whichever candidate was scored first, because
    /// the comparison that was meant to find it could never fire.
    #[test]
    fn test_bruteforce_worst_move_is_actually_the_worst() {
        let memo = create_memo_table();
        let state = GameState::new([0, 0, 0, 0, 7, 0, 0, 0, 0]);
        let analysis = BruteForce::analyse(&state, &memo).unwrap();

        assert_ne!(analysis.best_move, analysis.worst_move);
        assert!(analysis.worst_score < analysis.best_score);

        for candidate in state.get_possible_moves() {
            let score = BruteForce::score_move(&state, &memo, candidate);
            assert!(score >= analysis.worst_score, "{candidate:?} scores lower");
            assert!(score <= analysis.best_score, "{candidate:?} scores higher");
        }
    }

    #[test]
    fn test_bruteforce_analyse_is_none_on_a_full_board() {
        let memo = create_memo_table();
        let state = GameState::new([1, 2, 3, 4, 5, 6, 7, 8, 9]);
        assert!(BruteForce::analyse(&state, &memo).is_none());
    }

    #[test]
    fn test_bruteforce_self_play_from_centre_7() {
        let player = BruteForce::new();
        let state = play_out(&player, GameState::new([0, 0, 0, 0, 7, 0, 0, 0, 0]));
        state.report_state();
        // BruteForce only counts favourable completions, so it is not perfect,
        // but here it does reach the outcome perfect play gives.
        assert_eq!(
            Outcome::from_determinant(state.get_determinant().unwrap()),
            Outcome::PositiveWins
        );
    }

    #[test]
    fn test_minmax_self_play_from_centre_7() {
        let player = MinMax::new();
        let state = play_out(&player, GameState::new([0, 0, 0, 0, 7, 0, 0, 0, 0]));
        state.report_history();
        assert_eq!(
            Outcome::from_determinant(state.get_determinant().unwrap()),
            Outcome::PositiveWins
        );
    }

    /// Negative moves first here and still cannot stop Positive.
    #[test]
    fn test_minmax_solves_centre_7() {
        let mut board = [0, 0, 0, 0, 7, 0, 0, 0, 0];
        assert_eq!(MinMax::new().solve(&mut board), Outcome::PositiveWins);
    }

    #[test]
    fn test_minmax_solves_empty_board() {
        let mut board = [0; 9];
        assert_eq!(MinMax::new().solve(&mut board), Outcome::PositiveWins);
    }

    #[test]
    fn test_minmax_solve_leaves_board_untouched() {
        let mut board = [1, 2, 3, 4, 5, 6, 0, 0, 0];
        MinMax::new().solve(&mut board);
        assert_eq!(board, [1, 2, 3, 4, 5, 6, 0, 0, 0]);
    }

    /// Two cells and the digits 7 and 8 are left, so there are only two
    /// completions: 7 then 8 gives det -9, 8 then 7 gives det 0. Negative moves
    /// first and has to take the win rather than the draw.
    #[test]
    fn test_minmax_end2() {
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
    fn test_minmax_end3() {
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
    fn test_minmax_solve_matches_endgame() {
        let mut board = [1, 2, 3, 4, 5, 6, 0, 9, 0];
        assert_eq!(MinMax::new().solve(&mut board), Outcome::PositiveWins);
    }

    /// Negative to move must pick the move that is worst for Positive, not the
    /// best one. Regression test for the search picking a losing move here.
    #[test]
    fn test_minmax_negative_does_not_hand_over_the_win() {
        let state = GameState::new([2, 0, 9, 6, 5, 0, 0, 0, 7]);
        assert!(!state.is_pos_player_turn(), "Negative should be to move");

        let player = MinMax::new();
        let (pos, num) = player.get_move(&state).unwrap();

        let mut board = state.board;
        board[pos] = num;
        assert_eq!(player.solve(&mut board), Outcome::NegativeWins);
    }
}
