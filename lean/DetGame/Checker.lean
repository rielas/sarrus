import DetGame.Game

/-!
# A checker the kernel can run, and the proof that it is sound

The board is packed four bits per cell into one `Nat`, because the kernel does
`Nat` arithmetic natively. `pick` proposes the moves. Nothing is assumed about
it: a bad proposal makes the check fail, never succeed wrongly.
-/

namespace DetGame

def mem (x : Nat) : List Nat → Bool
  | [] => false
  | y :: ys => match Nat.beq x y with
    | true => true
    | false => mem x ys

def rm (x : Nat) : List Nat → List Nat
  | [] => []
  | y :: ys => match Nat.beq x y with
    | true => rm x ys
    | false => y :: rm x ys

/-- `List.all`, also passing each element's position, counting from `i`. -/
def allIdx (f : Nat → Nat → Bool) : List Nat → Nat → Bool
  | [], _ => true
  | x :: xs, i => match f x i with
    | true => allIdx f xs (i + 1)
    | false => false

def cell (p i : Nat) : Nat := p / 16 ^ i % 16

def plus (p : Nat) : Nat :=
  cell p 0 * cell p 4 * cell p 8 + cell p 1 * cell p 5 * cell p 6
    + cell p 2 * cell p 3 * cell p 7

def minus (p : Nat) : Nat :=
  cell p 2 * cell p 4 * cell p 6 + cell p 1 * cell p 3 * cell p 8
    + cell p 0 * cell p 5 * cell p 7

def posLeaf (p : Nat) : Bool := Nat.blt (minus p) (plus p)
def negLeaf (p : Nat) : Bool := Nat.blt (plus p) (minus p)

/-- `E` holds the empty cells and `D` the unused digits. A proposed move is
packed as `16 * cell + digit`; `k` numbers the nodes of a level. -/
def check (leaf : Nat → Bool) (pick : Nat → Nat → List Nat → List Nat → Nat) :
    Nat → Bool → Nat → List Nat → List Nat → Nat → Bool
  | 0, _, p, _, _, _ => leaf p
  | n + 1, true, p, E, D, k =>
      let m := pick n k E D
      match mem (m / 16) E, mem (m % 16) D with
      | true, true =>
          check leaf pick n false (p + m % 16 * 16 ^ (m / 16)) (rm (m / 16) E) (rm (m % 16) D) k
      | _, _ => false
  | n + 1, false, p, E, D, k =>
      allIdx (fun c i =>
        allIdx (fun d j =>
          check leaf pick n true (p + d * 16 ^ c) (rm c E) (rm d D)
            ((k * (n + 1) + i) * (n + 1) + j)) D 0) E 0

theorem mem_iff {x : Nat} {l : List Nat} : mem x l = true ↔ x ∈ l := by
  induction l with
  | nil => simp [mem]
  | cons y ys ih =>
    unfold mem
    by_cases h : x = y
    · subst h; simp
    · have : Nat.beq x y = false := by
        cases hb : Nat.beq x y
        · rfl
        · exact absurd (Nat.eq_of_beq_eq_true hb) h
      simp [this, ih, h]

theorem mem_rm {x z : Nat} {l : List Nat} : z ∈ rm x l ↔ z ∈ l ∧ z ≠ x := by
  induction l with
  | nil => simp [rm]
  | cons y ys ih =>
    unfold rm
    by_cases h : x = y
    · subst h
      simp only [Nat.beq_refl, ih, List.mem_cons]
      constructor
      · rintro ⟨h1, h2⟩; exact ⟨Or.inr h1, h2⟩
      · rintro ⟨h1 | h1, h2⟩
        · exact absurd h1 h2
        · exact ⟨h1, h2⟩
    · have : Nat.beq x y = false := by
        cases hb : Nat.beq x y
        · rfl
        · exact absurd (Nat.eq_of_beq_eq_true hb) h
      simp only [this, List.mem_cons, ih]
      constructor
      · rintro (h1 | ⟨h1, h2⟩)
        · exact ⟨Or.inl h1, fun h3 => h (h3.symm.trans h1)⟩
        · exact ⟨Or.inr h1, h2⟩
      · rintro ⟨h1 | h1, h2⟩
        · exact Or.inl h1
        · exact Or.inr ⟨h1, h2⟩

theorem allIdx_sound {f : Nat → Nat → Bool} {l : List Nat} {i : Nat}
    (h : allIdx f l i = true) : ∀ x ∈ l, ∃ j, f x j = true := by
  induction l generalizing i with
  | nil => intro x hx; cases hx
  | cons y ys ih =>
    unfold allIdx at h
    split at h
    · rename_i hf
      intro x hx
      cases hx with
      | head => exact ⟨i, hf⟩
      | tail _ hx => exact ih h x hx
    · cases h

/-- The packed state describes the board. -/
structure Inv (p : Nat) (E D : List Nat) (b : Board) : Prop where
  cells : ∀ i : Fin 9, b i = cell p i.val
  lt : ∀ c ∈ E, c < 9
  free : ∀ i : Fin 9, i.val ∈ E ↔ b i = 0
  left : ∀ d, d ∈ D ↔ 1 ≤ d ∧ d ≤ 9 ∧ ∀ i, b i ≠ d

theorem cell_add {p c d i : Nat} (hc : c < 9) (hi : i < 9) (hd : d ≤ 9) (h0 : cell p c = 0) :
    cell (p + d * 16 ^ c) i = if i = c then d else cell p i := by
  unfold cell at *
  have hc' : c = 0 ∨ c = 1 ∨ c = 2 ∨ c = 3 ∨ c = 4 ∨ c = 5 ∨ c = 6 ∨ c = 7 ∨ c = 8 := by omega
  have hi' : i = 0 ∨ i = 1 ∨ i = 2 ∨ i = 3 ∨ i = 4 ∨ i = 5 ∨ i = 6 ∨ i = 7 ∨ i = 8 := by omega
  rcases hc' with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
  rcases hi' with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
  simp at h0 ⊢ <;> omega

theorem Inv.step {p E D b} (h : Inv p E D b) {c : Fin 9} {d : Nat} (hl : Legal b c d) :
    Inv (p + d * 16 ^ c.val) (rm c.val E) (rm d D) (play b c d) := by
  obtain ⟨h0, h1, h9, hu⟩ := hl
  refine ⟨?_, ?_, ?_, ?_⟩
  · intro i
    rw [cell_add c.isLt i.isLt h9 (by rw [← h.cells]; exact h0)]
    simp only [play, Fin.ext_iff, h.cells]
  · intro x hx; exact h.lt x (mem_rm.1 hx).1
  · intro i
    rw [mem_rm, h.free]
    simp only [play, Fin.ext_iff]
    split <;> rename_i hic
    · constructor
      · rintro ⟨_, h2⟩; exact absurd hic h2
      · intro h2; omega
    · simp [hic]
  · intro x
    rw [mem_rm, h.left]
    constructor
    · rintro ⟨⟨a1, a2, a3⟩, a4⟩
      refine ⟨a1, a2, fun i => ?_⟩
      simp only [play]; split
      · exact fun e => a4 e.symm
      · exact a3 i
    · rintro ⟨a1, a2, a3⟩
      refine ⟨⟨a1, a2, fun i => ?_⟩, ?_⟩
      · have := a3 i
        simp only [play] at this
        split at this
        · rename_i hic; subst hic; omega
        · exact this
      · have := a3 c
        simp [play] at this
        exact fun e => this e.symm

theorem Inv.legal {p E D b} (h : Inv p E D b) {c : Fin 9} {d : Nat} :
    Legal b c d ↔ c.val ∈ E ∧ d ∈ D := by
  rw [h.free, h.left]; rfl

theorem check_sound {leaf pick} {G : Board → Prop}
    (hleaf : ∀ p b, (∀ i : Fin 9, b i = cell p i.val) → leaf p = true → G b) :
    ∀ n t p E D k b, Inv p E D b → check leaf pick n t p E D k = true → CanForce G n t b
  | 0, _, p, _, _, _, b, hI, h => hleaf p b hI.cells h
  | n + 1, true, p, E, D, k, b, hI, h => by
      unfold check at h
      dsimp only at h
      split at h
      · rename_i hc hd
        have hc := mem_iff.1 hc
        have hd := mem_iff.1 hd
        have hl : Legal b ⟨_, hI.lt _ hc⟩ _ := hI.legal.2 ⟨hc, hd⟩
        exact ⟨_, _, hl, check_sound hleaf n false _ _ _ _ _ (hI.step hl) h⟩
      · cases h
  | n + 1, false, p, E, D, k, b, hI, h => by
      intro c d hl
      unfold check at h
      have ⟨hc, hd⟩ := hI.legal.1 hl
      obtain ⟨i, h⟩ := allIdx_sound h _ hc
      obtain ⟨j, h⟩ := allIdx_sound h _ hd
      exact check_sound hleaf n true _ _ _ _ _ (hI.step hl) h

theorem det_eq {p : Nat} {b : Board} (h : ∀ i : Fin 9, b i = cell p i.val) :
    det b = (plus p : Int) - (minus p : Int) := by
  have h0 := h 0; have h1 := h 1; have h2 := h 2
  have h3 := h 3; have h4 := h 4; have h5 := h 5
  have h6 := h 6; have h7 := h 7; have h8 := h 8
  simp only [det, plus, minus, h0, h1, h2, h3, h4, h5, h6, h7, h8]
  simp only [Int.natCast_add, Int.natCast_mul]
  grind

theorem posLeaf_sound (p : Nat) (b : Board) (h : ∀ i : Fin 9, b i = cell p i.val)
    (hp : posLeaf p = true) : Positive b := by
  have : minus p < plus p := Nat.le_of_ble_eq_true hp
  unfold Positive; rw [det_eq h]; omega

theorem negLeaf_sound (p : Nat) (b : Board) (h : ∀ i : Fin 9, b i = cell p i.val)
    (hp : negLeaf p = true) : Negative b := by
  have : plus p < minus p := Nat.le_of_ble_eq_true hp
  unfold Negative; rw [det_eq h]; omega

/-- One byte per position, `off` bytes into the certificate `w`. The last move
of the game is forced, so it is read off the lists. -/
def table (off : Nat → Nat) (w : Nat) (n k : Nat) (E D : List Nat) : Nat :=
  match n with
  | 0 => match E, D with
    | c :: _, d :: _ => 16 * c + d
    | _, _ => 0
  | _ + 1 => w / 256 ^ (off n + k) % 256

def posOff : Nat → Nat
  | 2 => 37
  | 4 => 1
  | _ => 0

def negOff : Nat → Nat
  | 1 => 26
  | 3 => 1
  | _ => 0

/-- One reply by the opponent, a `d` in cell `c`, checked against its own
certificate `w`. Each is its own theorem so the kernel can free its memory. -/
def reply (leaf : Nat → Bool) (off : Nat → Nat) (w n p : Nat) (E D : List Nat)
    (c d : Nat) : Bool :=
  check leaf (table off w) n true (p + d * 16 ^ c) (rm c E) (rm d D) 0

theorem replies_sound {leaf off} {G : Board → Prop}
    (hleaf : ∀ p b, (∀ i : Fin 9, b i = cell p i.val) → leaf p = true → G b)
    {n p E D b} (hI : Inv p E D b)
    (h : ∀ c ∈ E, ∀ d ∈ D, ∃ w, reply leaf off w n p E D c d = true) :
    CanForce G (n + 1) false b := by
  intro c d hl
  have ⟨hc, hd⟩ := hI.legal.1 hl
  obtain ⟨w, h⟩ := h _ hc _ hd
  exact check_sound hleaf n true _ _ _ _ _ (hI.step hl) h

def allCells : List Nat := [0, 1, 2, 3, 4, 5, 6, 7, 8]
def allDigits : List Nat := [1, 2, 3, 4, 5, 6, 7, 8, 9]

theorem Inv.start : Inv 0 allCells allDigits empty := by
  refine ⟨by decide, by decide, by decide, fun d => ?_⟩
  simp only [allDigits, List.mem_cons, List.not_mem_nil, or_false, empty]
  constructor
  · intro h; exact ⟨by omega, by omega, fun _ => by omega⟩
  · rintro ⟨h1, h2, _⟩; omega

end DetGame
