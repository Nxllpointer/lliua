use inkwell::values::AnyValue;

use crate::{HasContext, Wrapper};

crate::create_wrapper! {
    #[derive(Clone, Copy)]
    pub struct PhiType[T][T] => inkwell::types::AnyTypeEnum<'ctx> {
        ty: T
    }
}

impl<'ctx, F> crate::BasicBlock<'ctx, F> {
    pub fn build_phi<T: crate::BasicType<'ctx>>(
        &self,
        ty: T,
        name: &str,
    ) -> crate::Value<'ctx, PhiType<'ctx, T>> {
        // AnyValueEnum::new erases PhiValue into the actual type
        let original = inkwell::values::AnyValueEnum::PhiValue(
            self.builder.build_phi(ty.into_original(), name).unwrap(),
        );

        dbg!(original);

        crate::Value {
            original: original,
            ctx: self.get_context(),
            ty: PhiType {
                original: original.get_type(),
                ctx: self.get_context(),
                ty,
            },
        }
    }
}

impl<'ctx, T: crate::AnyType<'ctx>> crate::Value<'ctx, PhiType<'ctx, T>> {
    pub fn add_incoming<F>(
        &self,
        incoming: &[(
            crate::Value<'ctx, crate::BasicTypeEnum<'ctx>>,
            &crate::BasicBlock<'ctx, F>,
        )],
    ) -> Self {
        let original: Vec<(
            inkwell::values::BasicValueEnum<'ctx>,
            &inkwell::basic_block::BasicBlock<'ctx>,
        )> = incoming
            .into_iter()
            .map(|(value, bb)| (value.into_original().try_into().unwrap(), bb.get_original()))
            .collect();

        let original_compatible: Vec<_> = original
            .iter()
            .map(|(value, bb)| (value as &dyn inkwell::values::BasicValue<'ctx>, **bb))
            .collect();

        self.get_original()
            .into_phi_value()
            .add_incoming(original_compatible.as_slice());

        *self
    }

    pub fn as_concrete(&self) -> crate::Value<'ctx, T> {
        crate::Value {
            original: self.get_original().into_phi_value().as_any_value_enum(),
            ctx: self.get_context(),
            ty: self.ty.ty,
        }
    }
}
