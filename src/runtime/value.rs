use itertools::Itertools;
use tw::BasicType;

pub fn emit_for_value_kind<'ctx, F>(
    types: &crate::types::Types<'ctx>,
    current_bb: tw::BasicBlock<'ctx, F>,
    value_kind: tw::Value<'ctx, crate::types::ValueKindType<'ctx>>,
    mut f: impl FnMut(crate::value::ValueKind, tw::BasicTypeEnum<'ctx>, tw::BasicBlock<'ctx, F>),
) {
    let default_bb = current_bb.append_basic_block("for_value_kind_default");
    default_bb.build_unreachable();

    let branches = [(
        crate::value::ValueKind::Num,
        types.num.into_basic_type_enum(),
        current_bb.append_basic_block("for_value_kind_num"),
    )];

    current_bb.build_switch(
        value_kind,
        &default_bb,
        &branches
            .iter()
            .map(|(kind, _, bb)| (types.value_kind.const_uint(*kind as u64), bb))
            .collect_vec(),
    );

    for (kind, ty, bb) in branches.into_iter() {
        f(kind, ty, bb)
    }
}
