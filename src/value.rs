#[derive(Debug)]
pub struct Value<'ctx> {
    pub rt_value: tw::Value<'ctx, tw::PointerType<'ctx, crate::types::RtValueType<'ctx>>>,
}

#[derive(Clone, Copy, Debug)]
pub enum ValueKind {
    Num = 1,
}

tw::create_struct! {
    #[derive(Clone, Copy, Debug)]
    pub struct RtValue {
        pub value_kind: crate::types::ValueKindType<'ctx>,
        pub dim_count: crate::types::DimCountType<'ctx>,
        pub shape_ptr: crate::types::ShapePtrType<'ctx>,
        pub data_ptr: tw::PointerType<'ctx, tw::VoidType<'ctx>>
    }
}
