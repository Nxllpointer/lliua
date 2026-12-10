mod basic_block;
mod context;
mod module;
mod types;
mod value;
#[macro_use]
mod wrapper;

pub mod emit;

pub use basic_block::*;
pub use context::*;
pub use module::*;
pub use types::*;
pub use value::*;

pub(crate) use create_wrapper;
pub(crate) use wrapper::*;

#[cfg(test)]
mod test {
    use crate::{AsFunctionType, AsPointerType};

    crate::create_struct! {
        #[derive(Clone, Copy)]
        struct TestStruct {
            first: crate::U32Type<'ctx>,
            second: crate::U64Type<'ctx>,
        }
    }

    #[test]
    fn integration_test() {
        let ctx = crate::Context::new();
        let module = ctx.create_module("testmod");
        let main_function = module.add_function(
            "main",
            ctx.i32_type().function_type(
                (ctx.i32_type(), ctx.u32_type(), ctx.i32_type().ptr_type()),
                false,
            ),
            None,
        );
        let (_, _, ptr_arg) = main_function.get_args();
        let entry = main_function.append_basic_block("entry");
        entry.build_call(
            main_function,
            &(
                ctx.i32_type().const_sint(123),
                ctx.u32_type().const_uint(456),
                ctx.i32_type().ptr_type().const_null(),
            ),
            "call_result",
        );
        let loaded_ptr = entry.build_load(ptr_arg, "loaded_ptr");

        let test_struct_ty = ctx.struct_type(TestStruct {
            first: ctx.u32_type(),
            second: ctx.u64_type(),
        });

        let test_struct_ptr = entry.build_alloca(test_struct_ty, "test_struct");
        let test_struct_second_ptr = entry.build_struct_gep(
            test_struct_ptr,
            TestStruct::SECOND,
            "test_struct_second_ptr",
        );
        let _test_struct_second = entry.build_load(test_struct_second_ptr, "test_struct_second");

        entry.build_return(Some(loaded_ptr));

        module.original.print_to_stderr();
    }
}
