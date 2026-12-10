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

    #[test]
    fn test_emit_loop() {
        let ctx = crate::Context::new();
        let module = ctx.create_module("test");
        let function = module.add_function("testfn", ctx.i32_type().function_type((), false), None);

        let entry_bb = function.append_basic_block("entry");
        let end_bb = function.append_basic_block("end");

        let res = emit_loop(
            entry_bb,
            ctx.u32_type().const_uint(0),
            |super::EmitLoop {
                 state,
                 condition_bb,
                 body_bb,
             }| {
                condition_bb.build_conditional_branch(
                    condition_bb.build_int_compare(
                        crate::IntPredicate::LT,
                        *state,
                        state.get_type().const_uint(35),
                        "",
                    ),
                    body_bb,
                    &end_bb,
                );

                *state =
                    body_bb.build_int_add(*state, state.get_type().const_uint(30), "new_state");
            },
        );

        end_bb.build_return(Some(end_bb.build_int_cast(res, ctx.i32_type(), "")));
    }
}
