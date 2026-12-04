import Std

set_option warningAsError true

namespace Realms

structure PublishRequest where
  id : Nat
  parent : Option Nat
  narrative : String
  assertions : List Nat
  deriving DecidableEq, Repr

structure Ledger where
  head : Option Nat
  editions : List PublishRequest

inductive Decision where
  | published | replayed | conflict | invalid
  deriving DecidableEq, Repr

def lookup (history : List PublishRequest) (id : Nat) : Option PublishRequest :=
  history.find? (fun entry => entry.id == id)

/-- One Monograph in a serializable transaction. The caller validates reference
    existence and input limits before setting `admissible`. -/
def publish (ledger : Ledger) (request : PublishRequest) (admissible : Bool) :
    Decision × Ledger :=
  match lookup ledger.editions request.id with
  | some earlier =>
      if earlier = request then (.replayed, ledger) else (.conflict, ledger)
  | none =>
      if ledger.head ≠ request.parent then (.conflict, ledger)
      else if !admissible then (.invalid, ledger)
      else (.published, ⟨some request.id, ledger.editions ++ [request]⟩)

theorem published_with_ordered_references (ledger : Ledger) (request : PublishRequest)
    (fresh : lookup ledger.editions request.id = none) (parent : ledger.head = request.parent) :
    publish ledger request true =
      (.published, ⟨some request.id, ledger.editions ++ [request]⟩) := by
  simp [publish, fresh, parent]

theorem stale_parent_conflicts (ledger : Ledger) (request : PublishRequest)
    (fresh : lookup ledger.editions request.id = none) (stale : ledger.head ≠ request.parent)
    (admissible : Bool) :
    publish ledger request admissible = (.conflict, ledger) := by
  simp [publish, fresh, stale]

theorem replay_preserves_head (ledger : Ledger) (request : PublishRequest)
    (stored : lookup ledger.editions request.id = some request) (admissible : Bool) :
    publish ledger request admissible = (.replayed, ledger) := by
  simp [publish, stored]

theorem reused_id_conflicts (ledger : Ledger) (request original : PublishRequest)
    (stored : lookup ledger.editions request.id = some original)
    (different : original ≠ request) (admissible : Bool) :
    publish ledger request admissible = (.conflict, ledger) := by
  simp [publish, stored, different]

theorem invalid_references_preserve_ledger (ledger : Ledger) (request : PublishRequest)
    (fresh : lookup ledger.editions request.id = none) (parent : ledger.head = request.parent) :
    publish ledger request false = (.invalid, ledger) := by
  simp [publish, fresh, parent]

theorem earlier_edition_remains_readable (ledger : Ledger) (request earlier : PublishRequest)
    (stored : lookup ledger.editions earlier.id = some earlier) (admissible : Bool) :
    lookup (publish ledger request admissible).2.editions earlier.id = some earlier := by
  have extended :
      lookup (ledger.editions ++ [request]) earlier.id = some earlier := by
    unfold lookup at stored ⊢
    simp [List.find?_append, stored]
  cases found : lookup ledger.editions request.id with
  | some original =>
      by_cases same : original = request <;> simp [publish, found, same, stored]
  | none =>
      by_cases stale : ledger.head ≠ request.parent <;>
        cases admissible <;> simp [publish, found, stale, stored, extended]

def after (cursor : Nat) (ordinals : List Nat) : List Nat :=
  ordinals.filter (fun ordinal => decide (cursor < ordinal))

/-- When a page ends at cursor, strict keyset filtering drops exactly the
    consumed prefix, even when excluded edges leave gaps between ordinals. -/
theorem strict_cursor_returns_exact_suffix (consumed remaining : List Nat) (cursor : Nat)
    (ordered : (consumed ++ cursor :: remaining).Pairwise (· < ·)) :
    after cursor (consumed ++ cursor :: remaining) = remaining := by
  have prefixBefore : ∀ x ∈ consumed, x < cursor := by
    rw [List.pairwise_append] at ordered
    exact fun x hx => ordered.2.2 x hx cursor (by simp)
  have cursorBefore : ∀ x ∈ remaining, cursor < x := by
    rw [List.pairwise_append] at ordered
    exact (List.pairwise_cons.mp ordered.2.1).1
  have excludePrefix : after cursor consumed = [] := by
    apply List.filter_eq_nil_iff.mpr
    intro x hx
    simp [Nat.not_lt_of_ge (Nat.le_of_lt (prefixBefore x hx))]
  have includeSuffix : after cursor remaining = remaining := by
    apply List.filter_eq_self.mpr
    intro x hx
    simp [cursorBefore x hx]
  unfold after at *
  simp [List.filter_append, excludePrefix, includeSuffix]

#print axioms earlier_edition_remains_readable
#print axioms strict_cursor_returns_exact_suffix

end Realms
