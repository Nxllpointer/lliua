use tw::{AsArrayType, AsFunctionType, AsPointerType};

mod runtime;
mod stacks;
mod types;
mod value;

pub fn compile() {
    Lliua::with_new(|lliua| {
        let main = lliua.module.add_function(
            "main",
            lliua.ctx.i32_type().function_type((), false),
            Some(tw::Linkage::External),
        );

        let entry = main.append_basic_block("entry");
        lliua.build_call_printf(
            &entry,
            "Starting Uiua execution! %d\n",
            &[lliua.ctx.u32_type().const_uint(123).into_basic_value_enum()],
        );

        let shape_ptr = entry.build_alloca(lliua.types.dim.array_type(3), "shape_ptr");
        entry.build_store(
            entry.build_array_gep(shape_ptr, lliua.ctx.u64_type().const_uint(0), ""),
            lliua.types.dim.const_uint(2),
        );
        entry.build_store(
            entry.build_array_gep(shape_ptr, lliua.ctx.u64_type().const_uint(1), ""),
            lliua.types.dim.const_uint(2),
        );
        entry.build_store(
            entry.build_array_gep(shape_ptr, lliua.ctx.u64_type().const_uint(2), ""),
            lliua.types.dim.const_uint(2),
        );

        let value = lliua
            .alloc_value(
                &entry,
                &crate::stacks::Stacks::default(),
                lliua
                    .types
                    .value_kind
                    .const_uint(crate::value::ValueKind::Num as u64),
                lliua.types.dim_count.const_uint(3),
                shape_ptr,
                "",
            )
            .as_concrete();

        let data_ptr = entry.build_load(
            entry.build_struct_gep(value, crate::value::RtValue::DATA_PTR, ""),
            "",
        );
        let test_elem_ptr = entry.build_array_gep(
            unsafe {
                data_ptr
                    .into_any_value_enum()
                    .into_typed(lliua.types.num.array_type(0).ptr_type())
            },
            lliua.ctx.u32_type().const_uint(2),
            "",
        );
        entry.build_store(test_elem_ptr, lliua.types.num.const_float(1.234567));

        lliua.print_value(&entry, value);

        entry.build_return(Some(lliua.ctx.i32_type().const_sint(456)));

        println!("{}", lliua.module.to_string());
    });
}

pub struct Lliua<'ctx> {
    ctx: &'ctx tw::Context,
    module: tw::Module<'ctx>,
    types: crate::types::Types<'ctx>,
    alloc_value_fn: tw::Value<'ctx, crate::types::AllocValueFn<'ctx>>,
    print_value_fn: tw::Value<'ctx, crate::types::PrintValueFn<'ctx>>,
    printf: tw::Value<'ctx, crate::types::PrintfType<'ctx>>,
}

impl Lliua<'_> {
    fn with_new<R>(block: impl FnOnce(&mut Lliua) -> R) -> R {
        let ctx = tw::Context::new();
        let module = ctx.create_module("lliua_program");
        let types = crate::types::Types::new(&ctx);

        let printf = module.add_function("printf", types.printf, Some(tw::Linkage::External));
        let alloc_value_fn = crate::runtime::alloc::create_alloc_value_fn(&ctx, &module, &types);
        let print_value_fn =
            crate::runtime::value::create_print_value_fn(&ctx, &module, &types, printf);

        let mut lliua = Lliua {
            ctx: &ctx,
            module,
            types,
            alloc_value_fn,
            print_value_fn,
            printf,
        };

        block(&mut lliua)
    }
}

impl<'ctx> Lliua<'ctx> {
    fn build_call_printf<F>(
        &self,
        bb: &tw::BasicBlock<'ctx, F>,
        format: &str,
        values: &[tw::Value<'ctx, tw::BasicTypeEnum<'ctx>>],
    ) {
        let format_string = self.ctx.const_string(format!("{format}\0").as_bytes());
        let format_str_ptr = bb.build_alloca(*format_string.get_type(), "format_str");
        bb.build_store(format_str_ptr, format_string);

        bb.build_variadic_call(self.printf, &(format_str_ptr.decay_array(),), values, "");
    }
}
