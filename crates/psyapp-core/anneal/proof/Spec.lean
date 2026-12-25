module

prelude
public import Trusted.MirSemantics

/-!
Starter Anneal Profile v1 specification for `psyapp_core`.

Target roots declared in `crates/psyapp-core/anneal/request.json`:
- `access::can_access_raw`       (Tier 2 clinical isolation & default-deny)
- `schedule::slots_overlap`      (half-open interval overlap predicate)
- `money::is_non_negative_cents` (non-negative billing predicate)

When the `cargo-anneal` toolchain is installed, run:
  cargo anneal verify \
    --request crates/psyapp-core/anneal/request.json \
    --artifacts target/anneal/psyapp-core-artifacts \
    --overwrite-artifacts
and inspect `generated/Expected.lean` to bind exact `Specs.safety` and `Specs.property`
obligations against the captured MIR bodies.
-/

@[expose] public section

namespace Spec

def specs : Trusted.MirSemantics.Specs := default

end Spec

end
