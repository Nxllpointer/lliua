pub struct Value<'ctx> {
    pub rt_value: tw::Value<'ctx, tw::PointerType<'ctx, crate::types::RtValueType<'ctx>>>,
}

#[derive(Clone, Copy, Debug)]
pub enum ValueType {
    Num = 1,
}

tw::create_struct! {
    pub struct RtValue {
        pub ty: tw::U8Type<'ctx>,
        pub dim_count: tw::U32Type<'ctx>,
        pub shape: tw::PointerType<'ctx, tw::ArrayType<'ctx, tw::U32Type<'ctx>>>,
        pub data: tw::PointerType<'ctx, tw::VoidType<'ctx>>
    }
}
