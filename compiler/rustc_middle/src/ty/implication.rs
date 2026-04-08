use crate::ty::TyCtxt;
use rustc_data_structures::intern::Interned;
use rustc_macros::HashStable;
use rustc_type_ir::{Flags, ImplicationData, TypeFlags};

#[derive(Copy, Clone, PartialEq, Eq, Hash, HashStable)]
#[rustc_pass_by_value]
pub struct Implication<'tcx>(pub(super) Interned<'tcx, ImplicationData<TyCtxt<'tcx>>>);

impl<'tcx> Implication<'tcx> {
    pub fn data(self) -> &'tcx ImplicationData<TyCtxt<'tcx>> {
        &self.0.0
    }
}

impl<'tcx> std::ops::Deref for Implication<'tcx> {
    type Target = ImplicationData<TyCtxt<'tcx>>;
    fn deref(&self) -> &Self::Target {
        self.data()
    }
}

impl<'tcx> std::fmt::Debug for Implication<'tcx> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.data())
    }
}

impl<'tcx> Flags for Implication<'tcx> {
    fn flags(&self) -> TypeFlags {
        (**self).flags()
    }

    fn outer_exclusive_binder(&self) -> rustc_type_ir::DebruijnIndex {
        (**self).outer_exclusive_binder()
    }
}
