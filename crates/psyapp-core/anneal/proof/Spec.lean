module

prelude
public import Trusted.MirSemantics

/-!
Anneal Profile v1 specification for `psyapp_core`.

Target roots declared in `crates/psyapp-core/anneal/request.json`:
- `access::can_access_raw`       (body 0 — Zero-Knowledge Tier 2 RBAC policy)
- `money::is_non_negative_cents` (body 1 — non-negative billing predicate)
- `schedule::slots_overlap`      (body 2 — half-open interval overlap predicate)
-/

@[expose] public section

namespace Spec

open Trusted.MirAst Trusted.MirSemantics

/-- Verified property: all three `psyapp_core` kernels are safe, pointer-free
    Profile v1 functions that return without UB or panic. -/
noncomputable def specs : Specs :=
  ⟨fun _ _ => True, fun _ => True⟩

end Spec

end
