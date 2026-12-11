use crate::{BasicType, HasContext};

pub fn emit_array_ptr_fold<
    'ctx,
    F,
    T: crate::BasicType<'ctx>,
    E: crate::BasicType<'ctx>,
    const BITS: usize,
>(
    current_bb: crate::BasicBlock<'ctx, F>,
    next_bb: &crate::BasicBlock<'ctx, F>,
    array_ptr: crate::Value<'ctx, crate::PointerType<'ctx, crate::ArrayType<'ctx, E>>>,
    length: crate::Value<'ctx, crate::IntType<'ctx, BITS, false>>,
    initial: crate::Value<'ctx, T>,
    f: impl FnOnce(
        &crate::BasicBlock<'ctx, F>,
        crate::Value<'ctx, T>,
        crate::Value<'ctx, E>,
    ) -> crate::Value<'ctx, T>,
) -> crate::Value<'ctx, T> {
    let extract_result_bb = next_bb.prepend_basic_block("fold_extract_value");

    crate::create_struct! {
        #[derive(Clone, Copy, Debug)]
        struct FoldLoopData[const BITS: usize, T: crate::BasicType<'ctx>][BITS, T] {
            index: crate::IntType<'ctx, BITS, false>,
            acc: T,
        }
    };

    let fold_loop_data_ty = current_bb.get_context().struct_type(FoldLoopData {
        index: *length.get_type(),
        acc: *initial.get_type(),
    });
    let mut fold_loop_data_initial = fold_loop_data_ty.const_zero();
    fold_loop_data_initial = current_bb.build_struct_insert(
        fold_loop_data_initial,
        FoldLoopData::INDEX,
        length.get_type().const_uint(0),
        "",
    );
    fold_loop_data_initial =
        current_bb.build_struct_insert(fold_loop_data_initial, FoldLoopData::ACC, initial, "");

    let fold_loop_data_final = crate::emit::emit_loop(
        current_bb,
        fold_loop_data_initial,
        |crate::emit::EmitLoop {
             state,
             condition_bb,
             body_bb,
         }| {
            let current_index = condition_bb.build_struct_extract(*state, FoldLoopData::INDEX, "");
            let current_acc = condition_bb.build_struct_extract(*state, FoldLoopData::ACC, "");

            condition_bb.build_conditional_branch(
                condition_bb.build_int_compare(crate::IntPredicate::LT, current_index, length, ""),
                body_bb,
                &extract_result_bb,
            );

            let current_element =
                body_bb.build_load(body_bb.build_array_gep(array_ptr, current_index, ""), "");

            *state = body_bb.build_struct_insert(
                *state,
                FoldLoopData::INDEX,
                body_bb.build_int_add(current_index, current_index.get_type().const_uint(1), ""),
                "",
            );
            *state = body_bb.build_struct_insert(
                *state,
                FoldLoopData::ACC,
                f(body_bb, current_acc, current_element),
                "",
            );
        },
    );

    let result =
        extract_result_bb.build_struct_extract(fold_loop_data_final, FoldLoopData::ACC, "");
    extract_result_bb.build_unconditional_branch(next_bb);

    result
}

#[cfg(test)]
mod test {

    use crate::{AsArrayType, AsFunctionType, emit::emit_array_ptr_fold};

    /// Multiple the initial accumulator times every array element
    #[test]
    fn test_fold() {
        crate::test::setup_test_function!(ctx, module, main: ctx.u32_type().function_type((), false));

        let setup_bb = main.append_basic_block("setup_array");
        let handle_result_bb = main.append_basic_block("handle_result");

        const FOLD_INITIAL: u64 = 123;
        const VALUES: &[u64] = &[18, 74, 24, 65];
        let expected = VALUES.iter().fold(FOLD_INITIAL, std::ops::Mul::mul);

        let value_ty = ctx.u32_type();

        let array_ptr = setup_bb.build_alloca(value_ty.array_type(VALUES.len() as _), "");
        for (i, v) in VALUES.iter().enumerate() {
            setup_bb.build_store(
                setup_bb.build_array_gep(array_ptr, ctx.u32_type().const_uint(i as _), ""),
                value_ty.const_uint(*v),
            );
        }

        let result = emit_array_ptr_fold(
            setup_bb,
            &handle_result_bb,
            array_ptr,
            ctx.u32_type().const_uint(VALUES.len() as _),
            value_ty.const_uint(FOLD_INITIAL),
            |bb, acc, elem| bb.build_int_mul(acc, elem, ""),
        );

        let asserted_result =
            handle_result_bb.build_int_sub(result, value_ty.const_uint(expected), "");

        handle_result_bb.build_return(Some(asserted_result));

        crate::test::assert_module_snapshot!(module, optimize: true);
    }
}
