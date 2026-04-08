use crate::{self as ty, Flags, Interner};
use derive_where::derive_where;

use rustc_macros::{Decodable_NoContext, Encodable_NoContext, HashStable_NoContext};
use rustc_type_ir_macros::{
    GenericTypeVisitable, Lift_Generic, TypeFoldable_Generic, TypeVisitable_Generic,
};

/// A logical implication used to represent rules: `hypotheses => conclusion`.
/// This allows higher-ranked trait bounds with where-clauses.
#[derive_where(Clone, Copy, Hash, PartialEq, Eq, Debug; I: Interner)]
#[derive(TypeVisitable_Generic, GenericTypeVisitable, TypeFoldable_Generic, Lift_Generic)]
#[cfg_attr(
    feature = "nightly",
    derive(Encodable_NoContext, Decodable_NoContext, HashStable_NoContext)
)]
pub struct ImplicationData<I: Interner> {
    pub hypotheses: I::Clauses,
    pub conclusion: ty::PredicateKind<I>,
}

impl<I: Interner> Flags for ImplicationData<I> {
    fn flags(&self) -> crate::TypeFlags {
        todo!()
    }

    fn outer_exclusive_binder(&self) -> crate::DebruijnIndex {
        todo!()
    }
}
