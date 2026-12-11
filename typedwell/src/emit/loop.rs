pub struct EmitLoop<'a, 'ctx, T, F> {
    pub state: &'a mut crate::Value<'ctx, T>,
    pub condition_bb: &'a crate::BasicBlock<'ctx, F>,
    pub body_bb: &'a crate::BasicBlock<'ctx, F>,
}

pub fn emit_loop<'ctx, F, T: crate::BasicType<'ctx>>(
    current_bb: crate::BasicBlock<'ctx, F>,
    initial: crate::Value<'ctx, T>,
    build: impl FnOnce(EmitLoop<'_, 'ctx, T, F>),
) -> crate::Value<'ctx, T> {
    let condition_bb = current_bb.append_basic_block("loop_condition");
    let body_bb = condition_bb.append_basic_block("loop_body");

    current_bb.build_unconditional_branch(&condition_bb);

    let state_phi = condition_bb.build_phi(*initial.get_type(), "state");
    let state = state_phi.as_concrete();

    let mut next_state = state;
    build(EmitLoop {
        state: &mut next_state,
        condition_bb: &condition_bb,
        body_bb: &body_bb,
    });
    state_phi.add_incoming(&[
        (initial.into_basic_value_enum(), &current_bb),
        (next_state.into_basic_value_enum(), &body_bb),
    ]);

    body_bb.build_unconditional_branch(&condition_bb);

    state
}

#[cfg(test)]
mod test {
    use crate::{AsFunctionType, emit::emit_loop};

    /// Find the smallest power of two greater than 1000
    #[test]
    fn test_emit_loop() {
        crate::test::setup_test_function!(ctx, module, main: ctx.u32_type().function_type((), false));

        let entry_bb = main.append_basic_block("entry");
        let result_bb = main.append_basic_block("result");

        let result = emit_loop(
            entry_bb,
            ctx.u32_type().const_uint(2),
            |super::EmitLoop {
                 state,
                 condition_bb,
                 body_bb,
             }| {
                condition_bb.build_conditional_branch(
                    condition_bb.build_int_compare(
                        crate::IntPredicate::LT,
                        *state,
                        state.get_type().const_uint(1000),
                        "",
                    ),
                    body_bb,
                    &result_bb,
                );

                *state = body_bb.build_int_mul(*state, state.get_type().const_uint(2), "new_state");
            },
        );

        let asserted_result =
            result_bb.build_int_sub(result, result.get_type().const_uint(1024), "");

        result_bb.build_return(Some(asserted_result));

        crate::test::assert_module_snapshot!(module, optimize: true);
    }
}
