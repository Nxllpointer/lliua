use tw::{AsArrayType, AsFunctionType, AsPointerType};

pub type RealType<'ctx> = tw::F64Type<'ctx>;

pub type PrintfType<'ctx> =
    tw::FunctionType<'ctx, (tw::PointerType<'ctx, tw::U8Type<'ctx>>,), tw::I32Type<'ctx>>;

pub type LliuaRtValueType<'ctx> = tw::StructType<'ctx, LliuaRtValue<'ctx>>;

pub struct Types<'ctx> {
    pub real: RealType<'ctx>,
    pub rt_value: LliuaRtValueType<'ctx>,
    pub printf: PrintfType<'ctx>,
}

impl<'ctx> Types<'ctx> {
    pub fn new(ctx: &'ctx tw::Context) -> Self {
        Self {
            real: ctx.f64_type(),
            rt_value: ctx.struct_type(LliuaRtValue {
                ty: ctx.u8_type(),
                dim_count: ctx.u32_type(),
                shape: ctx.u32_type().array_type(0).ptr_type(),
                data: ctx.void_type().ptr_type(),
            }),
            printf: ctx
                .i32_type()
                .function_type((ctx.u8_type().ptr_type(),), false),
        }
    }
}

tw::create_struct! {
    pub struct LliuaRtValue {
        ty: tw::U8Type<'ctx>,
        dim_count: tw::U32Type<'ctx>,
        shape: tw::PointerType<'ctx, tw::ArrayType<'ctx, tw::U32Type<'ctx>>>,
        data: tw::PointerType<'ctx, tw::VoidType<'ctx>>
    }
}
