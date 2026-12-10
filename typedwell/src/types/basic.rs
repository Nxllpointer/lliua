use inkwell::{types::BasicType as OriginalBasicType, values::AnyValue};

use crate::HasContext;

crate::create_wrapper! {
    #[derive(Clone, Copy)]
    pub struct BasicTypeEnum => inkwell::types::BasicTypeEnum<'ctx> {}
}

pub trait BasicType<'ctx>: crate::AnyType<'ctx, Original: inkwell::types::BasicType<'ctx>> {
    fn into_basic_type_enum(self) -> BasicTypeEnum<'ctx>;
    fn size_of(&self) -> Option<crate::Value<'ctx, crate::U64Type<'ctx>>>;
    fn const_zero(&self) -> crate::Value<'ctx, Self>;
}

impl<'ctx, T> BasicType<'ctx> for T
where
    T: crate::AnyType<'ctx, Original: inkwell::types::BasicType<'ctx>>,
{
    fn into_basic_type_enum(self) -> BasicTypeEnum<'ctx> {
        BasicTypeEnum {
            original: self.get_original().as_basic_type_enum(),
            ctx: self.get_context(),
        }
    }

    fn size_of(&self) -> Option<crate::Value<'ctx, crate::U64Type<'ctx>>> {
        self.get_original().size_of().map(|size| crate::Value {
            original: size.as_any_value_enum(),
            ctx: self.get_context(),
            ty: self.get_context().u64_type(),
        })
    }

    fn const_zero(&self) -> crate::Value<'ctx, Self> {
        crate::Value {
            original: self
                .get_original()
                .as_basic_type_enum()
                .const_zero()
                .as_any_value_enum(),
            ctx: self.get_context(),
            ty: *self,
        }
    }
}

impl<'ctx, T: BasicType<'ctx>> crate::Value<'ctx, T> {
    pub fn into_basic_value_enum(self) -> crate::Value<'ctx, BasicTypeEnum<'ctx>> {
        crate::Value {
            original: self.original,
            ctx: self.get_context(),
            ty: BasicTypeEnum {
                original: self.ty.into_original().as_basic_type_enum(),
                ctx: self.ty.get_context(),
            },
        }
    }
}
