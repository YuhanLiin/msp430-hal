#[allow(unused_imports)] // The device modules import the shared traits through this
pub use crate::hw_traits::timer_base::*;

#[allow(unused_macros)] // Not every device has a Timer_A
macro_rules! timer_a_impl {
    (
        $TAx:ident, $taxctl:ident, $taxex:ident, $taxiv:ident, $taxr:ident, // Timer registers
        $txclr:ident, $txifg:ident, $txidex:ident, $txie:ident, $txssel:ident, // Register field names
        $([$CCRn:ident, $taxcctln:ident, $taxccrn:ident]),* // CCR registers
    ) => {
        $crate::hw_traits::timer_base::timer_base_impl!(
            $TAx, $taxctl, $taxex, $taxiv, $taxr, $txclr, $txifg, $txidex, $txie, $txssel
        );

        $($crate::hw_traits::timer_base::ccrn_impl!($TAx, $taxctl, $CCRn, $taxcctln, $taxccrn, {
            // Timer_A compare writes aren't buffered; TI recommends stopping the timer first
            // (SLAU445I §13.2.4.2).
            #[inline(always)]
            fn set_ccrn(&self, count: u16) {
                $crate::hw_traits::timer_base::timer_stopped!(self.$taxctl(), {
                    self.$taxccrn().write(|w| unsafe { w.bits(count) })
                });
            }
        });)*
    };
}
#[allow(unused_imports)]
pub(crate) use timer_a_impl;
