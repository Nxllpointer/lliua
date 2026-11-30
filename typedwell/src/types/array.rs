use inkwell::{types::BasicType, values::AnyValue};

use crate::{AsPointerType, HasContext, Wrapper};

crate::create_wrapper! {
    #[derive(Clone, Copy)]
    pub struct ArrayType[T][T] => inkwell::types::ArrayType<'ctx> {
        pub(crate) element_ty: T
    }
}

pub trait AsArrayType<'ctx>: Sized {
    fn array_type(&self, size: u32) -> ArrayType<'ctx, Self>;
}

impl<'ctx, T> AsArrayType<'ctx> for T
where
    T: crate::BasicType<'ctx>,
{
    fn array_type(&self, size: u32) -> ArrayType<'ctx, Self> {
        ArrayType {
            original: self.into_original().array_type(size),
            ctx: self.get_context(),
            element_ty: *self,
        }
    }
}

impl<'ctx, F> crate::BasicBlock<'ctx, F> {
    pub fn build_array_gep<T: crate::BasicType<'ctx>, const BITS: usize>(
        &self,
        ptr: crate::Value<'ctx, crate::PointerType<'ctx, ArrayType<'ctx, T>>>,
        index: crate::Value<'ctx, crate::IntType<'ctx, BITS, false>>,
        name: &str,
    ) -> crate::Value<'ctx, crate::PointerType<'ctx, T>> {
        let indices = [
            self.get_context().get_original().i64_type().const_zero(),
            index.get_original().into_int_value(),
        ];

        let original = unsafe {
            self.builder
                .build_gep(
                    ptr.ty.pointee_ty.get_original().as_basic_type_enum(),
                    ptr.get_original().into_pointer_value(),
                    &indices,
                    name,
                )
                .unwrap()
        };

        crate::Value {
            original: original.as_any_value_enum(),
            ctx: self.get_context(),
            ty: crate::PointerType {
                original: ptr.ty.pointee_ty.element_ty.ptr_type().into_original(),
                ctx: self.get_context(),
                pointee_ty: ptr.ty.pointee_ty.element_ty,
            },
        }
    }
}
