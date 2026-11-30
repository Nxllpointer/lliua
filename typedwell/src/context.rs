use std::borrow::Borrow;

use inkwell::values::AnyValue;

use crate::{AsArrayType, Wrapper};

pub struct Context {
    pub(crate) original: inkwell::context::Context,
}

impl Context {
    pub fn new() -> Self {
        Self {
            original: inkwell::context::Context::create(),
        }
    }

    pub fn create_module(&self, name: &str) -> crate::Module<'_> {
        crate::Module {
            original: self.get_original().create_module(name),
            ctx: self,
        }
    }

    pub fn void_type(&self) -> crate::VoidType<'_> {
        crate::VoidType {
            original: self.get_original().void_type(),
            ctx: self,
        }
    }

    pub fn u64_type(&self) -> crate::U64Type<'_> {
        crate::IntType {
            original: self.get_original().i64_type(),
            ctx: self,
        }
    }

    pub fn i64_type(&self) -> crate::I64Type<'_> {
        crate::IntType {
            original: self.get_original().i64_type(),
            ctx: self,
        }
    }

    pub fn u32_type(&self) -> crate::U32Type<'_> {
        crate::IntType {
            original: self.get_original().i32_type(),
            ctx: self,
        }
    }

    pub fn i32_type(&self) -> crate::I32Type<'_> {
        crate::IntType {
            original: self.get_original().i32_type(),
            ctx: self,
        }
    }

    pub fn u8_type(&self) -> crate::U8Type<'_> {
        crate::IntType {
            original: self.get_original().i8_type(),
            ctx: self,
        }
    }

    pub fn i8_type(&self) -> crate::I8Type<'_> {
        crate::IntType {
            original: self.get_original().i8_type(),
            ctx: self,
        }
    }

    pub fn bool_type(&self) -> crate::BoolType<'_> {
        crate::IntType {
            original: self.get_original().bool_type(),
            ctx: self,
        }
    }

    pub fn f32_type(&self) -> crate::F32Type<'_> {
        crate::FloatType {
            original: self.get_original().f32_type(),
            ctx: self,
        }
    }

    pub fn f64_type(&self) -> crate::F64Type<'_> {
        crate::FloatType {
            original: self.get_original().f64_type(),
            ctx: self,
        }
    }

    pub fn struct_type<'ctx, M: crate::StructMembers<'ctx>>(
        &'ctx self,
        members: M,
    ) -> crate::StructType<'ctx, M> {
        let original_member_types: Vec<inkwell::types::BasicTypeEnum<'ctx>> = members
            .get_member_types()
            .borrow()
            .iter()
            .map(|t| *t.get_original())
            .collect();

        crate::StructType {
            original: self
                .get_original()
                .struct_type(&original_member_types, false),
            ctx: self,
            members,
        }
    }

    pub fn const_string(
        &self,
        content: &[u8],
    ) -> crate::Value<'_, crate::ArrayType<'_, crate::U8Type<'_>>> {
        let ty = self.u8_type().array_type(content.len() as u32);

        crate::Value {
            original: self
                .get_original()
                .const_string(content, false)
                .as_any_value_enum(),
            ctx: &self,
            ty,
        }
    }
}

impl<'ctx: 'static> crate::Wrapper<'ctx> for Context {
    type Original = inkwell::context::Context;

    fn into_original(self) -> Self::Original {
        self.original
    }

    fn get_original(&self) -> &Self::Original {
        &self.original
    }
}
