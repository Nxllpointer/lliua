use inkwell::{types::BasicType, values::AnyValue};

use crate::{AsPointerType, HasContext, Wrapper};

crate::create_wrapper! {
    pub struct BasicBlock[F][F] => inkwell::basic_block::BasicBlock<'ctx> {
        pub(crate) builder: inkwell::builder::Builder<'ctx>,
    }
}

impl<'ctx, F> BasicBlock<'ctx, F> {
    pub fn build_unconditional_branch(&self, destination_bb: &Self) {
        self.builder
            .build_unconditional_branch(*destination_bb.get_original())
            .unwrap();
    }

    pub fn build_conditional_branch(
        &self,
        comparison: crate::Value<'ctx, crate::BoolType>,
        then_bb: &Self,
        else_bb: &Self,
    ) {
        self.builder
            .build_conditional_branch(
                comparison.get_original().into_int_value(),
                *then_bb.get_original(),
                *else_bb.get_original(),
            )
            .unwrap();
    }

    pub fn build_alloca<T: crate::BasicType<'ctx>>(
        &self,
        ty: T,
        name: &str,
    ) -> crate::Value<'ctx, crate::PointerType<'ctx, T>> {
        crate::Value {
            original: self
                .builder
                .build_alloca(ty.get_original().as_basic_type_enum(), name)
                .unwrap()
                .as_any_value_enum(),
            ctx: self.get_context(),
            ty: ty.ptr_type(),
        }
    }
}
