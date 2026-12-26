module

prelude
public import Expected
import Anneal.MirWp

/-!
Anneal Profile v1 proof for `psyapp_core`:
- `body_0`: `access::can_access_raw`
- `body_1`: `money::is_non_negative_cents`
- `body_2`: `schedule::slots_overlap`

Proves UB-freedom and termination for all valid scalar arguments using
`Anneal.MirWp`.
-/

namespace Proof

open Trusted.MirAst Trusted.MirSemantics Anneal.MirWp

private theorem body_safe_at (defId : DefId) (fuel : Nat) (body : Body)
    (hfound : Trusted.MirSemantics.getElem? Captured.program.bodies defId = some body)
    (hadmitted : BodyStaticAdmitted Captured.program body = true)
    (hstep : ∀ args : List Val,
      ValidEntryArgs body args →
      execProg (entryProgForBody Captured.program defId) fuel { args := args }
        (fun _ => True)) :
    BodyVerified Captured.program defId body (Spec.specs.safety body.identity) := by
  refine ⟨hfound, hadmitted, ?_⟩
  intro args valid _
  have ⟨post, _terminates, _out, _returned, _result⟩ :=
    wellFormed_and_spec_of_wp (entryProgForBody Captured.program defId)
      { args := args } fuel (fun _ => True)
      (wpProg_of_execProg (hstep args valid))
  exact post.1

private theorem step_ok (p : Program) (fuel : Nat) (s s' : State)
    (h : evalStep p 0 s = .step s')
    (hnext : execState p fuel s' (fun _ => True)) :
    execState p (fuel + 1) s (fun _ => True) := by
  change Anneal.Framework.StepWp.execStepPred (evalStep p 0) _ _ (fuel + 1) s
  rw [Anneal.Framework.StepWp.execStepPred_succ_iff, h]
  exact hnext

private theorem done_ret (p : Program) (fuel : Nat) (s : State) (ret : Out)
    (h : evalStep p 0 s = .done (.returned ret)) :
    execState p (fuel + 1) s (fun _ => True) := by
  change Anneal.Framework.StepWp.execStepPred (evalStep p 0) _ _ (fuel + 1) s
  rw [Anneal.Framework.StepWp.execStepPred_succ_iff, h]
  exact trivial

private theorem body1_exec (args : List Val) (valid : ValidEntryArgs Captured.body_1 args) :
    execProg (entryProgForBody Captured.program 1) 8 { args := args } (fun _ => True) := by
  unfold execProg
  rw [initState_eq_ok (body := Captured.body_1) rfl rfl valid]
  have ⟨a, rest, hargs, ha, hrest⟩ := checkArgsMatch_cons_iff.mp valid
  subst hargs
  have hnil := checkArgsMatch_nil_iff.mp hrest
  subst hnil
  have ⟨b, hb, _htrunc⟩ := checkVal_int_iff.mp ha
  subst hb
  dsimp only [mkState, initLocalsLoop, entryProgForBody, Captured.program, Captured.body_1]
  -- 5 steps: storageLive 2, assign 2 := copy 1, assign 0 := ge 2 0, storageDead 2, return_
  refine step_ok _ 7 _ _ rfl ?_
  refine step_ok _ 6 _ _ rfl ?_
  refine step_ok _ 5 _ _ rfl ?_
  refine step_ok _ 4 _ _ rfl ?_
  exact done_ret _ 3 _ _ rfl

private theorem body2_exec (args : List Val) (valid : ValidEntryArgs Captured.body_2 args) :
    execProg (entryProgForBody Captured.program 2) 24 { args := args } (fun _ => True) := by
  unfold execProg
  rw [initState_eq_ok (body := Captured.body_2) rfl rfl valid]
  have ⟨a1, r1, h1, ha1, hr1⟩ := checkArgsMatch_cons_iff.mp valid
  subst h1
  have ⟨a2, r2, h2, ha2, hr2⟩ := checkArgsMatch_cons_iff.mp hr1
  subst h2
  have ⟨a3, r3, h3, ha3, hr3⟩ := checkArgsMatch_cons_iff.mp hr2
  subst h3
  have ⟨a4, r4, h4, ha4, hr4⟩ := checkArgsMatch_cons_iff.mp hr3
  subst h4
  have hnil := checkArgsMatch_nil_iff.mp hr4
  subst hnil
  have ⟨b1, hb1, _⟩ := checkVal_int_iff.mp ha1
  subst hb1
  have ⟨b2, hb2, _⟩ := checkVal_int_iff.mp ha2
  subst hb2
  have ⟨b3, hb3, _⟩ := checkVal_int_iff.mp ha3
  subst hb3
  have ⟨b4, hb4, _⟩ := checkVal_int_iff.mp ha4
  subst hb4
  dsimp only [mkState, initLocalsLoop, entryProgForBody, Captured.program, Captured.body_2]
  refine step_ok _ 23 _ _ rfl ?_
  refine step_ok _ 22 _ _ rfl ?_
  refine step_ok _ 21 _ _ rfl ?_
  refine step_ok _ 20 _ _ rfl ?_
  refine step_ok _ 19 _ _ rfl ?_
  refine step_ok _ 18 _ _ rfl ?_
  match hcond : (BitVec.slt b1 b4) with
  | true =>
    refine step_ok _ 17 _ _ (by simp [hcond]; rfl) ?_
    refine step_ok _ 16 _ _ rfl ?_
    refine step_ok _ 15 _ _ rfl ?_
    refine step_ok _ 14 _ _ rfl ?_
    refine step_ok _ 13 _ _ rfl ?_
    refine step_ok _ 12 _ _ rfl ?_
    refine step_ok _ 11 _ _ rfl ?_
    refine step_ok _ 10 _ _ rfl ?_
    refine step_ok _ 9 _ _ rfl ?_
    refine step_ok _ 8 _ _ rfl ?_
    refine step_ok _ 7 _ _ rfl ?_
    refine step_ok _ 6 _ _ rfl ?_
    exact done_ret _ 5 _ _ rfl
  | false =>
    refine step_ok _ 17 _ _ (by simp [hcond]; rfl) ?_
    refine step_ok _ 16 _ _ rfl ?_
    refine step_ok _ 15 _ _ rfl ?_
    refine step_ok _ 14 _ _ rfl ?_
    refine step_ok _ 13 _ _ rfl ?_
    refine step_ok _ 12 _ _ rfl ?_
    exact done_ret _ 11 _ _ rfl

private theorem body0_exec (args : List Val) (valid : ValidEntryArgs Captured.body_0 args) :
    execProg (entryProgForBody Captured.program 0) 48 { args := args } (fun _ => True) := by
  unfold execProg
  rw [initState_eq_ok (body := Captured.body_0) rfl rfl valid]
  have ⟨a1, r1, h1, ha1, hr1⟩ := checkArgsMatch_cons_iff.mp valid
  subst h1
  have ⟨a2, r2, h2, ha2, hr2⟩ := checkArgsMatch_cons_iff.mp hr1
  subst h2
  have hnil := checkArgsMatch_nil_iff.mp hr2
  subst hnil
  have ⟨b1, hb1, _⟩ := checkVal_int_iff.mp ha1
  subst hb1
  have ⟨b2, hb2, _⟩ := checkVal_int_iff.mp ha2
  subst hb2
  dsimp only [mkState, initLocalsLoop, entryProgForBody, Captured.program, Captured.body_0]
  refine step_ok _ 47 _ _ rfl ?_
  refine step_ok _ 46 _ _ rfl ?_
  refine step_ok _ 45 _ _ rfl ?_
  refine step_ok _ 44 _ _ rfl ?_
  match hr1 : (b1 == BitVec.ofNat 128 1) with
  | true =>
    refine step_ok _ 43 _ _ (by simp [hr1]; rfl) ?_
    refine step_ok _ 42 _ _ rfl ?_
    refine step_ok _ 41 _ _ rfl ?_
    refine step_ok _ 40 _ _ rfl ?_
    refine step_ok _ 39 _ _ rfl ?_
    refine step_ok _ 38 _ _ rfl ?_
    match ht1 : (b2 == BitVec.ofNat 128 1) with
    | true =>
      refine step_ok _ 37 _ _ (by simp [ht1]; rfl) ?_
      refine step_ok _ 36 _ _ rfl ?_
      refine step_ok _ 35 _ _ rfl ?_
      refine step_ok _ 34 _ _ rfl ?_
      refine step_ok _ 33 _ _ rfl ?_
      refine step_ok _ 32 _ _ rfl ?_
      refine step_ok _ 31 _ _ rfl ?_
      refine step_ok _ 30 _ _ rfl ?_
      exact done_ret _ 29 _ _ rfl
    | false =>
      refine step_ok _ 37 _ _ (by simp [ht1]; rfl) ?_
      refine step_ok _ 36 _ _ rfl ?_
      refine step_ok _ 35 _ _ rfl ?_
      refine step_ok _ 34 _ _ rfl ?_
      refine step_ok _ 33 _ _ rfl ?_
      refine step_ok _ 32 _ _ rfl ?_
      match ht2 : (b2 == BitVec.ofNat 128 2) with
      | true =>
        refine step_ok _ 31 _ _ (by simp [ht2]; rfl) ?_
        refine step_ok _ 30 _ _ rfl ?_
        refine step_ok _ 29 _ _ rfl ?_
        refine step_ok _ 28 _ _ rfl ?_
        refine step_ok _ 27 _ _ rfl ?_
        refine step_ok _ 26 _ _ rfl ?_
        refine step_ok _ 25 _ _ rfl ?_
        refine step_ok _ 24 _ _ rfl ?_
        exact done_ret _ 23 _ _ rfl
      | false =>
        refine step_ok _ 31 _ _ (by simp [ht2]; rfl) ?_
        refine step_ok _ 30 _ _ rfl ?_
        refine step_ok _ 29 _ _ rfl ?_
        refine step_ok _ 28 _ _ rfl ?_
        refine step_ok _ 27 _ _ rfl ?_
        refine step_ok _ 26 _ _ rfl ?_
        refine step_ok _ 25 _ _ rfl ?_
        refine step_ok _ 24 _ _ rfl ?_
        refine step_ok _ 23 _ _ rfl ?_
        refine step_ok _ 22 _ _ rfl ?_
        refine step_ok _ 21 _ _ rfl ?_
        refine step_ok _ 20 _ _ rfl ?_
        refine step_ok _ 19 _ _ rfl ?_
        refine step_ok _ 18 _ _ rfl ?_
        refine step_ok _ 17 _ _ rfl ?_
        refine step_ok _ 16 _ _ rfl ?_
        exact done_ret _ 15 _ _ rfl
  | false =>
    refine step_ok _ 43 _ _ (by simp [hr1]; rfl) ?_
    refine step_ok _ 42 _ _ rfl ?_
    refine step_ok _ 41 _ _ rfl ?_
    refine step_ok _ 40 _ _ rfl ?_
    refine step_ok _ 39 _ _ rfl ?_
    refine step_ok _ 38 _ _ rfl ?_
    refine step_ok _ 37 _ _ rfl ?_
    match hr2 : (b1 == BitVec.ofNat 128 2) with
    | true =>
      refine step_ok _ 36 _ _ (by simp [hr2]; rfl) ?_
      refine step_ok _ 35 _ _ rfl ?_
      refine step_ok _ 34 _ _ rfl ?_
      refine step_ok _ 33 _ _ rfl ?_
      refine step_ok _ 32 _ _ rfl ?_
      refine step_ok _ 31 _ _ rfl ?_
      refine step_ok _ 30 _ _ rfl ?_
      refine step_ok _ 29 _ _ rfl ?_
      refine step_ok _ 28 _ _ rfl ?_
      refine step_ok _ 27 _ _ rfl ?_
      refine step_ok _ 26 _ _ rfl ?_
      refine step_ok _ 25 _ _ rfl ?_
      exact done_ret _ 24 _ _ rfl
    | false =>
      refine step_ok _ 36 _ _ (by simp [hr2]; rfl) ?_
      refine step_ok _ 35 _ _ rfl ?_
      refine step_ok _ 34 _ _ rfl ?_
      refine step_ok _ 33 _ _ rfl ?_
      refine step_ok _ 32 _ _ rfl ?_
      refine step_ok _ 31 _ _ rfl ?_
      refine step_ok _ 30 _ _ rfl ?_
      refine step_ok _ 29 _ _ rfl ?_
      refine step_ok _ 28 _ _ rfl ?_
      exact done_ret _ 27 _ _ rfl

public theorem verify : Expected.claim := by
  refine ⟨rfl, rfl, rfl, rfl, rfl, rfl, ?_, trivial⟩
  intro id body found
  match id with
  | 0 =>
      have same : Captured.program.bodies[0] = body := Option.some.inj found
      subst body
      exact body_safe_at 0 48 Captured.body_0 found rfl body0_exec
  | 1 =>
      have same : Captured.program.bodies[1] = body := Option.some.inj found
      subst body
      exact body_safe_at 1 8 Captured.body_1 found rfl body1_exec
  | 2 =>
      have same : Captured.program.bodies[2] = body := Option.some.inj found
      subst body
      exact body_safe_at 2 24 Captured.body_2 found rfl body2_exec
  | n + 3 =>
      cases found

end Proof
