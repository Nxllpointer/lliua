use crate::{HasContext, Wrapper};

pub use inkwell::module::Linkage;
use inkwell::values::AnyValue;

crate::create_wrapper! {
    pub struct Module => inkwell::module::Module<'ctx> {}
}

impl<'ctx> Module<'ctx> {
    pub fn add_function<A, R>(
        &self,
        name: &str,
        ty: crate::FunctionType<'ctx, A, R>,
        linkage: Option<Linkage>,
    ) -> crate::Value<'ctx, crate::FunctionType<'ctx, A, R>> {
        crate::Value {
            original: self
                .get_original()
                .add_function(name, *ty.get_original(), linkage)
                .as_any_value_enum(),
            ctx: self.get_context(),
            ty,
        }
    }
}

impl<'ctx> ToString for Module<'ctx> {
    fn to_string(&self) -> String {
        self.get_original().to_string()
    }
}
