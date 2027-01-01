/-!
# The determinant game

Two players fill a 3x3 matrix by alternately placing the digits 1 to 9, each
used once. Positive moves first and wants the determinant above zero; Negative
wants it below. This file is the specification: everything a reader has to
trust about what the theorems say is here.
-/

namespace DetGame

/-- Cells are numbered 0 to 8 row by row. `0` means the cell is empty. -/
abbrev Board := Fin 9 → Nat

def empty : Board := fun _ => 0

/-- A digit may go in an empty cell if it is 1 to 9 and not already used. -/
def Legal (b : Board) (c : Fin 9) (d : Nat) : Prop :=
  b c = 0 ∧ 1 ≤ d ∧ d ≤ 9 ∧ ∀ i, b i ≠ d

def play (b : Board) (c : Fin 9) (d : Nat) : Board :=
  fun i => if i = c then d else b i

def det (b : Board) : Int :=
  (b 0 : Int) * (b 4 * b 8 - b 5 * b 7)
    - b 1 * (b 3 * b 8 - b 5 * b 6)
    + b 2 * (b 3 * b 7 - b 4 * b 6)

/-- `CanForce goal n mine b`: with `n` cells still empty, a player can make the
finished board satisfy `goal` whatever the opponent does. `mine` says whether
that player is the one to move. -/
def CanForce (goal : Board → Prop) : Nat → Bool → Board → Prop
  | 0, _, b => goal b
  | n + 1, true, b => ∃ c d, Legal b c d ∧ CanForce goal n false (play b c d)
  | n + 1, false, b => ∀ c d, Legal b c d → CanForce goal n true (play b c d)

def Positive (b : Board) : Prop := 0 < det b
def Negative (b : Board) : Prop := det b < 0

/-- Both players cannot force opposite results from the same position. -/
theorem CanForce.exclusive {G H : Board → Prop} (hGH : ∀ b, G b → H b → False) :
    ∀ n t b, CanForce G n t b → CanForce H n (!t) b → False
  | 0, _, b, hG, hH => hGH b hG hH
  | n + 1, true, _, ⟨c, d, hl, hG⟩, hH =>
      CanForce.exclusive hGH n false (play _ c d) hG (hH c d hl)
  | n + 1, false, _, hG, ⟨c, d, hl, hH⟩ =>
      CanForce.exclusive hGH n true (play _ c d) (hG c d hl) hH

end DetGame
