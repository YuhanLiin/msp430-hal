#[allow(unused_imports)] // The device modules import the shared traits through this
pub use crate::hw_traits::timer_base::*;

#[allow(unused_macros)] // Not every device has a Timer_B
macro_rules! timer_b_impl {
    (
        $TBx:ident, $tbxctl:ident, $tbxex:ident, $tbxiv:ident, $tbxr:ident, // Timer registers
        $txclr:ident, $txifg:ident, $txidex:ident, $txie:ident, $txssel:ident, // Register field names
        $([$CCRn:ident, $tbxcctln:ident, $tbxccrn:ident]),* // CCR registers
    ) => {
        $crate::hw_traits::timer_base::timer_base_impl!(
            $TBx, $tbxctl, $tbxex, $tbxiv, $tbxr, $txclr, $txifg, $txidex, $txie, $txssel
        );

        $(
            $crate::hw_traits::timer_base::ccrn_impl!($TBx, $tbxctl, $CCRn, $tbxcctln, $tbxccrn, {
                // Timer_B can keep running: compare writes are buffered in the latches.
                #[inline(always)]
                fn set_ccrn(&self, count: u16) {
                    self.$tbxccrn().write(|w| unsafe { w.bits(count) });
                }
            });
        )*
    };
}
#[allow(unused_imports)]
pub(crate) use timer_b_impl;
