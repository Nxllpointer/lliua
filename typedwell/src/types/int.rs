use inkwell::values::AnyValue;

use crate::{HasContext, Wrapper};

pub type U64Type<'ctx> = IntType<'ctx, 64, false>;
pub type I64Type<'ctx> = IntType<'ctx, 64, true>;
pub type U32Type<'ctx> = IntType<'ctx, 32, false>;
pub type I32Type<'ctx> = IntType<'ctx, 32, true>;
pub type U8Type<'ctx> = IntType<'ctx, 8, false>;
pub type I8Type<'ctx> = IntType<'ctx, 8, true>;
pub type BoolType<'ctx> = IntType<'ctx, 1, false>;

crate::create_wrapper! {
    #[derive(Clone, Copy)]
    pub struct IntType[const BITS: usize, const SIGNED: bool][BITS, SIGNED] => inkwell::types::IntType<'ctx> {}
}

pub enum IntPredicate {
    EQ,
    NE,
    GT,
    GE,
    LT,
    LE,
}

impl IntPredicate {
    fn into_original(&self, signed: bool) -> inkwell::IntPredicate {
        match signed {
            false => match self {
                IntPredicate::EQ => inkwell::IntPredicate::EQ,
                IntPredicate::NE => inkwell::IntPredicate::NE,
                IntPredicate::GT => inkwell::IntPredicate::UGT,
                IntPredicate::GE => inkwell::IntPredicate::UGE,
                IntPredicate::LT => inkwell::IntPredicate::ULT,
                IntPredicate::LE => inkwell::IntPredicate::ULE,
            },
            true => match self {
                IntPredicate::EQ => inkwell::IntPredicate::EQ,
                IntPredicate::NE => inkwell::IntPredicate::NE,
                IntPredicate::GT => inkwell::IntPredicate::SGT,
                IntPredicate::GE => inkwell::IntPredicate::SGE,
                IntPredicate::LT => inkwell::IntPredicate::SLT,
                IntPredicate::LE => inkwell::IntPredicate::SLE,
            },
        }
    }
}

impl<'ctx, const BITS: usize> IntType<'ctx, BITS, false> {
    pub fn const_uint(&self, value: u64) -> crate::Value<'ctx, Self> {
        crate::Value {
            original: self
                .get_original()
                .const_int(value, false)
                .as_any_value_enum(),
            ctx: self.get_context(),
            ty: *self,
        }
    }
}

impl<'ctx, const BITS: usize> IntType<'ctx, BITS, true> {
    pub fn const_sint(&self, value: i64) -> crate::Value<'ctx, Self> {
        crate::Value {
            original: self
                .get_original()
                .const_int(value as u64, true)
                .as_any_value_enum(),
            ctx: self.get_context(),
            ty: *self,
        }
    }
}

impl<'ctx, F> crate::BasicBlock<'ctx, F> {
    pub fn build_int_add<const BITS: usize, const SIGNED: bool>(
        &self,
        lhs: crate::Value<'ctx, IntType<'ctx, BITS, SIGNED>>,
        rhs: crate::Value<'ctx, IntType<'ctx, BITS, SIGNED>>,
        name: &str,
    ) -> crate::Value<'ctx, IntType<'ctx, BITS, SIGNED>> {
        crate::Value {
            original: self
                .builder
                .build_int_add(
                    lhs.get_original().into_int_value(),
                    rhs.get_original().into_int_value(),
                    name,
                )
                .unwrap()
                .as_any_value_enum(),
            ctx: self.get_context(),
            ty: lhs.ty,
        }
    }

    pub fn build_int_sub<const BITS: usize, const SIGNED: bool>(
        &self,
        lhs: crate::Value<'ctx, IntType<'ctx, BITS, SIGNED>>,
        rhs: crate::Value<'ctx, IntType<'ctx, BITS, SIGNED>>,
        name: &str,
    ) -> crate::Value<'ctx, IntType<'ctx, BITS, SIGNED>> {
        crate::Value {
            original: self
                .builder
                .build_int_sub(
                    lhs.get_original().into_int_value(),
                    rhs.get_original().into_int_value(),
                    name,
                )
                .unwrap()
                .as_any_value_enum(),
            ctx: self.get_context(),
            ty: lhs.ty,
        }
    }

    pub fn build_int_mul<const BITS: usize, const SIGNED: bool>(
        &self,
        lhs: crate::Value<'ctx, IntType<'ctx, BITS, SIGNED>>,
        rhs: crate::Value<'ctx, IntType<'ctx, BITS, SIGNED>>,
        name: &str,
    ) -> crate::Value<'ctx, IntType<'ctx, BITS, SIGNED>> {
        crate::Value {
            original: self
                .builder
                .build_int_mul(
                    lhs.get_original().into_int_value(),
                    rhs.get_original().into_int_value(),
                    name,
                )
                .unwrap()
                .as_any_value_enum(),
            ctx: self.get_context(),
            ty: lhs.ty,
        }
    }

    pub fn build_int_div<const BITS: usize, const SIGNED: bool>(
        &self,
        lhs: crate::Value<'ctx, IntType<'ctx, BITS, SIGNED>>,
        rhs: crate::Value<'ctx, IntType<'ctx, BITS, SIGNED>>,
        name: &str,
    ) -> crate::Value<'ctx, IntType<'ctx, BITS, SIGNED>> {
        let original = if SIGNED {
            self.builder
                .build_int_signed_div(
                    lhs.get_original().into_int_value(),
                    rhs.get_original().into_int_value(),
                    name,
                )
                .unwrap()
        } else {
            self.builder
                .build_int_unsigned_div(
                    lhs.get_original().into_int_value(),
                    rhs.get_original().into_int_value(),
                    name,
                )
                .unwrap()
        };

        crate::Value {
            original: original.as_any_value_enum(),
            ctx: self.get_context(),
            ty: lhs.ty,
        }
    }

    pub fn build_int_compare<const BITS: usize, const SIGNED: bool>(
        &self,
        op: IntPredicate,
        lhs: crate::Value<'ctx, IntType<'ctx, BITS, SIGNED>>,
        rhs: crate::Value<'ctx, IntType<'ctx, BITS, SIGNED>>,
        name: &str,
    ) -> crate::Value<'ctx, BoolType<'ctx>> {
        crate::Value {
            original: self
                .builder
                .build_int_compare(
                    op.into_original(SIGNED),
                    lhs.get_original().into_int_value(),
                    rhs.get_original().into_int_value(),
                    name,
                )
                .unwrap()
                .as_any_value_enum(),
            ctx: self.get_context(),
            ty: self.get_context().bool_type(),
        }
    }

    pub fn build_int_cast<
        const BITS_FROM: usize,
        const SIGNED_FROM: bool,
        const BITS_TO: usize,
        const SIGNED_TO: bool,
    >(
        &self,
        int: crate::Value<'ctx, IntType<'ctx, BITS_FROM, SIGNED_FROM>>,
        int_type: IntType<'ctx, BITS_TO, SIGNED_TO>,
        name: &str,
    ) -> crate::Value<'ctx, IntType<'ctx, BITS_TO, SIGNED_TO>> {
        crate::Value {
            original: self
                .builder
                .build_int_cast(
                    int.into_original().into_int_value(),
                    int_type.into_original(),
                    name,
                )
                .unwrap()
                .as_any_value_enum(),
            ctx: self.get_context(),
            ty: int_type,
        }
    }
}
