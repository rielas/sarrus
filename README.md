# matrix

The determinant game. Two players fill a 3x3 matrix by alternately placing the
digits 1 to 9, each used exactly once. **Positive** wants the determinant of the
finished matrix to be greater than zero, **Negative** wants it less than zero.
A determinant of exactly zero is a draw.

Positive moves first, and on every turn a player chooses both which empty cell
to fill and which unused digit to put in it — so the opening has 81 legal moves.

## The answer

**Positive wins with perfect play**, from an empty board and from a lone 7 in
the centre alike. `MinMax` proves it in about 0.3s:

```
cargo test --release
```

The game has 17,209,234 reachable non-terminal positions, small enough to hold
the whole solved game in memory, so nothing here is a heuristic estimate.

## The opening

Positive wins, but only after opening correctly — **36 of the 81 opening moves
lose outright**. Solving each of them (`cargo run --release --example openings`,
about 3s) splits them cleanly:

|  | openings | value |
|---|---|---|
| digit 4, 5, 6, 7 or 8 | 45 | Positive wins |
| digit 1, 2, 3 or 9 | 36 | Negative wins |

No draws, and **the cell makes no difference at all** — only the digit does. Row
and column 3-cycles are even permutations, so they leave the determinant
untouched, and between them they map any cell onto any other. There is no
corner/edge/centre theory in this game.

The win is not delicate. After any of the five good digits, none of Negative's
64 replies avoids a Positive win. After a bad one it is Negative who must be
precise: opening with a 1, 2, 3 or 9 leaves only 6, 4, 2 and 4 saving replies
respectively, so a wrong opening is usually survivable against an imperfect
opponent — and never against `MinMax`.

Worth knowing because `BruteForce` cannot see any of this: every one of the 81
openings leaves exactly 20008 favourable completions, so its counting metric
rates the losing moves and the winning moves identically. The opening is the
sharpest decision in the game and the one place that metric is blind.

## Engines

All implement the `Player` trait.

| | approach | cost | plays |
|---|---|---|---|
| `MinMax` | searches to the end, caching each board's outcome in a transposition table | ~0.3s for the full game, then instant | perfectly |
| `BruteForce` | counts how many of the 9! full boards still reachable from a move end in the mover's favour | ~10ms table build, ~50ms per opening move | well, not perfectly — it assumes the opponent plays uniformly at random |
| `Opening<P>` | plays a known winning first move, then delegates to `P` | free | as `P` does, minus its opening blunder |

`Opening` is worth having because the tie at move one has to be broken on
something, and `BruteForce` breaks it on the best determinant still reachable —
which lands it on a 1, losing the game before it has begun. `Opening::new(BruteForce::new())`
is the same engine without that one move. It fixes nothing after it.

`MinMax` stops expanding a node the moment it reaches the best result its side
could possibly get. Because it only ever cuts off at that extreme, every cached
outcome is exact, unlike the bounds an alpha-beta window would store.

## Running

```
cargo run --release
```

Analyses one position, then plays 10000 games of `Random` (as Positive) against
`BruteForce` (as Negative). `BruteForce` wins around 99.8% of them.

```
cargo run --release --example openings
```

Solves all 81 opening moves and reports the value of each.

## Layout

```
src/board.rs             Digit, Board, Outcome, GameState, the determinant
src/players/mod.rs       the Player trait and play_out
src/players/minmax.rs    perfect play
src/players/brute_force.rs
src/players/opening.rs   a winning first move in front of another engine
src/players/random.rs
src/main.rs              the simulation
examples/openings.rs     the value of every opening move
```
