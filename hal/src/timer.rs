//! Countdown timers
//!
//! Configures the board's TimerB peripherals into periodic countdown timers. Each peripheral
//! consists of a main timer and multiple "sub-timers". Sub-timers have their own thresholds and
//! interrupts but share their countdowns with their main timer: they are its capture/compare blocks.
//!
//! This module also contains traits used by other HAL modules that depend on TimerB, such as
//! `Capture` and `Pwm`.
//!
//! # Timer_B outputs and the comparators
//!
//! After reset, a high eCOMP output switches the associated Timer_B outputs to high impedance,
//! even if the comparator is being used for something else.
//! [`TimerConfig::high_impedance_trigger`] can select the TBxTRG pin instead or disable the trigger.

use crate::clock::{Aclk, Smclk};
use crate::hw_traits::timer_b::TimerBSettings;
use crate::hw_traits::timer_base::{CCRn, Outmod, RunningMode, Tbssel, TimerBase};
use crate::pin_mapping::*;
use core::convert::Infallible;
use core::marker::PhantomData;

pub use crate::hw_traits::timer_base::{
    TimerDiv, TimerExDiv, CCR0, CCR1, CCR2, CCR3, CCR4, CCR5, CCR6,
};

// Trait effectively sealed by CCRn
/// Trait indicating that the peripheral can be used as a sub-timer, PWM, or capture
pub trait CapCmp<C>: CCRn<C> {}
impl<T: CCRn<C>, C> CapCmp<C> for T {}

// Trait effectively sealed by TimerB
/// Trait indicating that the peripheral can be used as a timer
pub trait TimerPeriph<M: PinMap = DefaultMapping>: TimerBase + CapCmp<CCR0> {
    /// External clock pin type, or [`NoTbxclkPin`] if this timer has none.
    type Tbxclk;

    /// Additional configuration
    #[inline(always)]
    fn configure_pin_mapping() {}
}

/// Placeholder for timers without an external clock pin, such as TA2 and TA3 on the MSP430FR2433.
///
/// It has no values, so [`TimerConfig::tbclk`] can't be called for these timers.
pub type NoTbxclkPin = Infallible;

// Traits effectively sealed by CCRn
/// A timer with two capture/compare registers: TA2 and TA3 on the MSP430FR2433.
pub trait CapCmpTimer2<M: PinMap = DefaultMapping>: TimerPeriph<M> + CapCmp<CCR1> {}
/// A timer with three capture/compare registers: TB0–TB2 on the MSP430FR2x5x, TA0–TA3 on
/// the MSP430FR247x, or TA0 and TA1 on the MSP430FR2433 and MSP430FR25x2.
pub trait CapCmpTimer3<M: PinMap = DefaultMapping>:
    TimerPeriph<M> + CapCmp<CCR1> + CapCmp<CCR2>
{}
/// A timer with seven capture/compare registers: TB3 on the MSP430FR2x5x or TB0 on the MSP430FR247x.
pub trait CapCmpTimer7<M: PinMap = DefaultMapping>:
    TimerPeriph<M>
    + CapCmp<CCR1>
    + CapCmp<CCR2>
    + CapCmp<CCR3>
    + CapCmp<CCR4>
    + CapCmp<CCR5>
    + CapCmp<CCR6>
{}

// Trait effectively sealed by TimerBase
/// A Timer_B has buffered compare registers and a configurable counter length
/// (see [`TimerConfig::counter_length`]). Edge-aligned PWM uses a latch mode unaffected by
/// erratum TB25 (see [`crate::pwm`]).
pub trait TimerB: TimerBase {}

/// Timer_B counter width (CNTL), which sets the maximum count in continuous mode.
#[derive(Default, Copy, Clone, PartialEq, Eq, Debug)]
pub enum CounterLength {
    /// 16 bits (up to 0xFFFF), the reset default.
    #[default]
    _16Bit = 0,
    /// 12 bits (up to 0x0FFF).
    _12Bit = 1,
    /// 10 bits (up to 0x03FF).
    _10Bit = 2,
    /// 8 bits (up to 0x00FF).
    _8Bit = 3,
}

/// Which Timer_B compare latches load together (TBCLGRP; SLAU445I Table 14-3).
///
/// The guide documents the groups for seven-register timers. On TB0–TB2 of the MSP430FR2x5x,
/// `Pairs` groups TBxCL1 and TBxCL2; the guide doesn't specify how `Triples` or `All` behave there.
#[derive(Default, Copy, Clone, PartialEq, Eq, Debug)]
pub enum CompareLatchGroups {
    /// Each compare latch loads independently (the reset default).
    #[default]
    Independent = 0,
    /// TBxCL1 + TBxCL2, TBxCL3 + TBxCL4 and TBxCL5 + TBxCL6, controlled by TBxCCR1, TBxCCR3 and TBxCCR5;
    /// TBxCL0 on its own.
    Pairs = 1,
    /// TBxCL1 + TBxCL2 + TBxCL3 and TBxCL4 + TBxCL5 + TBxCL6, controlled by TBxCCR1 and TBxCCR4; TBxCL0 on its
    /// own.
    Triples = 2,
    /// TBxCL0 to TBxCL6 all together, controlled by TBxCCR1.
    All = 3,
}

/// The signal that switches all outputs of a Timer_B to high impedance.
pub enum HighImpedanceTrigger<'a, T> {
    /// A high comparator output (the reset default): eCOMP0 for TB0 and TB1, eCOMP1 for TB2 and TB3
    /// (SLASEC4D Table 6-20; SLASEO7C Table 9-17).
    Comparator,
    /// A high input on TBxTRG while it is configured for the trigger function.
    /// TB3 on the MSP430FR2x5x has no trigger pin.
    Pin(&'a dyn HighImpedancePin<T>),
    /// Nothing switches the outputs to high impedance.
    None,
}

/// Marker trait for the TBxTRG pin of a Timer_B in its trigger function, see [`HighImpedanceTrigger::Pin`]
///
/// On the MSP430FR2x5x, TB0TRG, TB1TRG, and TB2TRG are P1.2, P2.3, and P5.3. On the MSP430FR247x,
/// TB0TRG is P3.5.
pub trait HighImpedancePin<T> {}

/// Trait indicating a Timer_B whose outputs can be switched to high impedance, see
/// [`TimerConfig::high_impedance_trigger`]: TB0 to TB3 on the MSP430FR2x5x and TB0 on the MSP430FR247x.
pub trait HighImpedanceTimer: TimerB {
    #[doc(hidden)]
    /// Set TBxTRGSEL for the external pin; clear it for the comparator.
    fn set_trgsel(external: bool);
}

/// Implement [`HighImpedanceTimer`] using the timer's trigger select bit in SYSCFG2.
#[cfg(feature = "timer_b")]
macro_rules! high_impedance_timer_impl {
    ($timer:ty, $trgsel:ident) => {
        impl $crate::timer::HighImpedanceTimer for $timer {
            #[inline(always)]
            fn set_trgsel(external: bool) {
                let sys = unsafe { &*$crate::_pac::Sys::ptr() };
                if external {
                    unsafe { sys.syscfg2().set_bits(|w| w.$trgsel().set_bit()) };
                } else {
                    unsafe { sys.syscfg2().clear_bits(|w| w.$trgsel().clear_bit()) };
                }
            }
        }
    };
    // The TBxTRGSEL bit by its number in SYSCFG2, for a PAC that doesn't name it
    ($timer:ty, bit $bit:literal) => {
        impl $crate::timer::HighImpedanceTimer for $timer {
            #[inline(always)]
            fn set_trgsel(external: bool) {
                let sys = unsafe { &*$crate::_pac::Sys::ptr() };
                if external {
                    unsafe { sys.syscfg2().set_bits(|w| w.bits(1 << $bit)) };
                } else {
                    unsafe { sys.syscfg2().clear_bits(|w| w.bits(!(1 << $bit))) };
                }
            }
        }
    };
}
#[cfg(feature = "timer_b")]
pub(crate) use high_impedance_timer_impl;

// Traits effectively sealed by TimerBase
/// Trait indicating that the timer can be clocked from VLOCLK, see [`TimerConfig::vloclk`]
///
/// On these devices, the listed timers have their INCLK input wired to the VLO:
///
/// | Device                    | Timers   | Datasheet                      |
/// |---------------------------|----------|--------------------------------|
/// | MSP430FR2475, MSP430FR2476 | TA0, TA2 | SLASEO7C Tables 9-12 and 9-14   |
/// | MSP430FR2512, MSP430FR2522 | TA0      | SLASEE4C Figure 6-2             |
pub trait VloclkTimer: TimerBase {}

/// Trait indicating that the timer can be clocked by another timer, see [`TimerConfig::cascade`]
///
/// The timers below receive their source timer's CCR2 output on INCLK:
///
/// | Device                    | Timer ← `Source`    | Datasheet                    |
/// |---------------------------|---------------------|------------------------------|
/// | MSP430FR2475, MSP430FR2476 | TA1 ← TA0, TA3 ← TA2 | SLASEO7C Tables 9-13 and 9-14 |
/// | MSP430FR2512, MSP430FR2522 | TA1 ← TA0           | SLASEE4C Figure 6-2           |
/// | MSP430FR2x5x              | TB1 ← TB0           | SLASEC4D Table 6-17           |
pub trait CascadedTimer: TimerBase {
    /// Timer whose CCR2 output clocks this timer
    type Source: CapCmp<CCR2>;
}

/// The CCR2 output of timer `T`, set up to clock a [`CascadedTimer`] with
/// [`TimerConfig::cascade`]
///
/// The output rises when `T` wraps to zero, advancing the cascaded timer once per period.
/// The source period must be at least two counts.
pub struct CascadeOutput<T>(PhantomData<T>);

impl<T: CapCmp<CCR2>> CascadeOutput<T> {
    #[inline]
    pub(crate) fn new() -> Self {
        let timer = unsafe { T::steal() };
        // Reset/set mode raises the output at wraparound and lowers it at CCR2.
        // Using CCR2 = 0 would make both events coincide and leave the output low.
        CCRn::<CCR2>::set_ccrn(&timer, 1);
        CCRn::<CCR2>::config_outmod(&timer, Outmod::ResetSet);
        CascadeOutput(PhantomData)
    }
}

/// Configuration object for the TimerB peripheral
///
/// Used to configure `Timer`, `Capture`, and `Pwm`, which all use the TimerB peripheral.
pub struct TimerConfig<T, M = DefaultMapping>
where
    T: TimerPeriph<M>,
    M: PinMap,
{
    _timer: PhantomData<T>,
    sel: Tbssel,
    div: TimerDiv,
    ex_div: TimerExDiv,
    /// Settings unique to TimerB, left at their defaults on a TimerA
    timer_b_settings: TimerBSettings,
    _pin_map: PhantomData<M>,
}

impl<T, M> TimerConfig<T, M>
where
    T: TimerPeriph<M>,
    M: PinMap,
{
    #[inline]
    fn with_clock(sel: Tbssel) -> Self {
        TimerConfig {
            _timer: PhantomData,
            sel,
            div: TimerDiv::_1,
            ex_div: TimerExDiv::_1,
            timer_b_settings: Default::default(),
            _pin_map: PhantomData,
        }
    }

    /// Use ACLK as the timer clock.
    #[inline]
    pub fn aclk(_aclk: &Aclk) -> Self { Self::with_clock(Tbssel::Aclk) }

    /// Use SMCLK as the timer clock.
    #[inline]
    pub fn smclk(_smclk: &Smclk) -> Self { Self::with_clock(Tbssel::Smclk) }

    /// Use the timer's external clock pin.
    #[inline]
    pub fn tbclk(_pin: T::Tbxclk) -> Self { Self::with_clock(Tbssel::Tbxclk) }

    /// Configure the clock divider and expansion divider.
    #[inline]
    pub fn clk_div(self, div: TimerDiv, ex_div: TimerExDiv) -> Self {
        TimerConfig { div, ex_div, ..self }
    }

    #[inline]
    pub(crate) fn write_regs(self, timer: &T) {
        T::configure_pin_mapping();
        // Starting the timer resets the divider again, as required after a change to the
        // expansion divider (SLAU445I §§13.3.6 and 14.3.6).
        timer.reset();
        timer.set_tbidex(self.ex_div);
        // One write of TBxCTL, with CNTL and TBCLGRP from the Timer_B settings
        timer.config_clock(self.sel, self.div, self.timer_b_settings.ctl_bits());
        self.timer_b_settings.write_other_regs();
    }
}

impl<T, M> TimerConfig<T, M>
where
    T: TimerPeriph<M> + TimerB,
    M: PinMap,
{
    /// Set the Timer_B counter width, which determines when continuous mode wraps to zero.
    #[inline]
    pub fn counter_length(mut self, length: CounterLength) -> Self {
        self.timer_b_settings.counter_length = length;
        self
    }

    /// Configure compare-latch groups while the timer is stopped. A group loads at its controlling
    /// register's load event after every register in the group has been written, even if a value didn't
    /// change. With CLLD = 0, writes take effect individually instead (SLAU445I §14.2.4.2.2).
    ///
    /// On the tested MSP430FR2476, grouping worked only with CLLD = 1 or 2. CLLD = 3 loaded each latch
    /// independently in every counting mode. For PWM, use center-aligned mode with the controlling
    /// channel initialized; edge-aligned PWM uses CLLD = 3 because of erratum TB25 (see [`crate::pwm`]).
    #[inline]
    pub fn compare_latch_groups(mut self, groups: CompareLatchGroups) -> Self {
        self.timer_b_settings.compare_latch_groups = groups;
        self
    }
}

impl<T, M> TimerConfig<T, M>
where
    T: TimerPeriph<M> + HighImpedanceTimer,
    M: PinMap,
{
    /// Select what switches all outputs of this Timer_B to high impedance, see [`HighImpedanceTrigger`].
    #[inline]
    pub fn high_impedance_trigger(mut self, trigger: HighImpedanceTrigger<T>) -> Self {
        // Selecting the external source without configuring the pin's trigger function disables
        // the trigger (SLAU445I §14.2.5).
        let external = !matches!(trigger, HighImpedanceTrigger::Comparator);
        self.timer_b_settings.trgsel = Some((T::set_trgsel, external));
        self
    }
}

impl<T, M> TimerConfig<T, M>
where
    T: TimerPeriph<M> + VloclkTimer,
    M: PinMap,
{
    /// Use VLOCLK (nominally 10 kHz, ±50%) as the timer clock. See [`VloclkTimer`] for supported timers.
    #[inline]
    pub fn vloclk() -> Self { Self::with_clock(Tbssel::Inclk) }
}

impl<T, M> TimerConfig<T, M>
where
    T: TimerPeriph<M> + CascadedTimer,
    M: PinMap,
{
    /// Clock the timer from its source timer, advancing once per source period.
    /// See [`CascadedTimer`] for supported timers.
    ///
    /// Get `source` from [`SubTimer::into_cascade_output`]. A source period of 1 s lets this timer
    /// count seconds.
    #[inline]
    pub fn cascade(_source: &CascadeOutput<T::Source>) -> Self { Self::with_clock(Tbssel::Inclk) }
}

/// Main timer and sub-timer for timer peripherals with 2 capture-compare registers
///
/// See [`CapCmpTimer2`] for supported timers.
pub struct TimerParts2<T, M = DefaultMapping>
where
    T: CapCmpTimer2<M>,
    M: PinMap,
{
    /// Main timer
    pub timer: Timer<T, M>,
    /// Timer interrupt vector
    pub tbxiv: TBxIV<T>,
    /// Sub-timer 1 (CCR1)
    pub subtimer1: SubTimer<T, CCR1>,
}

impl<T, M> TimerParts2<T, M>
where
    T: CapCmpTimer2<M>,
    M: PinMap,
{
    /// Create new set of timers out of a TBx peripheral
    #[inline(always)]
    pub fn new(_timer: T, config: TimerConfig<T, M>) -> Self {
        config.write_regs(unsafe { &T::steal() });
        Self {
            timer: Timer::new(),
            tbxiv: TBxIV(PhantomData),
            subtimer1: SubTimer::new(),
        }
    }
}

/// Main timer and sub-timers for timer peripherals with 3 capture-compare registers
///
/// See [`CapCmpTimer3`] for supported timers.
pub struct TimerParts3<T, M = DefaultMapping>
where
    T: CapCmpTimer3<M>,
    M: PinMap,
{
    /// Main timer
    pub timer: Timer<T, M>,
    /// Timer interrupt vector
    pub tbxiv: TBxIV<T>,
    /// Sub-timer 1 (CCR1)
    pub subtimer1: SubTimer<T, CCR1>,
    /// Sub-timer 2 (CCR2)
    pub subtimer2: SubTimer<T, CCR2>,
}

impl<T, M> TimerParts3<T, M>
where
    T: CapCmpTimer3<M>,
    M: PinMap,
{
    /// Create new set of timers out of a TBx peripheral
    #[inline(always)]
    pub fn new(_timer: T, config: TimerConfig<T, M>) -> Self {
        config.write_regs(unsafe { &T::steal() });
        Self {
            timer: Timer::new(),
            tbxiv: TBxIV(PhantomData),
            subtimer1: SubTimer::new(),
            subtimer2: SubTimer::new(),
        }
    }
}

/// Main timer and sub-timers for timer peripherals with 7 capture-compare registers
///
/// See [`CapCmpTimer7`] for supported timers.
pub struct TimerParts7<T, M = DefaultMapping>
where
    T: CapCmpTimer7<M>,
    M: PinMap,
{
    /// Main timer
    pub timer: Timer<T, M>,
    /// Timer interrupt vector
    pub tbxiv: TBxIV<T>,
    /// Sub-timer 1 (CCR1)
    pub subtimer1: SubTimer<T, CCR1>,
    /// Sub-timer 2 (CCR2)
    pub subtimer2: SubTimer<T, CCR2>,
    /// Sub-timer 3 (CCR3)
    pub subtimer3: SubTimer<T, CCR3>,
    /// Sub-timer 4 (CCR4)
    pub subtimer4: SubTimer<T, CCR4>,
    /// Sub-timer 5 (CCR5)
    pub subtimer5: SubTimer<T, CCR5>,
    /// Sub-timer 6 (CCR6)
    pub subtimer6: SubTimer<T, CCR6>,
}

impl<T, M> TimerParts7<T, M>
where
    T: CapCmpTimer7<M>,
    M: PinMap,
{
    /// Create new set of timers out of a TBx peripheral
    #[inline(always)]
    pub fn new(_timer: T, config: TimerConfig<T, M>) -> Self {
        config.write_regs(unsafe { &T::steal() });
        Self {
            timer: Timer::new(),
            tbxiv: TBxIV(PhantomData),
            subtimer1: SubTimer::new(),
            subtimer2: SubTimer::new(),
            subtimer3: SubTimer::new(),
            subtimer4: SubTimer::new(),
            subtimer5: SubTimer::new(),
            subtimer6: SubTimer::new(),
        }
    }
}

/// Main periodic countdown timer
pub struct Timer<T: TimerPeriph<M>, M: PinMap = DefaultMapping> {
    /// The mode it counts in once started, for `resume()`
    mode: RunningMode,
    _timer: PhantomData<T>,
    _pin_map: PhantomData<M>,
}

impl<T, M> Timer<T, M>
where
    T: TimerPeriph<M>,
    M: PinMap,
{
    fn new() -> Self { Self { mode: RunningMode::Up, _timer: PhantomData, _pin_map: PhantomData } }
}

/// Sub-timer associated with a main timer
///
/// Each sub-timer has its own interrupt and threshold but shares the main timer's counter.
pub struct SubTimer<T: CapCmp<C>, C>(PhantomData<T>, PhantomData<C>);

impl<T: CapCmp<C>, C> SubTimer<T, C> {
    fn new() -> Self { Self(PhantomData, PhantomData) }
}

/// Interrupt source reported by TAxIV/TBxIV. CCR0 has a separate interrupt vector.
pub enum TimerVector {
    /// No pending interrupt
    NoInterrupt,
    /// Interrupt caused by sub-timer 1
    SubTimer1,
    /// Interrupt caused by sub-timer 2
    SubTimer2,
    /// Interrupt caused by sub-timer 3
    SubTimer3,
    /// Interrupt caused by sub-timer 4
    SubTimer4,
    /// Interrupt caused by sub-timer 5
    SubTimer5,
    /// Interrupt caused by sub-timer 6
    SubTimer6,
    /// Interrupt caused by main timer overflow
    MainTimer,
}

#[inline]
pub(crate) fn read_tbxiv<T: TimerBase>(timer: &T) -> TimerVector {
    // These are the only valid vector values (SLAU445I Tables 13-8 and 14-10).
    match timer.tbxiv_rd() {
        0 => TimerVector::NoInterrupt,
        2 => TimerVector::SubTimer1,
        4 => TimerVector::SubTimer2,
        6 => TimerVector::SubTimer3,
        8 => TimerVector::SubTimer4,
        10 => TimerVector::SubTimer5,
        12 => TimerVector::SubTimer6,
        14 => TimerVector::MainTimer,
        _ => unsafe { core::hint::unreachable_unchecked() },
    }
}

/// Interrupt vector register (TAxIV/TBxIV).
pub struct TBxIV<T>(PhantomData<T>);

impl<T: TimerBase> TBxIV<T> {
    #[inline]
    /// Read the highest-priority pending interrupt and clear its flag.
    pub fn interrupt_vector(&mut self) -> TimerVector {
        let timer = unsafe { T::steal() };
        read_tbxiv(&timer)
    }
}

impl<T, M> Timer<T, M>
where
    T: TimerPeriph<M>,
    M: PinMap,
{
    /// Enable timer countdown expiration interrupts.
    #[inline(always)]
    pub fn enable_interrupts(&mut self) {
        let timer = unsafe { T::steal() };
        timer.tbie_set();
    }

    /// Disable timer countdown expiration interrupts.
    #[inline(always)]
    pub fn disable_interrupts(&mut self) {
        let timer = unsafe { T::steal() };
        timer.tbie_clr();
    }

    #[inline]
    /// Clear the timer, set the count, and start in up mode.
    pub fn start(&mut self, count: u16) {
        let timer = unsafe { T::steal() };
        timer.stop();
        timer.set_ccrn(count);
        timer.upmode();
        self.mode = RunningMode::Up;
    }

    #[inline]
    /// Clear the timer and count up to `count` and back to zero. A period lasts `2 * count` cycles.
    /// [`wait()`](Timer::wait) returns once per period at zero. Sub-timers can fire in both directions
    /// (SLAU445I §§13.2.3.4 and 14.2.3.4).
    pub fn start_up_down(&mut self, count: u16) {
        let timer = unsafe { T::steal() };
        timer.stop();
        timer.set_ccrn(count);
        timer.updown_mode();
        self.mode = RunningMode::UpDown;
    }

    #[inline]
    /// Return `Ok(())` and clear the overflow flag at the end of a period; otherwise return `WouldBlock`.
    /// The flag is set when the timer wraps to zero in up mode or counts back to zero in up/down mode.
    pub fn wait(&mut self) -> nb::Result<(), Infallible> {
        let timer = unsafe { T::steal() };
        if timer.tbifg_rd() {
            timer.tbifg_clr();
            Ok(())
        } else {
            Err(nb::Error::WouldBlock)
        }
    }

    #[inline]
    /// Pause the timer at its current count.
    pub fn pause(&mut self) {
        let timer = unsafe { T::steal() };
        timer.stop();
    }

    #[inline]
    /// Resume counting from the current value in the previous mode and direction.
    pub fn resume(&mut self) {
        let timer = unsafe { T::steal() };
        timer.resume(self.mode);
    }

    #[inline]
    /// Get the current timer value.
    ///
    /// If the timer clock is asynchronous to MCLK, a read can be unreliable while it counts.
    /// This takes the median of three reads (see the TAxR/TBxR notes in SLAU445I §§13.2.1 and 14.2.1).
    pub fn count(&mut self) -> u16 {
        let timer = unsafe { T::steal() };
        let (a, b, c) = (timer.get_tbxr(), timer.get_tbxr(), timer.get_tbxr());
        a.min(b).max(a.max(b).min(c))
    }
}

impl<T: CapCmp<C>, C> SubTimer<T, C> {
    #[inline]
    /// Set the sub-timer threshold and clear its pending flag. The sub-timer fires when the main
    /// timer reaches that count, so its threshold must not exceed the main timer's threshold.
    ///
    /// On Timer_A this briefly pauses the main timer for the compare write (SLAU445I §13.2.4.2).
    pub fn set_count(&mut self, count: u16) {
        let timer = unsafe { T::steal() };
        timer.set_ccrn(count);
        timer.ccifg_clr();
    }

    #[inline]
    /// Wait for the sub-timer to fire and clear its pending flag.
    pub fn wait(&mut self) -> nb::Result<(), Infallible> {
        let timer = unsafe { T::steal() };
        if timer.ccifg_rd() {
            timer.ccifg_clr();
            Ok(())
        } else {
            Err(nb::Error::WouldBlock)
        }
    }

    #[inline(always)]
    /// Enable the sub-timer interrupts.
    pub fn enable_interrupts(&mut self) {
        let timer = unsafe { T::steal() };
        timer.ccie_set();
    }

    #[inline(always)]
    /// Disable the sub-timer interrupts.
    pub fn disable_interrupts(&mut self) {
        let timer = unsafe { T::steal() };
        timer.ccie_clr();
    }
}

impl<T: CapCmp<CCR2>> SubTimer<T, CCR2> {
    #[inline]
    /// Use CCR2 to clock a cascaded timer instead. See [`TimerConfig::cascade`].
    pub fn into_cascade_output(self) -> CascadeOutput<T> { CascadeOutput::new() }
}

#[cfg(feature = "embedded-hal-02")]
mod ehal02 {
    use super::*;
    use embedded_hal_02::timer::{Cancel, CountDown, Periodic};

    impl<T, M> CountDown for Timer<T, M>
    where
        T: TimerPeriph<M> + CapCmp<CCR0>,
        M: PinMap,
    {
        type Time = u16;

        #[inline]
        fn start<U: Into<Self::Time>>(&mut self, count: U) { self.start(count.into()) }

        #[inline]
        fn wait(&mut self) -> nb::Result<(), void::Void> {
            self.wait().map_err(|_| nb::Error::WouldBlock)
        }
    }

    impl<T, M> Cancel for Timer<T, M>
    where
        T: TimerPeriph<M> + CapCmp<CCR0>,
        M: PinMap,
    {
        type Error = void::Void;

        #[inline(always)]
        fn cancel(&mut self) -> Result<(), Self::Error> {
            self.pause();
            Ok(())
        }
    }

    impl<T, M> Periodic for Timer<T, M>
    where
        T: TimerPeriph<M>,
        M: PinMap,
    {}
}
