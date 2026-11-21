#[allow(unused_imports)] // The device modules import the shared traits through this
pub use crate::hw_traits::timer_base::*;
use crate::timer::{CompareLatchGroups, CounterLength};

/// The settings of a `TimerConfig` that only a Timer_B has. A Timer_A's config keeps the defaults, which
/// write nothing: no TAxCTL bits and no TBxTRGSEL.
#[derive(Default, Clone, Copy)]
pub struct TimerBSettings {
    pub counter_length: CounterLength,
    pub compare_latch_groups: CompareLatchGroups,
    /// The timer's TBxTRGSEL setter and whether to select the external pin.
    pub trgsel: Option<(fn(bool), bool)>,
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

    #[inline]
    pub fn write_other_regs(&self) {
        if let Some((set_trgsel, external)) = self.trgsel {
            set_trgsel(external);
        }
    }
}

/// The compare latch of a Timer_B capture/compare register. Timer_A has no compare latch.
#[allow(dead_code)] // For PWM on Timer_B, which buffers its duty cycle writes in the compare latch
pub trait CompareLatch<C>: CCRn<C> {
    /// Set when the compare latch loads (CLLD; SLAU445I Table 14-2).
    /// In up mode, settings 1 and 2 load immediately on the MSP430FR2x5x and MSP430FR247x
    /// (erratum TB25 in SLAZ695J and SLAZ726B).
    fn set_clld(&self, clld: u8);
    /// When the compare latch loads, see [`CompareLatch::set_clld`]
    fn clld_rd(&self) -> u8;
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

            impl $crate::hw_traits::timer_b::CompareLatch<$CCRn> for $TBx {
                #[inline(always)]
                fn set_clld(&self, clld: u8) {
                    self.$tbxcctln().modify(|_, w| unsafe { w.clld().bits(clld) });
                }

                #[inline(always)]
                fn clld_rd(&self) -> u8 { self.$tbxcctln().read().clld().bits() }
            }
        )*
    };
}
#[allow(unused_imports)]
pub(crate) use timer_b_impl;
