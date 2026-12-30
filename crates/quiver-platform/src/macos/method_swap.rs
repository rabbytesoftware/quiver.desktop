use objc2::ffi;
use objc2::runtime::{AnyClass, Imp, Sel};

pub(super) struct Swap {
    pub name: Sel,
    pub kept_as: Sel,
    pub with: Imp,
}

pub(super) unsafe fn swap_method(
    class: &AnyClass,
    swap: Swap,
) {
    let Some(original) = class.instance_method(swap.name) else {
        return;
    };
    let class = std::ptr::from_ref(class).cast_mut();
    unsafe {
        let types = ffi::method_getTypeEncoding(original);
        let added = ffi::class_addMethod(class, swap.kept_as, original.implementation(), types);
        if added.as_bool() {
            ffi::class_replaceMethod(class, swap.name, swap.with, types);
        }
    }
}
