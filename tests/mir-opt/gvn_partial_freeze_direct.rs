//@ test-mir-pass: GVN
// EMIT_MIR_FOR_EACH_PANIC_STRATEGY
// EMIT_MIR gvn_partial_freeze_direct.cmp_freeze.GVN.diff
// EMIT_MIR gvn_partial_freeze_direct.cmp_non_freeze.GVN.diff

use std::cell::UnsafeCell;

struct PartialFreeze {
    a: UnsafeCell<u32>,
    b: u32,
}

fn cmp_non_freeze(a: u32, b: u32, f: fn(&PartialFreeze)) -> bool {
    // CHECK-LABEL: fn cmp_non_freeze(
    // CHECK: _0 = Eq(
    let partial_freeze = PartialFreeze { a: UnsafeCell::new(a), b };
    f(&partial_freeze);
    a == unsafe { *partial_freeze.a.get() }
}

fn cmp_freeze(a: u32, b: u32, f: fn(&PartialFreeze)) -> bool {
    // CHECK-LABEL: fn cmp_freeze(
    // CHECK: _0 = Eq(
    let partial_freeze = PartialFreeze { a: UnsafeCell::new(a), b };
    f(&partial_freeze);
    b == partial_freeze.b
}
