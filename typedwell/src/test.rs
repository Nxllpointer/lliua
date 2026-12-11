use crate::{AsFunctionType, AsPointerType, Wrapper};

macro_rules! __setup_test_function {
    ($ctx:ident, $module:ident $(, $function:ident $(: $function_ty:expr)?)*) => {
        let $ctx = &crate::Context::new();
        let $module = $ctx.create_module("test_module");
        $(
            let $function = $module.add_function(
                &::std::stringify!($function),
                $crate::test::setup_test_function!(@function_ty $ctx $($function_ty)?),
                None
            );
        )*
    };

    (@function_ty $ctx:ident) => { $ctx.void_type().function_type((), false) };
    (@function_ty $ctx:ident $function_ty:expr) => { $function_ty };
}

pub(crate) use __setup_test_function as setup_test_function;

macro_rules! __assert_module_snapshot {
    ($module:expr $(, $($settings:tt)*)?) => {
        {
            struct __Settings {
                optimize: bool
            }

            let settings = __Settings {
                $($($settings)* ,)?
                ..__Settings {
                    optimize: false
                }
            };

            $module.original.verify().expect("Module verification failed!");

            ::insta::with_settings!({
                snapshot_path => ::std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("snapshots")
            }, {
                let module_str = $module.to_string();
                ::insta::assert_snapshot!(module_str);

                if settings.optimize {
                    ::insta::with_settings!({snapshot_suffix => "optimized"}, {
                        crate::test::optimize_module(&$module);
                        let module_str_optimized = $module.to_string();
                        ::insta::assert_snapshot!(module_str_optimized);
                    });
                }
            });
        }
    };
}

pub(crate) use __assert_module_snapshot as assert_module_snapshot;

pub fn optimize_module<'ctx>(module: &crate::Module<'ctx>) {
    inkwell::targets::Target::initialize_x86(&Default::default());

    let triple = inkwell::targets::TargetTriple::create("x86_64-unknown-linux-gnu");
    let target = inkwell::targets::Target::from_triple(&triple).unwrap();
    let machine = target
        .create_target_machine_from_options(&triple, Default::default())
        .unwrap();

    module
        .get_original()
        .run_passes(
            "default<O3>",
            &machine,
            inkwell::passes::PassBuilderOptions::create(),
        )
        .unwrap();
}

#[test]
fn integration_test() {
    setup_test_function!(ctx, module, main: ctx.i32_type().function_type(
        (ctx.i32_type(), ctx.u32_type(), ctx.i32_type().ptr_type()),
        false,
    ));

    crate::create_struct! {
        #[derive(Clone, Copy)]
        struct TestStruct {
            first: crate::U32Type<'ctx>,
            second: crate::U64Type<'ctx>,
        }
    }

    let (_, _, ptr_arg) = main.get_args();
    let entry_bb = main.append_basic_block("entry");
    entry_bb.build_call(
        main,
        &(
            ctx.i32_type().const_sint(123),
            ctx.u32_type().const_uint(456),
            ctx.i32_type().ptr_type().const_null(),
        ),
        "call_result",
    );
    let loaded_ptr = entry_bb.build_load(ptr_arg, "loaded_ptr");

    let test_struct_ty = ctx.struct_type(TestStruct {
        first: ctx.u32_type(),
        second: ctx.u64_type(),
    });

    let test_struct_ptr = entry_bb.build_alloca(test_struct_ty, "test_struct");
    let test_struct_second_ptr = entry_bb.build_struct_gep(
        test_struct_ptr,
        TestStruct::SECOND,
        "test_struct_second_ptr",
    );
    let _test_struct_second = entry_bb.build_load(test_struct_second_ptr, "test_struct_second");

    entry_bb.build_return(Some(loaded_ptr));

    assert_module_snapshot!(module);
}
