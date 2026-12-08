use std::borrow::Borrow;

use inkwell::{types::BasicType, values::AnyValue};

use crate::{AsPointerType, HasContext, Wrapper};

crate::create_wrapper! {
    #[derive(Clone, Copy)]
    pub struct StructType[M][M] => inkwell::types::StructType<'ctx> {
        pub(crate) members: M
    }
}

pub unsafe trait StructMembers<'ctx>: Copy {
    fn get_member_types(&self) -> impl Borrow<[crate::BasicTypeEnum<'ctx>]>;
}

#[derive(Clone, Copy)]
pub struct StructElement<M, T> {
    index: u32,
    get_type: fn(&M) -> &T,
}
impl<S, T> StructElement<S, T> {
    pub const unsafe fn new(index: u32, get_type: fn(&S) -> &T) -> Self {
        Self { index, get_type }
    }
}

impl<'ctx, M: StructMembers<'ctx>> StructType<'ctx, M> {
    pub fn const_zero(&self) -> crate::Value<'ctx, StructType<'ctx, M>> {
        crate::Value {
            original: self.original.const_zero().as_any_value_enum(),
            ctx: self.get_context(),
            ty: *self,
        }
    }
}

impl<'ctx, F> crate::BasicBlock<'ctx, F> {
    pub fn build_struct_gep<M, T: crate::BasicType<'ctx>>(
        &self,
        ptr: crate::Value<'ctx, crate::PointerType<'ctx, StructType<'ctx, M>>>,
        element: StructElement<M, T>,
        name: &str,
    ) -> crate::Value<'ctx, crate::PointerType<'ctx, T>> {
        let indices = [
            self.get_context().get_original().i64_type().const_zero(),
            self.get_context()
                .get_original()
                .i32_type()
                .const_int(element.index as u64, false),
        ];

        let original = unsafe {
            self.builder
                .build_gep(
                    ptr.ty.pointee_ty.get_original().as_basic_type_enum(),
                    ptr.get_original().into_pointer_value(),
                    &indices,
                    name,
                )
                .unwrap()
        };

        let member_ty = (element.get_type)(&ptr.ty.pointee_ty.members);

        crate::Value {
            original: original.as_any_value_enum(),
            ctx: self.get_context(),
            ty: crate::PointerType {
                original: *member_ty.ptr_type().get_original(),
                ctx: self.get_context(),
                pointee_ty: *member_ty,
            },
        }
    }

    pub fn build_struct_extract<M, T: crate::BasicType<'ctx>>(
        &self,
        value: crate::Value<'ctx, StructType<'ctx, M>>,
        element: StructElement<M, T>,
        name: &str,
    ) -> crate::Value<'ctx, T> {
        crate::Value {
            original: self
                .builder
                .build_extract_value(
                    value.get_original().into_struct_value(),
                    element.index,
                    name,
                )
                .unwrap()
                .as_any_value_enum(),
            ctx: self.get_context(),
            ty: *(element.get_type)(&value.ty.members),
        }
    }

    pub fn build_struct_insert<M, T: crate::BasicType<'ctx>>(
        &self,
        value: crate::Value<'ctx, StructType<'ctx, M>>,
        element: StructElement<M, T>,
        element_value: crate::Value<'ctx, T>,
        name: &str,
    ) -> crate::Value<'ctx, StructType<'ctx, M>> {
        crate::Value {
            original: self
                .builder
                .build_insert_value(
                    value.get_original().into_struct_value(),
                    inkwell::values::BasicValueEnum::try_from(element_value.into_original())
                        .unwrap(),
                    element.index,
                    name,
                )
                .unwrap()
                .as_any_value_enum(),
            ctx: self.get_context(),
            ty: value.ty,
        }
    }
}

#[macro_export]
macro_rules! create_struct {
    (
        $(#[$attr:meta])*
        $vis:vis struct $name:ident $(
            [$($genericsdef:tt)*]
            [$($genericsuse:tt)*]
        )? { $(
            $fvis:vis $fname:ident: $ftype:ty
        ),* $(,)? }
    ) => {
        $(#[$attr])*
        $vis struct $name<'ctx, $($($genericsdef)*)?> { $(
            $fvis $fname: $ftype
        ),* }

        impl<'ctx, $($($genericsdef)*)?> $name<'ctx, $($($genericsuse)*)?> {
            $crate::create_struct!(@member_elements 0, [$($fname: $ftype,)*]);
        }

        unsafe impl<'ctx, $($($genericsdef)*)?> $crate::StructMembers<'ctx> for $name<'ctx, $($($genericsuse)*)?> {
            fn get_member_types(&self) -> impl ::std::borrow::Borrow<[$crate::BasicTypeEnum<'ctx>]> {
                use $crate::BasicType;

                ::pastey::paste! {
                    [
                        $( self.$fname.into_basic_type_enum() ),*
                    ]
                }
            }
        }
    };

    (@member_elements $index:expr, []) => { };
    (@member_elements $index:expr, [$name:ident: $type:ty, $($remaining:tt)*]) => {
        ::pastey::paste! {
            #[allow(unused)]
            pub const [<$name:upper>]: $crate::StructElement<Self, $type> = unsafe {
                $crate::StructElement::new(
                    $index,
                    |m| &m.$name
                )
            };

            $crate::create_struct!(@member_elements $index + 1, [$($remaining)*]);
        }
    };
}
