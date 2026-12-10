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

    use crate::{AsArrayType, AsFunctionType, Wrapper, emit::emit_array_ptr_fold};

    #[test]
    fn test_fold() {
        let ctx = crate::Context::new();
        let module = ctx.create_module("test");
        let function = module.add_function(
            "testfunction",
            ctx.u32_type().function_type((), false),
            None,
        );

        let entry_bb = function.append_basic_block("entry");
        let handle_result_bb = function.append_basic_block("handle_result");

        let array_ptr = entry_bb.build_alloca(ctx.u32_type().array_type(4), "");
        entry_bb.build_store(
            entry_bb.build_array_gep(array_ptr, ctx.u32_type().const_uint(0), ""),
            ctx.u32_type().const_uint(18),
        );
        entry_bb.build_store(
            entry_bb.build_array_gep(array_ptr, ctx.u32_type().const_uint(1), ""),
            ctx.u32_type().const_uint(74),
        );
        entry_bb.build_store(
            entry_bb.build_array_gep(array_ptr, ctx.u32_type().const_uint(2), ""),
            ctx.u32_type().const_uint(24),
        );
        entry_bb.build_store(
            entry_bb.build_array_gep(array_ptr, ctx.u32_type().const_uint(3), ""),
            ctx.u32_type().const_uint(65),
        );

        let result = emit_array_ptr_fold(
            entry_bb,
            &handle_result_bb,
            array_ptr,
            ctx.u32_type().const_uint(4),
            ctx.u32_type().const_uint(10),
            |bb, acc, elem| bb.build_int_mul(acc, elem, ""),
        );

        handle_result_bb.build_return(Some(result));
        module.original.print_to_stderr();

        inkwell::targets::Target::initialize_native(&Default::default()).unwrap();
        let triple = &inkwell::targets::TargetMachine::get_default_triple();
        module.original.set_triple(triple);
        module
            .get_original()
            .run_passes(
                "default<O3>",
                &inkwell::targets::Target::from_triple(triple)
                    .unwrap()
                    .create_target_machine_from_options(triple, Default::default())
                    .unwrap(),
                inkwell::passes::PassBuilderOptions::create(),
            )
            .unwrap();
    }
}
