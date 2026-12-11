use itertools::Itertools;
use tw::{AsArrayType, AsPointerType, BasicType};

pub fn emit_for_value_kind<'ctx, F>(
    types: &crate::types::Types<'ctx>,
    current_bb: tw::BasicBlock<'ctx, F>,
    value_kind: tw::Value<'ctx, crate::types::ValueKindType<'ctx>>,
    mut f: impl FnMut(crate::value::ValueKind, tw::BasicTypeEnum<'ctx>, tw::BasicBlock<'ctx, F>),
) {
    let default_bb = current_bb.append_basic_block("for_value_kind_default");
    default_bb.build_unreachable();

    let branches = [(
        crate::value::ValueKind::Num,
        types.num.into_basic_type_enum(),
        current_bb.append_basic_block("for_value_kind_num"),
    )];

    current_bb.build_switch(
        value_kind,
        &default_bb,
        &branches
            .iter()
            .map(|(kind, _, bb)| (types.value_kind.const_uint(*kind as u64), bb))
            .collect_vec(),
    );

    for (kind, ty, bb) in branches.into_iter() {
        f(kind, ty, bb)
    }
}

impl<'ctx> crate::Lliua<'ctx> {
    pub fn print_value<F>(
        &self,
        bb: &tw::BasicBlock<'ctx, F>,
        value: tw::Value<'ctx, tw::PointerType<'ctx, crate::types::RtValueType<'ctx>>>,
    ) {
        bb.build_call(self.print_value_fn, &(value,), "");
    }
}

pub fn create_print_value_fn<'ctx>(
    ctx: &'ctx tw::Context,
    module: &tw::Module<'ctx>,
    types: &crate::types::Types<'ctx>,
    printf: tw::Value<'ctx, crate::types::PrintfType<'ctx>>,
) -> tw::Value<'ctx, crate::types::PrintValueFn<'ctx>> {
    let function = module.add_function("lliua_rt_print_value", types.print_value_fn, None);

    let (value_ptr,) = function.get_args();

    let entry_bb = function.append_basic_block("entry");
    let print_bb = function.append_basic_block("print");
    let done_bb = function.append_basic_block("done");

    let value_kind = entry_bb.build_load(
        entry_bb.build_struct_gep(value_ptr, crate::value::RtValue::VALUE_KIND, ""),
        "value_kind",
    );
    let dim_count = entry_bb.build_load(
        entry_bb.build_struct_gep(value_ptr, crate::value::RtValue::DIM_COUNT, ""),
        "dim_count",
    );
    let shape_ptr = entry_bb.build_load(
        entry_bb.build_struct_gep(value_ptr, crate::value::RtValue::SHAPE_PTR, ""),
        "shape_ptr",
    );
    let data_ptr = entry_bb.build_load(
        entry_bb.build_struct_gep(value_ptr, crate::value::RtValue::DATA_PTR, ""),
        "data_ptr",
    );

    let length = tw::emit::emit_array_ptr_fold(
        entry_bb,
        &print_bb,
        shape_ptr,
        dim_count,
        types.dim.const_uint(1),
        |bb, acc, dim| bb.build_int_mul(acc, dim, ""),
    );

    emit_for_value_kind(types, print_bb, value_kind, |kind, _, bb| match kind {
        crate::value::ValueKind::Num => {
            let float_format_string = ctx.const_string(b"%f\n\0");
            let float_format_string_ptr =
                bb.build_alloca(*float_format_string.get_type(), "format_string_ptr");
            bb.build_store(float_format_string_ptr, float_format_string);

            tw::emit::emit_loop(
                bb,
                length.get_type().const_zero(),
                |tw::emit::EmitLoop {
                     state: index,
                     condition_bb,
                     body_bb,
                 }| {
                    condition_bb.build_conditional_branch(
                        condition_bb.build_int_compare(tw::IntPredicate::LT, *index, length, ""),
                        body_bb,
                        &done_bb,
                    );

                    let data_num_ptr = unsafe {
                        data_ptr
                            .into_any_value_enum()
                            .into_typed(types.num.array_type(0).ptr_type())
                    };

                    let element = body_bb
                        .build_load(body_bb.build_array_gep(data_num_ptr, *index, ""), "element");

                    body_bb.build_variadic_call(
                        printf,
                        &(float_format_string_ptr.decay_array(),),
                        &[element.into_basic_value_enum()],
                        "",
                    );

                    *index = body_bb.build_int_add(*index, index.get_type().const_uint(1), "");
                },
            );
        }
    });

    done_bb.build_return(None);

    function
}
