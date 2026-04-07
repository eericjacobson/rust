use crate::{self as ty, Interner};
use derive_where::derive_where;

use rustc_type_ir_macros::{
    GenericTypeVisitable, Lift_Generic, TypeFoldable_Generic, TypeVisitable_Generic,
};

/// A logical implication used to represent rules: `hypotheses => conclusion`.
/// This allows higher-ranked trait bounds with where-clauses.
#[derive_where(Clone, Copy, Hash, PartialEq, Eq, Debug; I: Interner)]
#[derive(TypeVisitable_Generic, GenericTypeVisitable, TypeFoldable_Generic, Lift_Generic)]
#[cfg_attr(feature = "nightly", derive(rustc_macros::HashStable_NoContext))]
pub struct ImplicationData<I: Interner> {
    pub hypotheses: I::Clauses,
    pub conclusion: ty::PredicateKind<I>,
}
