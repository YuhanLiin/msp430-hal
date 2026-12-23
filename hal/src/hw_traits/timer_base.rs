// Shared Timer_A and Timer_B register access. See SLAU445I §§13.3 and 14.3 for the register maps.

use super::Steal;

// TASSEL/TBSSEL values
pub enum Tbssel {
    Tbxclk,
    Aclk,
    Smclk,
    Inclk,
}

/// Timer clock divider (ID).
pub enum TimerDiv {
    /// No division
    _1,
    /// Divide by 2
    _2,
    /// Divide by 4
    _4,
    /// Divide by 8
    _8,
}

/// Timer expansion clock divider (TAIDEX/TBIDEX), applied after the normal divider.
pub enum TimerExDiv {
    /// No division
    _1,
    /// Divide by 2
    _2,
    /// Divide by 3
    _3,
    /// Divide by 4
    _4,
    /// Divide by 5
    _5,
    /// Divide by 6
    _6,
    /// Divide by 7
    _7,
    /// Divide by 8
    _8,
}

// OUTMOD values
pub enum Outmod {
    Out,
    Set,
    ToggleReset,
    SetReset,
    Toggle,
    Reset,
    ToggleSet,
    ResetSet,
}

// CM values
pub enum Cm {
    NoCap,
    RisingEdge,
    FallingEdge,
    BothEdges,
}

// CCIS values
pub enum Ccis {
    InputA,
    InputB,
    Gnd,
    Vcc,
}

pub trait TimerBase: Steal {
    /// Reset the counter, divider, and count direction.
    fn reset(&self);

    /// Set to upmode, reset timer, and clear interrupts
    fn upmode(&self);
    /// Set to continuous mode, reset timer, and clear interrupts
    fn continuous(&self);
    /// Set to up/down mode, reset timer, and clear interrupts
    fn updown_mode(&self);
    /// Read the counting mode (MC).
    fn mode_rd(&self) -> u8;

    /// Set the clock source and divider along with any `other` bits of TAxCTL/TBxCTL.
    /// Pass `0` when no additional bits are needed.
    fn config_clock(&self, tbssel: Tbssel, div: TimerDiv, other: u16);

    /// Check if the timer is stopped.
    fn is_stopped(&self) -> bool;

    /// Stop the timer.
    fn stop(&self);

    /// Resume a stopped timer with an atomic write to MC.
    fn resume(&self, mode: RunningMode);

    /// Change the timer mode with a read-modify-write. Stop the timer first when switching modes
    /// (SLAU445I §§13.2.3 and 14.2.3).
    fn change_mode(&self, mode: Mode);

    /// Set the expansion clock divider.
    fn set_tbidex(&self, tbidex: TimerExDiv);

    fn tbifg_rd(&self) -> bool;
    fn tbifg_clr(&self);

    fn tbie_set(&self);
    fn tbie_clr(&self);

    // Reading TAxIV/TBxIV clears the highest-priority pending flag.
    fn tbxiv_rd(&self) -> u16;

    /// Get the current timer value.
    fn get_tbxr(&self) -> u16;
}

// MC values
#[derive(Copy, Clone, PartialEq, Eq)]
#[repr(u8)]
pub enum RunningMode {
    Up = 0b01,
    Continuous = 0b10,
    UpDown = 0b11,
}
#[repr(u8)]
pub enum Mode {
    Stop = 0b00,
    Up = 0b01,
    Continuous = 0b10,
    UpDown = 0b11,
}

// Accessors for one capture/compare block.
pub trait CCRn<C>: Steal {
    fn set_ccrn(&self, count: u16);
    fn get_ccrn(&self) -> u16;

    fn config_outmod(&self, outmod: Outmod);
    fn config_cap_mode(&self, cm: Cm, ccis: Ccis);

    fn ccifg_rd(&self) -> bool;
    fn ccifg_clr(&self);

    fn ccie_set(&self);
    fn ccie_clr(&self);

    fn cov_ccifg_rd(&self) -> (bool, bool);
    fn cov_ccifg_clr(&self);
    fn cov_clr(&self);

    /// Read the output mode (OUTMOD).
    fn outmod_rd(&self) -> u8;
    /// Switch between an output mode and its inverse by changing only the top OUTMOD bit.
    /// This avoids passing through mode 0 (SLAU445I §§13.2.5.1.3 and 14.2.5.1.3).
    fn set_outmod_high_bit(&self, set: bool);
    /// Switch the capture input between GND and VCC to trigger a software capture. Does nothing on input A
    /// or B, where it would select the other input instead.
    fn toggle_ccis_low_bit(&self);
}

/// Label for capture-compare register 0
pub struct CCR0;
/// Label for capture-compare register 1
pub struct CCR1;
/// Label for capture-compare register 2
pub struct CCR2;
/// Label for capture-compare register 3
pub struct CCR3;
/// Label for capture-compare register 4
pub struct CCR4;
/// Label for capture-compare register 5
pub struct CCR5;
/// Label for capture-compare register 6
pub struct CCR6;

// Pause without resetting the counter, then restore its mode. TI recommends stopping the timer
// before changing OUTMOD (SLAU445I §§13.2.7 and 14.2.7).
macro_rules! timer_stopped {
    ($ctl:expr, $body:expr) => {{
        let ctl = $ctl;
        let mc = ctl.read().mc().bits();
        let stop = $crate::hw_traits::timer_base::Mode::Stop as u8;
        if mc != stop {
            unsafe { ctl.clear_bits(|w| w.mc().bits(stop)) };
        }
        let ret = $body;
        if mc != stop {
            unsafe { ctl.set_bits(|w| w.mc().bits(mc)) };
        }
        ret
    }};
}
pub(crate) use timer_stopped;

// Implements `CCRn` for one capture/compare block. `set_ccrn`, which differs between Timer_A and Timer_B, is
// passed in as `$specific` by `timer_a_impl!` and `timer_b_impl!`.
macro_rules! ccrn_impl {
    ($TBx:ident, $tbxctl:ident, $CCRn:ident, $tbxcctln:ident, $tbxccrn:ident, { $($specific:tt)* }) => {
        impl CCRn<$CCRn> for $TBx {
            $($specific)*

            #[inline(always)]
            fn get_ccrn(&self) -> u16 { self.$tbxccrn().read().bits() }

            // A full register write also selects compare mode (CAP = 0).
            #[inline(always)]
            fn config_outmod(&self, outmod: Outmod) {
                $crate::hw_traits::timer_base::timer_stopped!(self.$tbxctl(), {
                    self.$tbxcctln().write(|w| unsafe { w.outmod().bits(outmod as u8) })
                });
            }

            #[inline(always)]
            fn config_cap_mode(&self, cm: Cm, ccis: Ccis) {
                // Synchronize capture with the timer clock as TI recommends (SLAU445I §§13.2.4.1 and 14.2.4.1).
                self.$tbxcctln().write(|w| unsafe { w
                    .cap().set_bit()
                    .scs().set_bit()
                    .cm().bits(cm as u8)
                    .ccis().bits(ccis as u8)
                });
            }

            #[inline(always)]
            fn ccifg_rd(&self) -> bool { self.$tbxcctln().read().ccifg().bit() }

            #[inline(always)]
            fn ccifg_clr(&self) {
                unsafe { self.$tbxcctln().clear_bits(|w| w.ccifg().clear_bit()) };
            }

            #[inline(always)]
            fn ccie_set(&self) { unsafe { self.$tbxcctln().set_bits(|w| w.ccie().set_bit()) }; }

            #[inline(always)]
            fn ccie_clr(&self) { unsafe { self.$tbxcctln().clear_bits(|w| w.ccie().clear_bit()) }; }

            #[inline(always)]
            fn cov_ccifg_rd(&self) -> (bool, bool) {
                let cctl = self.$tbxcctln().read();
                (cctl.cov().bit(), cctl.ccifg().bit())
            }

            // Hardware does not clear COV.
            #[inline(always)]
            fn cov_clr(&self) {
                unsafe { self.$tbxcctln().clear_bits(|w| w.cov().clear_bit()) };
            }

            #[inline(always)]
            fn cov_ccifg_clr(&self) {
                unsafe {
                    self.$tbxcctln().clear_bits(|w| w
                        .ccifg().clear_bit()
                        .cov().clear_bit())
                };
            }

            // OUTMOD occupies bits 7:5.
            #[inline(always)]
            fn outmod_rd(&self) -> u8 { (self.$tbxcctln().read().bits() >> 5) as u8 & 0b111 }

            #[inline(always)]
            fn set_outmod_high_bit(&self, set: bool) {
                $crate::hw_traits::timer_base::timer_stopped!(self.$tbxctl(), {
                    if set {
                        unsafe { self.$tbxcctln().set_bits(|w| w.bits(1 << 7)) };
                    } else {
                        unsafe { self.$tbxcctln().clear_bits(|w| w.bits(!(1 << 7))) };
                    }
                });
            }

            #[inline(always)]
            fn toggle_ccis_low_bit(&self) {
                // CCIS occupies bits 13:12: 10b is GND and 11b is VCC.
                if self.$tbxcctln().read().bits() & (1 << 13) != 0 {
                    self.$tbxcctln().modify(|r, w| unsafe { w.bits(r.bits() ^ (1 << 12)) });
                }
            }
        }
    };
}
pub(crate) use ccrn_impl;

// Implements the shared registers. The callers supply the Timer_A or Timer_B field names.
macro_rules! timer_base_impl {
    (
        $TBx:ident, $tbxctl:ident, $tbxex:ident, $tbxiv:ident, $tbxr:ident, // Timer registers
        $txclr:ident, $txifg:ident, $txidex:ident, $txie:ident, $txssel:ident // Register field names (differ between TimerA and TimerB)
    ) => {
        impl Steal for $TBx {
            #[inline(always)]
            unsafe fn steal() -> Self {
                $TBx::steal()
            }
        }

        impl TimerBase for $TBx {
            #[inline(always)]
            fn reset(&self) {
                unsafe { self.$tbxctl().set_bits(|w| w.$txclr().set_bit()) };
            }

            #[inline(always)]
            fn upmode(&self) {
                self.$tbxctl().modify(|r, w| {
                    unsafe { w.bits(r.bits())
                        .$txclr().set_bit()
                        .$txifg().clear_bit()
                        .mc().bits(Mode::Up as u8)
                    }
                });
            }

            #[inline(always)]
            fn continuous(&self) {
                self.$tbxctl().modify(|r, w| {
                    unsafe { w.bits(r.bits())
                        .$txclr().set_bit()
                        .$txifg().clear_bit()
                        .mc().bits(Mode::Continuous as u8)
                    }
                });
            }

            #[inline(always)]
            fn updown_mode(&self) {
                self.$tbxctl().modify(|r, w| {
                    unsafe { w.bits(r.bits())
                        .$txclr().set_bit()
                        .$txifg().clear_bit()
                        .mc().bits(Mode::UpDown as u8)
                    }
                });
            }

            #[inline(always)]
            fn mode_rd(&self) -> u8 {
                self.$tbxctl().read().mc().bits()
            }

            // Leave MC clear while configuring the clock (SLAU445I §§13.2.7 and 14.2.7).
            #[inline(always)]
            fn config_clock(&self, tbssel: Tbssel, div: TimerDiv, other: u16) {
                self.$tbxctl()
                    .write(|w| unsafe { w
                        .bits(other)
                        .$txssel().bits(tbssel as u8)
                        .id().bits(div as u8)
                    });
            }

            #[inline(always)]
            fn is_stopped(&self) -> bool {
                self.$tbxctl().read().mc().bits() == (Mode::Stop as u8)
            }

            #[inline(always)]
            fn stop(&self) {
                unsafe { self.$tbxctl().clear_bits(|w| w.mc().bits(Mode::Stop as u8)) };
            }

            #[inline(always)]
            fn change_mode(&self, mode: Mode) {
                self.$tbxctl().modify(|_,w| unsafe{ w.mc().bits(mode as u8) });
            }

            #[inline(always)]
            fn resume(&self, mode: RunningMode) {
                unsafe { self.$tbxctl().set_bits(|w| w.mc().bits(mode as u8)) };
            }

            #[inline(always)]
            fn set_tbidex(&self, tbidex: TimerExDiv) {
                self.$tbxex().write(|w| unsafe { w.$txidex().bits(tbidex as u8) });
            }

            #[inline(always)]
            fn tbifg_rd(&self) -> bool {
                self.$tbxctl().read().$txifg().bit()
            }

            #[inline(always)]
            fn tbifg_clr(&self) {
                unsafe { self.$tbxctl().clear_bits(|w| w.$txifg().clear_bit()) };
            }

            #[inline(always)]
            fn tbie_set(&self) {
                unsafe { self.$tbxctl().set_bits(|w| w.$txie().set_bit()) };
            }

            #[inline(always)]
            fn tbie_clr(&self) {
                unsafe { self.$tbxctl().clear_bits(|w| w.$txie().clear_bit()) };
            }

            #[inline(always)]
            fn tbxiv_rd(&self) -> u16 {
                self.$tbxiv().read().bits()
            }

            #[inline(always)]
            fn get_tbxr(&self) -> u16 {
                self.$tbxr().read().bits()
            }
        }
    };
}
pub(crate) use timer_base_impl;
