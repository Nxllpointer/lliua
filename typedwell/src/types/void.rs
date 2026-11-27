crate::create_wrapper! {
    #[derive(Clone, Copy)]
    pub struct VoidType => inkwell::types::VoidType<'ctx> {}
}
