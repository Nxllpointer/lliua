use tw::BasicType;

impl<'ctx> crate::Lliua<'ctx> {
    pub fn alloc_value<F>(
        &self,
        bb: &tw::BasicBlock<'ctx, F>,
        stacks: &crate::stacks::Stacks<'ctx>, // TODO
        value_kind: tw::Value<'ctx, crate::types::ValueKindType<'ctx>>,
        dim_count: tw::Value<'ctx, crate::types::DimCountType<'ctx>>,
        shape_ptr: tw::Value<'ctx, crate::types::ShapePtrType<'ctx>>,
        name: &str,
    ) -> tw::Value<
        'ctx,
        tw::CallSiteType<
            'ctx,
            tw::PointerType<'ctx, tw::StructType<'ctx, crate::value::RtValue<'ctx>>>,
        >,
    > {
        bb.build_call(
            self.alloc_value_fn,
            &(value_kind, dim_count, shape_ptr),
            name,
        )
    }
}

pub fn create_alloc_value_fn<'ctx>(
    ctx: &'ctx tw::Context,
    module: &tw::Module<'ctx>,
    types: &crate::types::Types<'ctx>,
    printf: tw::Value<'ctx, crate::types::PrintfType<'ctx>>,
) -> tw::Value<'ctx, crate::types::AllocValueFn<'ctx>> {
    let function = module.add_function("lliua_rt_alloc", types.alloc_value_fn, None);

    let (value_kind, dim_count, shape_ptr) = function.get_args();

    let entry_bb = function.append_basic_block("entry");
    let get_kind_size = function.append_basic_block("get_kind_size");
    let alloc_value_bb = function.append_basic_block("alloc_value");

    let kind_size_phi = get_kind_size.build_phi(ctx.u64_type(), "kind_size");

    crate::runtime::value::emit_for_value_kind(types, entry_bb, value_kind, |_, ty, bb| {
        kind_size_phi.add_incoming(&[(ty.size_of().unwrap(), &bb)]);
        bb.build_unconditional_branch(&get_kind_size);
    });

    let len = tw::emit::emit_array_ptr_fold(
        get_kind_size,
        &alloc_value_bb,
        shape_ptr,
        dim_count,
        types.dim.const_uint(1),
        |bb, acc, dim| bb.build_int_mul(acc, dim, ""),
    );

    let len = alloc_value_bb.build_int_cast(len, ctx.u64_type(), "len_u64");

    let data_size = alloc_value_bb.build_int_mul(len, kind_size_phi.as_concrete(), "data_size");

    let new_shape_ptr = alloc_value_bb.build_array_malloc(types.dim, dim_count, "new_shape_ptr");
    alloc_value_bb.build_memcpy(
        new_shape_ptr,
        1,
        shape_ptr,
        1,
        alloc_value_bb.build_int_mul(
            dim_count,
            alloc_value_bb.build_int_cast(
                dim_count.get_type().size_of().unwrap(),
                *dim_count.get_type(),
                "",
            ),
            "",
        ),
    );

    let new_data_ptr = alloc_value_bb
        .build_array_malloc(ctx.u8_type(), data_size, "new_data_ptr")
        .as_opaque();

    let new_value_ptr = alloc_value_bb.build_malloc(types.rt_value, "new_value");
    alloc_value_bb.build_store(
        alloc_value_bb.build_struct_gep(new_value_ptr, crate::value::RtValue::VALUE_KIND, ""),
        value_kind,
    );
    alloc_value_bb.build_store(
        alloc_value_bb.build_struct_gep(new_value_ptr, crate::value::RtValue::DIM_COUNT, ""),
        dim_count,
    );
    alloc_value_bb.build_store(
        alloc_value_bb.build_struct_gep(new_value_ptr, crate::value::RtValue::SHAPE_PTR, ""),
        new_shape_ptr,
    );
    alloc_value_bb.build_store(
        alloc_value_bb.build_struct_gep(new_value_ptr, crate::value::RtValue::DATA_PTR, ""),
        new_data_ptr,
    );

    // TODO
    let format_string = ctx.const_string("Allocated value length: %d\n\0".as_bytes());
    let format_str_ptr = alloc_value_bb.build_alloca(*format_string.get_type(), "format_str");
    alloc_value_bb.build_store(format_str_ptr, format_string);
    alloc_value_bb.build_variadic_call(
        printf,
        &(format_str_ptr.decay_array(),),
        &[len.into_basic_value_enum()],
        "",
    );

    alloc_value_bb.build_return(Some(new_value_ptr));

    function
}
