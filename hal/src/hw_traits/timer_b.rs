#[allow(unused_imports)] // The device modules import the shared traits through this
pub use crate::hw_traits::timer_base::*;
use crate::timer::{CompareLatchGroups, CounterLength};

/// The settings of a `TimerConfig` that only a Timer_B has. A Timer_A's config keeps the defaults, which
/// write no TAxCTL bits.
#[derive(Default, Clone, Copy)]
pub struct TimerBSettings {
    pub counter_length: CounterLength,
    pub compare_latch_groups: CompareLatchGroups,
}

impl TimerBSettings {
    /// Their bits in TBxCTL, which `config_clock` writes along with the clock settings
    #[inline]
    pub fn ctl_bits(&self) -> u16 {
        // Timer_B-only fields in TBxCTL (SLAU445I Table 14-6).
        const TBCLGRP_OFFSET: u16 = 13;
        const CNTL_OFFSET: u16 = 11;
        (self.compare_latch_groups as u16) << TBCLGRP_OFFSET | (self.counter_length as u16) << CNTL_OFFSET
    }
}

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

        impl $crate::timer::TimerB for $TBx {}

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
