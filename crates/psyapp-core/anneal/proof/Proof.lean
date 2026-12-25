module

prelude
public import Expected

/-!
Starter Anneal Profile v1 proof module for `psyapp_core`.

Note: `exact ?_` is an intentional placeholder matching `cargo anneal init`.
Replace with kernel-checked Lean 4 proofs once `cargo-anneal` is installed and
`Spec.specs` is bound to `generated/Expected.lean`.
-/

public theorem Proof.verify : Expected.claim := by
  exact ?_
