//! What to play, and why.
//!
//! [`MinMax`] answers the first half exactly and says nothing about the second,
//! and it goes quiet altogether once every move loses — which is the position a
//! person is in whenever they take Negative from an empty board. [`Analyst`]
//! puts three things the crate already knows side by side for every legal move:
//! its value under perfect play, how much room that leaves the opponent, and how
//! many of the boards still reachable finish in the mover's favour. Ranked in
//! that order, there is always advice to give, and [`explain`] turns the numbers
//! behind the chosen move into sentences.

use std::cmp::Reverse;

use crate::board::{Board, Digit, GameState, Move, Outcome};
use crate::players::sarrus::{
    MINUS, PLUS, cell_name, estimate, line_name, minus_line_of, plus_line_of,
};
use crate::players::{BruteForce, MinMax, WINNING_OPENINGS};

/// A result from the point of view of whoever is about to move, so that bigger
/// is better for them whichever side they are. [`Outcome`] always reads from
/// Positive's side, which is the wrong way round half the time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Verdict {
    Loss,
    Draw,
    Win,
}

impl Verdict {
    pub fn of(outcome: Outcome, positive_to_move: bool) -> Self {
        match (outcome, positive_to_move) {
            (Outcome::PositiveWins, true) | (Outcome::NegativeWins, false) => Verdict::Win,
            (Outcome::NegativeWins, true) | (Outcome::PositiveWins, false) => Verdict::Loss,
            (Outcome::Draw, _) => Verdict::Draw,
        }
    }

    /// The same result seen from the other side of the board.
    pub fn mirrored(self) -> Self {
        match self {
            Verdict::Win => Verdict::Loss,
            Verdict::Loss => Verdict::Win,
            Verdict::Draw => Verdict::Draw,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Verdict::Win => "win",
            Verdict::Draw => "draw",
            Verdict::Loss => "loss",
        }
    }
}

/// Everything known about one legal move.
#[derive(Clone, Copy, Debug)]
pub struct MoveReport {
    pub mv: Move,
    /// The move's value under perfect play, for the side making it.
    pub verdict: Verdict,
    /// How many of the opponent's replies achieve the best they can still get.
    ///
    /// Fewer is better whatever the verdict: on a losing move it counts the
    /// refutations they have to find, on a drawing move the replies that hold
    /// the draw, and on a winning move it is every reply they have, because
    /// none of them helps.
    pub refutations: usize,
    pub replies: usize,
    /// How many completions still reachable finish in the mover's favour, from
    /// [`BruteForce`]. Independent of the verdict: it says what happens when the
    /// opponent is not perfect.
    pub favourable: usize,
    pub completions: usize,
    /// The Sarrus estimate after the move, signed for the mover. What the move
    /// looks worth to a person counting lines.
    pub estimate: Digit,
}

impl MoveReport {
    pub fn cell(&self) -> usize {
        self.mv.0
    }

    pub fn digit(&self) -> Digit {
        self.mv.1
    }

    /// Share of still-reachable boards that finish in the mover's favour.
    pub fn favourable_share(&self) -> f64 {
        if self.completions == 0 {
            0.0
        } else {
            self.favourable as f64 / self.completions as f64
        }
    }
}

/// Every legal move in a position, ranked.
#[derive(Clone, Debug)]
pub struct Analysis {
    pub positive_to_move: bool,
    /// The value of the position itself, which is the best move's value.
    pub verdict: Verdict,
    /// Best first. Ties fall to the lowest cell and then the lowest digit.
    pub moves: Vec<MoveReport>,
    /// A move that looks *better* than the best one by counting lines and is in
    /// fact worse — the mistake the position invites.
    ///
    /// Strictly better, because a tie means the estimate cannot tell the two
    /// apart and so is not tempting anyone. On move one it never fires: the
    /// estimate is identically zero across all 81 openings, which makes it as
    /// blind there as [`BruteForce`]'s count is.
    pub trap: Option<Move>,
}

impl Analysis {
    pub fn best(&self) -> &MoveReport {
        self.moves
            .first()
            .expect("an analysis is only built for a position with legal moves")
    }

    pub fn report(&self, mv: Move) -> Option<&MoveReport> {
        self.moves.iter().find(|r| r.mv == mv)
    }

    pub fn count(&self, verdict: Verdict) -> usize {
        self.moves.iter().filter(|r| r.verdict == verdict).count()
    }

    /// The best move available in `cell`, which is what a square of the heatmap
    /// stands for. `None` once the cell is filled.
    pub fn best_in_cell(&self, cell: usize) -> Option<&MoveReport> {
        self.moves.iter().find(|r| r.cell() == cell)
    }

    pub fn mover(&self) -> &'static str {
        side(self.positive_to_move)
    }

    pub fn opponent(&self) -> &'static str {
        side(!self.positive_to_move)
    }
}

fn side(positive: bool) -> &'static str {
    if positive { "Positive" } else { "Negative" }
}

/// How many of Negative's 64 replies still avoid a Positive win, after each
/// opening digit that loses. The five winning digits leave none.
///
/// These are here so that move one costs no search: solving all 81 openings is
/// the most expensive thing the solver ever does, and it has already been done.
/// `test_the_opening_shortcut_matches_the_solver` checks them against it.
const OPENING_REFUTATIONS: [(Digit, usize); 4] = [(1, 6), (2, 4), (3, 2), (9, 4)];

/// Ranks every legal move, on either side, in any position.
#[derive(Default)]
pub struct Analyst {
    solver: MinMax,
    counter: BruteForce,
}

impl Analyst {
    pub fn new() -> Self {
        Self {
            solver: MinMax::new(),
            counter: BruteForce::new(),
        }
    }

    pub fn solver(&self) -> &MinMax {
        &self.solver
    }

    /// `None` once the board is full.
    pub fn analyse(&self, state: &GameState) -> Option<Analysis> {
        if state.is_game_over() {
            return None;
        }

        let positive_to_move = state.is_pos_player_turn();
        let filled = state.board.iter().filter(|&&x| x != 0).count();
        let opening = filled == 0;

        // After the move: this many empty cells, the same number of digits left,
        // and so this many replies and this many completions.
        let left = 8 - filled;
        let replies = left * left;
        let completions: usize = (1..=left).product();

        let mut moves: Vec<MoveReport> = self
            .counter
            .score_all(state)
            .into_iter()
            .map(|(mv, score)| {
                let (pos, num) = mv;
                let mut after = state.board;
                after[pos] = num;

                let (verdict, refutations) = if opening {
                    self.opening_report(num, replies)
                } else {
                    self.solved_report(&mut after, positive_to_move)
                };

                let sign = if positive_to_move { 1 } else { -1 };

                MoveReport {
                    mv,
                    verdict,
                    refutations,
                    replies,
                    favourable: score.favourable,
                    completions,
                    estimate: sign * estimate(&after),
                }
            })
            .collect();

        // Value first, then how hard the opponent's job is, then how forgiving
        // the move is against an opponent who is not perfect, then how it looks
        // to a person. `sort_by` is stable, so ties keep `get_possible_moves`
        // order: lowest cell, then lowest digit.
        moves.sort_by(|a, b| {
            let key =
                |r: &MoveReport| (r.verdict, Reverse(r.refutations), r.favourable, r.estimate);
            key(b).cmp(&key(a))
        });

        let verdict = moves[0].verdict;
        let looks_best = moves[0].estimate;

        // Only a move that looks better than the best one is a trap. A losing
        // move that also looks bad is just a bad move, and one the estimate
        // rates identically is not tempting anyone either way.
        let trap = moves
            .iter()
            .filter(|r| r.verdict < verdict && r.estimate > looks_best)
            .max_by_key(|r| r.estimate)
            .map(|r| r.mv);

        Some(Analysis {
            positive_to_move,
            verdict,
            moves,
            trap,
        })
    }

    /// Move one, from what solving all 81 openings already established: only the
    /// digit matters, and these are the digits.
    fn opening_report(&self, digit: Digit, replies: usize) -> (Verdict, usize) {
        if WINNING_OPENINGS.contains(&digit) {
            // Negative is lost, so every reply they have still loses.
            (Verdict::Win, replies)
        } else {
            let refutations = OPENING_REFUTATIONS
                .iter()
                .find(|&&(d, _)| d == digit)
                .map(|&(_, n)| n)
                .expect("a digit that does not win the opening loses it");
            (Verdict::Loss, refutations)
        }
    }

    /// The value of `after`, and how many of the opponent's replies hold the
    /// best they can get. Every one of those replies is in the transposition
    /// table by the time it is asked for, so counting them is lookups.
    fn solved_report(&self, after: &mut Board, positive_to_move: bool) -> (Verdict, usize) {
        let verdict = Verdict::of(self.solver.solve(after), positive_to_move);

        let opponent = !positive_to_move;
        let replies = GameState::new(*after).get_possible_moves();

        // The last move is ours, so the opponent has nothing left to answer with.
        if replies.is_empty() {
            return (verdict, 0);
        }

        let held: Vec<Verdict> = replies
            .iter()
            .map(|&(pos, num)| {
                after[pos] = num;
                let reply = Verdict::of(self.solver.solve(after), opponent);
                after[pos] = 0;
                reply
            })
            .collect();

        let best = *held.iter().max().expect("replies is not empty");
        (verdict, held.iter().filter(|&&v| v == best).count())
    }
}

/// The line a digit lands on, written out with the cells still empty left blank.
fn line_terms(board: &Board, line: &[usize; 3]) -> String {
    line.iter()
        .map(|&c| {
            if board[c] == 0 {
                "_".to_string()
            } else {
                board[c].to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" × ")
}

/// The digits already on `line`, ignoring `except`.
fn placed_on(board: &Board, line: &[usize; 3], except: usize) -> Vec<Digit> {
    line.iter()
        .filter(|&&c| c != except && board[c] != 0)
        .map(|&c| board[c])
        .collect()
}

fn list(digits: &[Digit]) -> String {
    match digits {
        [] => String::new(),
        [only] => only.to_string(),
        [a, b] => format!("{a} and {b}"),
        _ => digits
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<_>>()
            .join(", "),
    }
}

/// Why `mv` is worth playing in `board`, in sentences.
///
/// Every claim comes from a number in `analysis`: the verdict and the counts
/// from the solver, the shape of the position from Sarrus' rule. Nothing here
/// is an estimate except where it says so.
pub fn explain(analysis: &Analysis, mv: Move, board: &Board) -> Vec<String> {
    let Some(report) = analysis.report(mv) else {
        return Vec::new();
    };

    let (pos, digit) = mv;
    let mover = analysis.mover();
    let opponent = analysis.opponent();
    let cell = cell_name(pos);
    let mut out = Vec::new();

    if board.iter().all(|&x| x == 0) {
        out.push(
            "Only the digit matters on move one. Row and column 3-cycles are even \
             permutations, so they leave the determinant alone while mapping any cell onto \
             any other — every cell is the same move."
                .to_string(),
        );
        out.push(if WINNING_OPENINGS.contains(&digit) {
            format!(
                "Opening 4, 5, 6, 7 or 8 wins; 1, 2, 3 and 9 lose outright. {digit} is one \
                 of the 45 openings that win."
            )
        } else {
            format!(
                "Opening 4, 5, 6, 7 or 8 wins; 1, 2, 3 and 9 lose outright. {digit} is one \
                 of the 36 that lose, and no play afterwards recovers it against a perfect \
                 opponent."
            )
        });
        out.push(
            "9 is the trap, because \"bigger is better\" is exactly what an opponent guesses. \
             Counting cannot see any of this: all 81 openings leave exactly 20008 \
             favourable completions of 40320, so the metric rates the winning and the \
             losing moves identically."
                .to_string(),
        );
        return out;
    }

    // The verdict, and how lonely it is.
    let total = analysis.moves.len();
    let sharing = analysis.count(report.verdict);
    let only_move = total == 1;

    out.push(match report.verdict {
        _ if only_move => format!(
            "{digit} at {cell} is the only move left, and it is a {} for {mover}.",
            report.verdict.name()
        ),
        Verdict::Win if sharing == total => format!(
            "{digit} at {cell} wins for {mover}, and so does every other move here — all \
             {total} of them. This is the one that leaves {opponent} the least to hope for."
        ),
        Verdict::Win => format!(
            "{digit} at {cell} wins for {mover} with perfect play. {} of the {total} legal \
             moves here do; the other {} throw it away.",
            sharing,
            total - sharing
        ),
        Verdict::Draw => format!(
            "{digit} at {cell} holds the draw, which is the most {mover} can still get. {} \
             of the {total} legal moves do; the rest lose.",
            sharing + analysis.count(Verdict::Win)
        ),
        Verdict::Loss => format!(
            "Every one of the {total} legal moves here loses against perfect play. {digit} \
             at {cell} is the one that leaves {opponent} the least room."
        ),
    });

    // How much room that leaves the opponent.
    if report.replies > 0 {
        let (held, replies) = (report.refutations, report.replies);
        // Every branch below that uses this is guarded by `replies == 1` first.
        let theirs = format!("{opponent}'s {replies} replies");

        out.push(match report.verdict {
            Verdict::Win if replies == 1 => {
                format!("After it {opponent} has one reply left, and it loses too.")
            }
            Verdict::Win => {
                format!("After it {opponent} has {replies} replies and every one still loses.")
            }
            Verdict::Draw if replies == 1 => {
                format!("After it {opponent} has one reply left, and it holds the draw.")
            }
            Verdict::Draw if held == replies => {
                format!("Every one of {theirs} holds the draw, so there is nothing to set up.")
            }
            Verdict::Draw => format!(
                "Only {held} of {theirs} hold the draw; the other {} hand {mover} the win.",
                replies - held
            ),
            Verdict::Loss if replies == 1 => format!(
                "After it {opponent} has one reply left, and it wins — there is nothing to \
                 set them a problem with."
            ),
            Verdict::Loss if held == replies => format!(
                "It does not make {opponent} work for it: every one of {theirs} still wins."
            ),
            Verdict::Loss => format!(
                "Only {held} of {theirs} still win. Anything else lets {mover} back in, so \
                 {opponent} has to find the move rather than stumble on it."
            ),
        });
    }

    // What the digit does to the two lines it sits on.
    let plus = &PLUS[plus_line_of(pos)];
    let minus = &MINUS[minus_line_of(pos)];
    let (gain, cost, gain_sign, cost_sign) = if analysis.positive_to_move {
        (plus, minus, "+", "-")
    } else {
        (minus, plus, "-", "+")
    };

    let mut after = *board;
    after[pos] = digit;

    out.push(format!(
        "{cell} lies on {gain_sign} line {} and {cost_sign} line {} — every cell lies on \
         exactly one of each, so the {digit} does one thing for {mover} and one against. \
         They now read {} and {}.",
        line_name(gain),
        line_name(cost),
        line_terms(&after, gain),
        line_terms(&after, cost),
    ));

    let helping = placed_on(&after, gain, pos);
    let hurting = placed_on(&after, cost, pos);

    if let Some(&small) = hurting.iter().find(|&&d| d <= 3) {
        out.push(format!(
            "The line it costs is already poisoned by the {small}, so a big digit is nearly \
             free there — one small digit is enough to kill a line's product."
        ));
    } else if let Some(&big) = hurting.iter().find(|&&d| d >= 7) {
        out.push(format!(
            "The {big} already on that line is the cost, though: a big digit on the line \
             {mover} is subtracting is worth hundreds to {opponent}."
        ));
    } else if hurting.is_empty() {
        out.push(format!(
            "Nothing is on the line it costs yet, so the damage is still {mover}'s to \
             control — dump a 1, 2 or 3 there next."
        ));
    }

    let big_on_gain: Vec<Digit> = gain.iter().map(|&c| after[c]).filter(|&d| d >= 7).collect();
    let helpful: Vec<Digit> = helping.into_iter().filter(|&d| d >= 4).collect();

    if big_on_gain.len() >= 2 {
        out.push(format!(
            "That puts {} on one {gain_sign} line. The best board in the game, determinant \
             412, is what this looks like when it goes perfectly: 7, 8 and 9 all on one line.",
            list(&big_on_gain),
        ));
    } else if !helpful.is_empty() {
        out.push(format!(
            "It multiplies into a line already holding {}.",
            list(&helpful)
        ));
    }

    // The mistake the position invites.
    if let Some((trap_pos, trap_digit)) = analysis.trap
        && (trap_pos, trap_digit) != mv
        && let Some(trap) = analysis.report(analysis.trap.expect("just matched"))
    {
        out.push(format!(
            "The move that looks strongest by counting lines is {trap_digit} at {}, and it \
             is a {}.",
            cell_name(trap_pos),
            trap.verdict.name(),
        ));
    }

    // And what happens if the opponent is not perfect.
    out.push(if report.completions == 1 {
        format!(
            "One board is still reachable, and it {} in {mover}'s favour.",
            if report.favourable == 1 {
                "finishes"
            } else {
                "does not finish"
            }
        )
    } else {
        format!(
            "Of the {} boards still reachable, {} ({:.0}%) finish in {mover}'s favour. The \
             verdict above assumes {opponent} plays perfectly; this is what is left if they \
             do not.",
            report.completions,
            report.favourable,
            100.0 * report.favourable_share(),
        )
    });

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::players::Player;

    #[test]
    fn test_verdict_reads_from_the_mover_side() {
        assert_eq!(Verdict::of(Outcome::PositiveWins, true), Verdict::Win);
        assert_eq!(Verdict::of(Outcome::PositiveWins, false), Verdict::Loss);
        assert_eq!(Verdict::of(Outcome::NegativeWins, false), Verdict::Win);
        assert_eq!(Verdict::of(Outcome::Draw, true), Verdict::Draw);
        assert!(Verdict::Win > Verdict::Draw);
        assert!(Verdict::Draw > Verdict::Loss);
        assert_eq!(Verdict::Win.mirrored(), Verdict::Loss);
        assert_eq!(Verdict::Draw.mirrored(), Verdict::Draw);
    }

    #[test]
    fn test_none_on_a_full_board() {
        let analyst = Analyst::new();
        assert!(
            analyst
                .analyse(&GameState::new([1, 2, 3, 4, 5, 6, 7, 8, 9]))
                .is_none()
        );
    }

    /// Move one is answered from what the openings example already proved, so
    /// the most expensive search in the game never runs in a live position.
    #[test]
    fn test_the_opening_costs_no_search() {
        let analyst = Analyst::new();
        let analysis = analyst.analyse(&GameState::new([0; 9])).unwrap();

        assert_eq!(analyst.solver().cached_positions(), 0, "the solver ran");
        assert_eq!(analysis.moves.len(), 81);
        assert_eq!(analysis.verdict, Verdict::Win);
        assert!(WINNING_OPENINGS.contains(&analysis.best().digit()));
        assert_eq!(analysis.count(Verdict::Win), 45);
        assert_eq!(analysis.count(Verdict::Loss), 36);
        assert_eq!(analysis.count(Verdict::Draw), 0);
    }

    /// Counting lines is blind on move one in the same way counting completions
    /// is: every opening leaves the estimate at exactly zero, because the cell
    /// is on one `+` line and one `-` line and the two terms cancel. So there is
    /// no trap to name — the warning about the 9 is a proven fact stated
    /// outright, not something the estimate could have found.
    #[test]
    fn test_no_estimate_can_tell_the_openings_apart() {
        let analyst = Analyst::new();
        let analysis = analyst.analyse(&GameState::new([0; 9])).unwrap();

        for report in &analysis.moves {
            assert_eq!(report.estimate, 0, "{:?} stood out", report.mv);
        }
        assert!(
            analysis.trap.is_none(),
            "nothing looks better than anything"
        );

        let sentences = explain(&analysis, analysis.best().mv, &[0; 9]);
        assert!(
            sentences.iter().any(|s| s.contains("9 is the trap")),
            "the 9 still has to be called out: {sentences:?}"
        );
    }

    /// And answering it from a constant has to give what searching would give.
    /// This is the slow test: it solves all 81 openings for real.
    #[test]
    fn test_the_opening_shortcut_matches_the_solver() {
        let analyst = Analyst::new();
        let empty = GameState::new([0; 9]);
        let shortcut = analyst.analyse(&empty).unwrap();

        for report in &shortcut.moves {
            let (pos, num) = report.mv;
            let mut after = empty.board;
            after[pos] = num;
            let (verdict, refutations) = analyst.solved_report(&mut after, true);

            assert_eq!(verdict, report.verdict, "{:?} value", report.mv);
            assert_eq!(
                refutations, report.refutations,
                "{:?} refutations",
                report.mv
            );
        }
    }

    /// Every verdict has to be the one the solver gives for that child directly.
    #[test]
    fn test_verdicts_match_the_solver() {
        let analyst = Analyst::new();

        for board in [
            [0, 0, 0, 0, 7, 0, 0, 0, 0],
            [2, 0, 9, 6, 5, 0, 0, 0, 7],
            [1, 0, 4, 0, 6, 2, 0, 0, 7],
            [1, 2, 3, 4, 5, 6, 0, 0, 0],
        ] {
            let state = GameState::new(board);
            let positive = state.is_pos_player_turn();
            let analysis = analyst.analyse(&state).unwrap();

            assert_eq!(analysis.moves.len(), state.get_possible_moves().len());

            for report in &analysis.moves {
                let (pos, num) = report.mv;
                let mut after = state.board;
                after[pos] = num;
                assert_eq!(
                    report.verdict,
                    Verdict::of(analyst.solver().solve(&mut after), positive),
                    "{board:?} at {:?}",
                    report.mv
                );
            }
        }
    }

    /// The whole point of ranking: the recommendation must never give away a
    /// result that was still available. Mirrors the same check on `MinMax`.
    #[test]
    fn test_the_recommendation_never_throws_the_position_away() {
        let analyst = Analyst::new();

        for board in [
            [2, 0, 9, 6, 5, 0, 0, 0, 7],
            [9, 5, 6, 3, 0, 0, 8, 0, 0],
            [1, 0, 4, 0, 6, 2, 0, 0, 7],
            [0, 1, 7, 3, 0, 4, 0, 8, 0],
            [1, 2, 3, 4, 5, 6, 0, 0, 0],
        ] {
            let state = GameState::new(board);
            let positive = state.is_pos_player_turn();
            let mut before = state.board;
            let value = Verdict::of(analyst.solver().solve(&mut before), positive);

            let analysis = analyst.analyse(&state).unwrap();
            assert_eq!(analysis.verdict, value, "{board:?}: misread the position");
            assert_eq!(analysis.best().verdict, value, "{board:?}: gave it away");
        }
    }

    /// On the losing side the ranking has nothing to choose between values, so
    /// it has to choose on how hard the opponent's job is. After Positive opens
    /// 3 — the worst of the four losing digits — Negative has exactly two
    /// replies that win, and the recommendation must be one of them.
    #[test]
    fn test_the_losing_side_is_told_which_move_is_hardest_to_answer() {
        let analyst = Analyst::new();
        let opened = GameState::new([0, 0, 0, 0, 3, 0, 0, 0, 0]);

        let analysis = analyst.analyse(&opened).unwrap();
        assert!(!analysis.positive_to_move, "Negative should be to move");
        assert_eq!(analysis.verdict, Verdict::Win);
        assert_eq!(analysis.count(Verdict::Win), 2, "the two saving replies");

        // And from the other side of the same fact: Positive opening 3 is told
        // it loses, and told that only two answers punish it.
        let empty = analyst.analyse(&GameState::new([0; 9])).unwrap();
        let three = empty
            .moves
            .iter()
            .find(|r| r.mv == (4, 3))
            .expect("every opening is reported");
        assert_eq!(three.verdict, Verdict::Loss);
        assert_eq!(three.refutations, 2);
    }

    /// A move that both loses and looks worse than the best one is not a trap,
    /// so the opening — where every move looks identical to the counting metric
    /// but 36 of them lose — is where one must be found.
    #[test]
    fn test_the_trap_is_a_move_that_looks_good_and_is_not() {
        let analyst = Analyst::new();

        for board in [[0, 0, 0, 0, 7, 0, 0, 0, 0], [1, 0, 4, 0, 6, 2, 0, 0, 7]] {
            let state = GameState::new(board);
            let analysis = analyst.analyse(&state).unwrap();

            if let Some(trap) = analysis.trap {
                let report = analysis.report(trap).expect("the trap is a legal move");
                assert!(
                    report.verdict < analysis.verdict,
                    "{board:?}: not a mistake"
                );
                assert!(
                    report.estimate > analysis.best().estimate,
                    "{board:?}: does not look tempting"
                );
            }
        }
    }

    /// The heatmap reads one square per cell, so every empty cell needs a best
    /// move and every filled one needs none.
    #[test]
    fn test_every_empty_cell_has_a_best_move() {
        let analyst = Analyst::new();
        let board = [1, 0, 4, 0, 6, 2, 0, 0, 7];
        let analysis = analyst.analyse(&GameState::new(board)).unwrap();

        for (cell, &value) in board.iter().enumerate() {
            match analysis.best_in_cell(cell) {
                Some(report) => {
                    assert_eq!(value, 0, "cell {cell} is filled");
                    // `moves` is ranked, so the first hit in a cell is its best.
                    let best = analysis
                        .moves
                        .iter()
                        .filter(|r| r.cell() == cell)
                        .map(|r| r.verdict)
                        .max()
                        .unwrap();
                    assert_eq!(report.verdict, best, "cell {cell} is not showing its best");
                }
                None => assert_ne!(value, 0, "cell {cell} is empty"),
            }
        }
    }

    #[test]
    fn test_explaining_a_move_that_is_not_legal_says_nothing() {
        let analyst = Analyst::new();
        let board = [1, 0, 4, 0, 6, 2, 0, 0, 7];
        let analysis = analyst.analyse(&GameState::new(board)).unwrap();

        assert!(
            explain(&analysis, (0, 3), &board).is_empty(),
            "cell is taken"
        );
        assert!(explain(&analysis, (1, 6), &board).is_empty(), "6 is placed");
    }

    /// Every position on a full game gets sentences, on both sides, and they
    /// name the move they are about.
    #[test]
    fn test_every_position_in_a_game_can_be_explained() {
        let analyst = Analyst::new();
        let mut state = GameState::new([0; 9]);

        while !state.is_game_over() {
            let analysis = analyst.analyse(&state).unwrap();
            let best = analysis.best().mv;
            let sentences = explain(&analysis, best, &state.board);

            assert!(!sentences.is_empty(), "{:?} explained nothing", state.board);
            assert!(
                sentences.iter().all(|s| s.ends_with('.')),
                "{:?} produced a fragment: {sentences:?}",
                state.board
            );
            assert!(
                sentences.iter().any(|s| s.contains(&best.1.to_string())),
                "{:?} does not name the digit it recommends: {sentences:?}",
                state.board,
            );

            state = state.make_move(best.0, best.1);
        }

        assert!(state.get_determinant().unwrap() > 0, "Positive should win");
    }

    /// Following the recommendation from an empty board has to beat perfect
    /// defence, because the recommendation is perfect play plus a tie-break.
    #[test]
    fn test_following_the_recommendation_beats_minmax() {
        let analyst = Analyst::new();
        let defender = MinMax::new();
        let mut state = GameState::new([0; 9]);

        while !state.is_game_over() {
            let mv = if state.is_pos_player_turn() {
                analyst.analyse(&state).unwrap().best().mv
            } else {
                defender.get_move(&state).unwrap()
            };
            state = state.make_move(mv.0, mv.1);
        }

        state.report_history();
        assert!(state.get_determinant().unwrap() > 0);
    }
}
