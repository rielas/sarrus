use itertools::Itertools;
use std::cmp::Ordering;

pub type Digit = i32;
pub type Move = (usize, Digit);
pub type Board = [Digit; 9];

/// How a finished game turned out, always from the Positive player's point of
/// view. Ordered so that `max` favours Positive and `min` favours Negative.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Outcome {
    NegativeWins,
    Draw,
    PositiveWins,
}

impl Outcome {
    pub fn from_determinant(det: Digit) -> Self {
        match det.cmp(&0) {
            Ordering::Greater => Outcome::PositiveWins,
            Ordering::Less => Outcome::NegativeWins,
            Ordering::Equal => Outcome::Draw,
        }
    }
}

pub fn calculate_determinant(data: &[Digit]) -> Digit {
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

/// Packs a board into the low 36 bits of a `u64`, four bits per cell.
pub fn board_key(board: &Board) -> u64 {
    board.iter().fold(0, |key, &n| (key << 4) | n as u64)
}

pub fn get_emoji(number: Digit) -> String {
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
pub struct GameState {
    pub board: Board,
    moves_made: Vec<Move>,
}

impl GameState {
    pub fn new(board: Board) -> Self {
        let non_zero = board
            .iter()
            .filter(|&&x| x != 0)
            .cloned()
            .collect::<Vec<Digit>>();
        assert!(
            non_zero.iter().all(|&x| (1..=9).contains(&x)),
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

    pub fn is_game_over(&self) -> bool {
        self.board.iter().all(|&x| x != 0)
    }

    pub fn is_pos_player_turn(&self) -> bool {
        self.board.iter().filter(|&&x| x != 0).count() % 2 == 0
    }

    pub fn get_determinant(&self) -> Option<Digit> {
        if self.board.contains(&0) {
            return None;
        }

        Some(calculate_determinant(&self.board))
    }

    pub fn make_move(&self, position: usize, number: Digit) -> GameState {
        assert!(
            self.board[position] == 0,
            "position {position} is already taken"
        );
        assert!(
            !self.board.contains(&number),
            "{number} has already been placed"
        );

        let mut new_state = self.clone();
        new_state.board[position] = number;
        new_state.moves_made.push((position, number));
        new_state
    }

    pub fn left_numbers(&self) -> Vec<Digit> {
        (1..=9).filter(|n| !self.board.contains(n)).collect()
    }

    pub fn get_possible_moves(&self) -> Vec<Move> {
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

    pub fn report_state(&self) {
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

    pub fn report_history(&self) {
        println!("Game History:");

        let initial_pieces = self.board.iter().filter(|&&x| x != 0).count() - self.moves_made.len();
        let first_move_is_positive = initial_pieces.is_multiple_of(2);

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_determinant() {
        let matrix = [1, 2, 3, 4, 5, 6, 7, 8, 9];
        assert_eq!(calculate_determinant(&matrix), 0);
    }

    #[test]
    fn test_outcome_reads_from_the_positive_players_side() {
        assert_eq!(Outcome::from_determinant(412), Outcome::PositiveWins);
        assert_eq!(Outcome::from_determinant(-412), Outcome::NegativeWins);
        assert_eq!(Outcome::from_determinant(0), Outcome::Draw);
        assert!(Outcome::PositiveWins > Outcome::Draw);
        assert!(Outcome::Draw > Outcome::NegativeWins);
    }

    #[test]
    fn test_board_key_is_unique_per_board() {
        assert_ne!(
            board_key(&[1, 2, 3, 4, 5, 6, 7, 8, 9]),
            board_key(&[1, 2, 3, 4, 5, 6, 7, 9, 8])
        );
        assert_ne!(board_key(&[0; 9]), board_key(&[0, 0, 0, 0, 7, 0, 0, 0, 0]));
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
    #[should_panic(expected = "has already been placed")]
    fn test_make_move_rejects_a_repeated_digit() {
        GameState::new([1, 0, 0, 0, 0, 0, 0, 0, 0]).make_move(1, 1);
    }

    #[test]
    #[should_panic(expected = "is already taken")]
    fn test_make_move_rejects_an_occupied_position() {
        GameState::new([1, 0, 0, 0, 0, 0, 0, 0, 0]).make_move(0, 2);
    }
}
