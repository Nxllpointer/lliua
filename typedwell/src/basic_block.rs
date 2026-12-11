use inkwell::{types::BasicType, values::AnyValue};

use crate::{AsArrayType, AsPointerType, HasContext, Wrapper};

crate::create_wrapper! {
    pub struct BasicBlock[F][F] => inkwell::basic_block::BasicBlock<'ctx> {
        pub(crate) builder: inkwell::builder::Builder<'ctx>,
    }
}

impl<'ctx, F> BasicBlock<'ctx, F> {
    pub(crate) fn from_original(
        ctx: &'ctx crate::Context,
        original: inkwell::basic_block::BasicBlock<'ctx>,
    ) -> Self {
        let builder = ctx.get_original().create_builder();
        builder.position_at_end(original);

        Self {
            original,
            ctx,
            builder,
        }
    }

    pub fn prepend_basic_block(&self, name: &str) -> Self {
        Self::from_original(
            self.get_context(),
            self.get_context()
                .get_original()
                .prepend_basic_block(*self.get_original(), name),
        )
    }

    pub fn append_basic_block(&self, name: &str) -> Self {
        Self::from_original(
            self.get_context(),
            self.get_context()
                .get_original()
                .insert_basic_block_after(*self.get_original(), name),
        )
    }

    pub fn build_unreachable(&self) {
        self.builder.build_unreachable().unwrap();
    }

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

    pub fn build_switch<const BITS: usize, const SIGNED: bool>(
        &self,
        value: crate::Value<'ctx, crate::IntType<'ctx, BITS, SIGNED>>,
        default: &crate::BasicBlock<'ctx, F>,
        cases: &[(
            crate::Value<'ctx, crate::IntType<'ctx, BITS, SIGNED>>,
            &crate::BasicBlock<'ctx, F>,
        )],
    ) {
        self.builder
            .build_switch(
                value.get_original().into_int_value(),
                *default.get_original(),
                &cases
                    .into_iter()
                    .map(|(value, bb)| (value.get_original().into_int_value(), *bb.get_original()))
                    .collect::<Vec<_>>(),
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

    pub fn build_malloc<T: crate::BasicType<'ctx>>(
        &self,
        ty: T,
        name: &str,
    ) -> crate::Value<'ctx, crate::PointerType<'ctx, T>> {
        crate::Value {
            original: self
                .builder
                .build_malloc(ty.get_original().as_basic_type_enum(), name)
                .unwrap()
                .as_any_value_enum(),
            ctx: self.get_context(),
            ty: ty.ptr_type(),
        }
    }

    pub fn build_array_malloc<T: crate::BasicType<'ctx>, const BITS: usize>(
        &self,
        ty: T,
        size: crate::Value<'ctx, crate::IntType<'ctx, BITS, false>>,
        name: &str,
    ) -> crate::Value<'ctx, crate::PointerType<'ctx, crate::ArrayType<'ctx, T>>> {
        crate::Value {
            original: self
                .builder
                .build_array_malloc(
                    ty.get_original().as_basic_type_enum(),
                    size.get_original().into_int_value(),
                    name,
                )
                .unwrap()
                .as_any_value_enum(),
            ctx: self.get_context(),
            ty: ty.array_type(0).ptr_type(),
        }
    }

    pub fn build_memcpy<T: crate::BasicType<'ctx>, const BITS: usize>(
        &self,
        dest: crate::Value<'ctx, crate::PointerType<'ctx, T>>,
        dest_align_bytes: u32,
        src: crate::Value<'ctx, crate::PointerType<'ctx, T>>,
        src_align_bytes: u32,
        size: crate::Value<'ctx, crate::IntType<'ctx, BITS, false>>,
    ) {
        self.builder
            .build_memcpy(
                dest.get_original().into_pointer_value(),
                dest_align_bytes,
                src.get_original().into_pointer_value(),
                src_align_bytes,
                size.get_original().into_int_value(),
            )
            .unwrap();
    }
}
