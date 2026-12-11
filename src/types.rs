use tw::{AsArrayType, AsFunctionType, AsPointerType};

pub type NumType<'ctx> = tw::F64Type<'ctx>;

pub type ValueKindType<'ctx> = tw::U8Type<'ctx>;
pub type DimCountType<'ctx> = tw::U32Type<'ctx>;
pub type DimType<'ctx> = tw::U32Type<'ctx>;
pub type ShapePtrType<'ctx> = tw::PointerType<'ctx, tw::ArrayType<'ctx, DimType<'ctx>>>;
pub type RtValueType<'ctx> = tw::StructType<'ctx, crate::value::RtValue<'ctx>>;

pub type AllocValueFn<'ctx> = tw::FunctionType<
    'ctx,
    (ValueKindType<'ctx>, DimCountType<'ctx>, ShapePtrType<'ctx>),
    tw::PointerType<'ctx, RtValueType<'ctx>>,
>;

pub type PrintValueFn<'ctx> =
    tw::FunctionType<'ctx, (tw::PointerType<'ctx, RtValueType<'ctx>>,), tw::VoidType<'ctx>>;

pub type PrintfType<'ctx> =
    tw::FunctionType<'ctx, (tw::PointerType<'ctx, tw::U8Type<'ctx>>,), tw::I32Type<'ctx>>;

pub struct Types<'ctx> {
    pub num: NumType<'ctx>,
    pub rt_value: RtValueType<'ctx>,
    pub value_kind: ValueKindType<'ctx>,
    pub dim_count: DimCountType<'ctx>,
    pub dim: DimType<'ctx>,
    pub shape_ptr: ShapePtrType<'ctx>,
    pub alloc_value_fn: AllocValueFn<'ctx>,
    pub print_value_fn: PrintValueFn<'ctx>,
    pub printf: PrintfType<'ctx>,
}

impl<'ctx> Types<'ctx> {
    pub fn new(ctx: &'ctx tw::Context) -> Self {
        let num = ctx.f64_type();

        let value_kind = ctx.u8_type();
        let dim_count = ctx.u32_type();
        let dim = ctx.u32_type();
        let shape_ptr = dim.array_type(0).ptr_type();
        let data = ctx.void_type().ptr_type();
        let rt_value = ctx.struct_type(crate::value::RtValue {
            value_kind,
            dim_count,
            shape_ptr,
            data_ptr: data,
        });

        let alloc_value_fn = rt_value
            .ptr_type()
            .function_type((value_kind, dim_count, shape_ptr), false);

        let print_value_fn = ctx.void_type().function_type((rt_value.ptr_type(),), false);

        let printf = ctx
            .i32_type()
            .function_type((ctx.u8_type().ptr_type(),), false);

        Self {
            num,
            value_kind,
            dim_count,
            dim,
            shape_ptr,
            rt_value,
            alloc_value_fn,
            print_value_fn,
            printf,
        }
    }
}
