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

private theorem body1_exec (args : List Val) (valid : ValidEntryArgs Captured.body_1 args) :
    execProg (entryProgForBody Captured.program 1) 8 { args := args } (fun _ => True) := by
  unfold ValidEntryArgs at valid
  rcases checkArgsMatch_cons_iff.mp valid with ⟨a, rest, rfl, ha, hrest⟩
  have hnil := checkArgsMatch_nil_iff.mp hrest
  subst rest
  rcases checkVal_int_iff.mp ha with ⟨b, rfl, _⟩
  simp [execProg, entryProgForBody, Captured.program, Captured.body_1,
        execState, execOutcomeState, initState, initLocals,
        evalStep, evalStatement, evalTerminator, evalRvalue, evalOperand,
        evalPlace, readLocal, writeLocal, evalBinOp, checkVal,
        truncateScalar, truncateBits]

private theorem body2_exec (args : List Val) (valid : ValidEntryArgs Captured.body_2 args) :
    execProg (entryProgForBody Captured.program 2) 24 { args := args } (fun _ => True) := by
  unfold ValidEntryArgs at valid
  rcases checkArgsMatch_cons_iff.mp valid with ⟨a1, r1, rfl, ha1, hr1⟩
  rcases checkArgsMatch_cons_iff.mp hr1 with ⟨a2, r2, rfl, ha2, hr2⟩
  rcases checkArgsMatch_cons_iff.mp hr2 with ⟨a3, r3, rfl, ha3, hr3⟩
  rcases checkArgsMatch_cons_iff.mp hr3 with ⟨a4, r4, rfl, ha4, hr4⟩
  have hnil := checkArgsMatch_nil_iff.mp hr4
  subst r4
  rcases checkVal_int_iff.mp ha1 with ⟨b1, rfl, _⟩
  rcases checkVal_int_iff.mp ha2 with ⟨b2, rfl, _⟩
  rcases checkVal_int_iff.mp ha3 with ⟨b3, rfl, _⟩
  rcases checkVal_int_iff.mp ha4 with ⟨b4, rfl, _⟩
  simp [execProg, entryProgForBody, Captured.program, Captured.body_2,
        execState, execOutcomeState, initState, initLocals,
        evalStep, evalStatement, evalTerminator, evalRvalue, evalOperand,
        evalPlace, readLocal, writeLocal, evalBinOp, checkVal,
        truncateScalar, truncateBits]
  split <;> simp [execState, execOutcomeState, evalStep, evalStatement,
                    evalTerminator, evalRvalue, evalOperand, evalPlace,
                    readLocal, writeLocal, evalBinOp, checkVal,
                    truncateScalar, truncateBits]

private theorem body0_exec (args : List Val) (valid : ValidEntryArgs Captured.body_0 args) :
    execProg (entryProgForBody Captured.program 0) 48 { args := args } (fun _ => True) := by
  unfold ValidEntryArgs at valid
  rcases checkArgsMatch_cons_iff.mp valid with ⟨a1, r1, rfl, ha1, hr1⟩
  rcases checkArgsMatch_cons_iff.mp hr1 with ⟨a2, r2, rfl, ha2, hr2⟩
  have hnil := checkArgsMatch_nil_iff.mp hr2
  subst r2
  rcases checkVal_int_iff.mp ha1 with ⟨b1, rfl, _⟩
  rcases checkVal_int_iff.mp ha2 with ⟨b2, rfl, _⟩
  by_cases h1 : b1 = BitVec.ofNat 128 1
  · subst b1
    by_cases h2 : b2 = BitVec.ofNat 128 1
    · subst b2; decide
    · by_cases h3 : b2 = BitVec.ofNat 128 2
      · subst b2; decide
      · simp [execProg, entryProgForBody, Captured.program, Captured.body_0,
              execState, execOutcomeState, initState, initLocals,
              evalStep, evalStatement, evalTerminator, evalRvalue, evalOperand,
              evalPlace, readLocal, writeLocal, evalBinOp, checkVal,
              truncateScalar, truncateBits, h2, h3]
  · by_cases h4 : b1 = BitVec.ofNat 128 2
    · subst b1
      by_cases h2 : b2 = BitVec.ofNat 128 1
      · subst b2; decide
      · simp [execProg, entryProgForBody, Captured.program, Captured.body_0,
              execState, execOutcomeState, initState, initLocals,
              evalStep, evalStatement, evalTerminator, evalRvalue, evalOperand,
              evalPlace, readLocal, writeLocal, evalBinOp, checkVal,
              truncateScalar, truncateBits, h2]
    · simp [execProg, entryProgForBody, Captured.program, Captured.body_0,
            execState, execOutcomeState, initState, initLocals,
            evalStep, evalStatement, evalTerminator, evalRvalue, evalOperand,
            evalPlace, readLocal, writeLocal, evalBinOp, checkVal,
            truncateScalar, truncateBits, h1, h4]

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
