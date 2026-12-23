# Change Log

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](http://keepachangelog.com/)
and this project adheres to [Semantic Versioning](http://semver.org/).

## [Unreleased]

- The example projects now link `libmul_f5`, so multiplication uses the hardware multiplier (MPY32): 16-bit products are about 5 times and 32/64-bit products about 10 times faster than with `libmul_none`. The commented-out `libmul_32` used the register addresses of other devices, which are PM5CTL0 here.
- Document the CRC module with references to the user's guide.
- Fixed `delay_ns()` and `delay_us()`, which waited whole milliseconds, at most 1 ms. They now wait the requested time, counted in MCLK cycles, plus about 60 MCLK cycles for the call. `SysDelay` also implements the embedded-hal 0.2 `DelayUs` now.
- Add `delay::delay_cycles()`, which busy-waits for at least a number of MCLK cycles, like TI's `__delay_cycles()`. It needs no configured clock and works in steps of 3 cycles: the count is rounded up to a multiple of 3, so a count above 0 waits at least 3 cycles.
- Document the backup memory, its LPM3.5 retention and its registers, with references to the user's guide.
- Fixed `InfoMemory::write()` and `into_unprotected()` switching off the program FRAM write protection (PFWP) until the next reset. `write()` now runs with interrupts disabled, as the user's guide recommends.
- Add `Pmm::take_reset_cause()`, which reports why the device reset, `Pmm::software_bor()` and `Pmm::software_por()`, and `Pmm::set_svsh()` to turn the high-side supply voltage supervisor off in LPM2 to LPM4.
- Add `Pmm::take_reset_cause()`, which reports why the device reset, `Pmm::trigger_bor_reset()` and `Pmm::trigger_por_reset()`, and `Pmm::set_voltage_supervisor_in_deep_lpm()` to turn the high-side supply voltage supervisor off in LPM2 to LPM4.
- The PMM is unlocked and locked again around each register write, and `enable_internal_reference()` waits until the reference has settled.
- Add `Pmm::enable_vref_output()`, which outputs the 1.2 V reference on the VREF+ pin. It starts the buffered bandgap (REFBGEN) and waits until it is ready (REFBGRDY).
- `Pmm::new()` and `Pmm::new_locked()` document the data sheets' order: configure the ports, then clear LOCKLPM5.
- Add the `reset_cause` example for the MSP430FR2476.
- Breaking: `Wdt::wait()` is only available in interval mode.
- The watchdog examples of all devices set the same 1 s timeout through `Wdt` and toggle the LED once per second.
- Fixed the MSP430FR2476 `gpio` and `gpio_interrupts` examples, which used the wrong LED pins, and the LED and button descriptions of the MSP430FR2355 examples, per the LaunchPad guides. The LED variable names of the MSP430FR2476 examples match the board.
- Add eCOMP edge flags, `Comparator::rising_edge_flag()`, `falling_edge_flag()` and `clear_edge_flags()`, and `Comparator::interrupt_source()` for the interrupt handler.
- Fixed on the MSP430FR2x5x: eCOMP input pins on alternate function 3.
- Add the `comparator_edges` example for the MSP430FR2476.
- Breaking: `ClockConfig::aclk_vloclk()` is no longer available on the MSP430FR25x2, which can't source ACLK from VLO.
- Breaking: the MSP430FR25x2 ADC is 10-bit with a 1.5 V reference only, so 12-bit results and the 2.0 V and 2.5 V references are not available there. Its analog inputs are now enabled with `to_adc_mode()` (SYSCFG2.ADCPCTLx), as on the MSP430FR2433; alternate function 3 selected CapTIvate.
- Fixed on the MSP430FR25x2: 256 bytes of information memory, pin functions as in the data sheet (CAP1.x only on the MSP430FR2522), and the MODCLK frequency constant, now the data sheet's typical 4.8 MHz.
- The MSP430FR25x2 capture and alternate examples capture on CCR2 and output SMCLK on P1.2.
- Breaking: the SAC amplifier modes only accept the inputs the user's guide supports (SLAU445I Table 20-1). `PositiveInput`, for the open-loop and non-inverting modes, no longer has a `Dac` variant; the inverting amplifier takes a `BiasInput` (OA+ or the DAC) and the buffer a `BufferInput` (OA+, the DAC or the paired amplifier).
- Add `DacConfig::configure_with_interrupts()` and `Dac::data_loaded()`, for the SAC DAC interrupt that requests new data after a timer-triggered load.
- GPIO batches now turn pin interrupts off while reconfiguring a port, and switch pins whose two function select bits both change through PxSELC. Pins a device doesn't have start out `Unavailable` and can't be used. On the MSP430FR2433 and MSP430FR25x2, a batch's `to_adc_mode()` and `from_adc_mode()` now set and clear the pin's ADCPCTL bit; before, they only changed its type.
- Fixed GPIO batches not turning the pin interrupts off while reconfiguring a port: PxIE was ORed with 0 instead of cleared.
- GPIO batches switch pins whose two function select bits both change through PxSELC, so they don't pass through another function on the way. Pins a device doesn't have start out `Unavailable` and can't be used.
- Add `to_output_low()` and `to_output_high()` for GPIO pins, since PxOUT is undefined after a reset.
- Fixed the TB0 clock input pin (TB0CLK) on the MSP430FR247x, which is P6.1, not P2.7.
- Fixed on the MSP430FR2x5x: pin directions as in the data sheet, and the SAC op-amp pins on P3 only on the MSP430FR235x.
- Fixed the TB0 clock input pin (TB0CLK) on the MSP430FR247x, which is P6.1, not P2.7.
- Fixed on the MSP430FR2x5x: the SAC op-amp pins on P3 only exist on the MSP430FR235x.
- Fixed on the MSP430FR2433: the ACLK output on P2.2 uses alternate function 2.
- A pin in an alternate function can switch directly to another one with `to_alternate1()`, `to_alternate2()` and `to_alternate3()`, without passing through GPIO. Before, these methods existed but couldn't be called on a single pin.
- Fixed `to_alternate1()`, `to_alternate2()` and `to_alternate3()` not being callable on a pin in an alternate function when its `ToAlternateN` impl only exists for one direction, such as MCLK on P1.3 of the MSP430FR247x. The pin switches directly to the other function, without passing through GPIO.
- Add the `gpio_alternate_switch` example for the MSP430FR2476.
- Add `TimerConfig::vloclk()`, for the timers that can be clocked from the VLO: TA0 and TA2 on the MSP430FR247x, and TA0 on the MSP430FR25x2.
- Add timer cascading: `TimerConfig::cascade()` clocks a timer from the CCR2 output of another timer, set up with `SubTimer::into_cascade_output()` or `PwmUninit::into_cascade_output()`, so that it counts the periods of that timer. Available for TA1 (from TA0) and TA3 (from TA2) on the MSP430FR247x, TA1 (from TA0) on the MSP430FR25x2, and TB1 (from TB0) on the MSP430FR2x5x.
- Add `TimerParts2` for timers with two capture/compare registers: TA2 and TA3 on the MSP430FR2433, which couldn't be used before. They aren't connected to any pins, so they work as timers only.
- `Timer::count()` takes the median of three reads, for timers clocked asynchronously to MCLK.
- Fixed on the MSP430FR247x: remapping the TA2 or TA3 pins cleared the other remap bits of SYSCFG3, including the eUSCI_A0 and eUSCI_B1 remapping.
- Fixed timer registers being written while the timer runs: a timer now stops while its output mode (OUTMOD) changes, and a Timer_A also while a new compare value (TAxCCRn) is written, as the user's guide recommends. A Timer_B keeps running, since its compare latches buffer the new TBxCCRn values.
- Add `TimerConfig::high_impedance_trigger()`. After reset, a high eCOMP output switches the outputs of some Timer_B peripherals to high impedance (eCOMP0 those of TB0 and TB1, eCOMP1 those of TB2 and TB3), which stops their PWM; this selects the TBxTRG pin instead, or nothing.
- Add `TimerConfig::counter_length()` for Timer_B, and `Timer::start_up_down()` for up/down counting. `Timer::resume()` now keeps the counting mode instead of switching to up mode.
- Add `TimerConfig::compare_latch_groups()` for Timer_B (TBCLGRP), which loads the compare latches of a group of capture/compare registers together, once all of them are written, for example PWM duty cycles that must change in the same period. Measured on an MSP430FR2476, the grouping works with center-aligned PWM, and not with edge-aligned PWM, whose compare latches load when the timer reaches the old duty cycle. The MSP430FR2476 example `pwm_center_aligned` groups the two outputs of its half bridge.
- Add the `timer_cascade` example for the MSP430FR2355, the `timer` example for the MSP430FR2433, the `timer_b_high_impedance`, `timer_b_modes`, `timer_cascade`, `timer_external_clock` and `timer_vloclk` examples for the MSP430FR2476 and the `timer_cascade` and `timer_vloclk` examples for the MSP430FR2522.
- Add ADC reference selection: `Adc::with_reference()` measures against the internal reference or external references on the VeREF+ and VeREF- pins instead of AVCC and AVSS.
- Add ADC sequences, repeated conversions and hardware triggers: `Adc::start_sequence()` takes a `ConversionConfig` (conversion mode, trigger source among software, the RTC, a timer and eCOMP0, pulse or extended sampling, back-to-back conversions), and `Adc::try_get_result()` and `Adc::stop_sequence()` go with it.
- Add the ADC window comparator, `Adc::set_window()`, and ADC interrupts: `Adc::enable_interrupts()`, `Adc::interrupt_flags()` and `Adc::interrupt_source()`.
- Add signed ADC results: after `AdcConfig::signed()`, the ADC returns its results as `i16`.
- The MSP430FR2433 and MSP430FR25x2 ADC examples sample long enough for their data sheets, and the MSP430FR2476 ADC examples moved off P1.1, which the LaunchPad's temperature sensor drives.
- Fixed `Adc::read_count()` returning the result of another pin when it was called for a second pin while the first pin's conversion was still pending.
- Breaking: `Adc::adc_get_result()` and `Adc::adc_is_busy()` are renamed to `get_result()` and `is_busy()`.
- Add the `adc_comparator_trigger`, `adc_reference`, `adc_sequence` and `vref_output` examples for the MSP430FR2476.
- Fixed the capture input pins of TA1 on the MSP430FR2433, which are P1.5 and P1.4, and of TB0 CCR6 on the MSP430FR247x, which is P4.4.
- Fixed `Capture::capture()` and `InterruptCapture::interrupt_capture()` missing an overcapture when a new capture arrived while they read the previous one. It is now reported as `OverCapture`.
- Breaking: input A of a capture pin that isn't connected is the new `NoCapturePin`, which can't be selected, instead of `()`: capture pin 0 of TA0 and TA1 on the MSP430FR2433, of TA1 on the MSP430FR247x and the MSP430FR25x2, and of TB2 and TB3 on the MSP430FR2x5x.
- Add `Capture::interrupt_capture()`, which reads a capture of CCR0 in CCR0's own interrupt handler, where servicing the interrupt has cleared the capture flag that `capture()` checks.
- Add captures started from software: the `config_capN_software()` methods and `Capture::trigger_capture()`.
- Add the `capture_frequency` and `capture_software` examples for the MSP430FR2476.
- Add `CaptureParts2`, for the timers with two capture/compare registers: TA2 and TA3 on the MSP430FR2433. They have no capture pins: they capture from software, and TA3 can capture the CCR0 and CCR1 outputs of TA2 on input B.
- The MSP430FR2476 `capture` example moved off P1.1, which the LaunchPad's temperature sensor drives, to P3.3, and prints on the backchannel UART. The `capture_intr` example names the pin it uses, P3.3.

## [v0.8.0] - 2026-08-14
- Changed name of project from `msp430fr2x5c-hal` to `msp430-hal` to better represent the scope of the project.
  - On the old `msp430fr2x5c-hal` crate, this added a build error telling users to switch to the new `msp430-hal` crate.
  - On the new crate `msp430-hal`, 0.8.0 is a no-change release from 0.7.0, just to keep version numbers in line.

## [v0.7.0] - 2026-08-11
- Add support for the MSP430FR25x2 subfamily.
- Add support for the MSP430FR247x subfamily.
- Add support for pin remapping on certain peripherals on certain devices (like the FR247x subfamily). For devices that don't support pin remapping this should be invisible for the most part.
- Add defmt support through `defmt` feature flag.
- Optimised GPIO toggling implementation
- Fixed a bug around enabling/disabling the PWM on the FR2433 Timer1 peripheral.

## [v0.6.1] - 2026-03-11
- Fix missing readme on crates.io

## [v0.6.0] - 2026-03-11
- The library now requires specifying a device feature (e.g. `msp430fr2355`) as part of the process to support more devices. Users must enable exactly one device feature that matches the device being targetted.
- The underlying MSP430FR2355 PAC version has been bumped to v0.6, which now uses svd2rust 0.37.1. This has changed the capitalisation of peripheral instances from `SCREAMING_CASE` to `snake_case`, e.g.`periph.WDT_A` is now `periph.wdt_a`. Peripheral type names have also changed case, and underscores have been omitted, e.g. `E_USCI_A0` is now `EUsciA0`. Both the HAL and PAC should be updated together to v0.6.
- Add initial support for the MSP430FR2433
- The `REFOCLK` and `VLOCLK` constants have been renamed to the more descriptive `REFOCLK_FREQ_HZ` and `VLOCLK_FREQ_HZ`.
- The frequency of MODCLK is now exported through the `MODCLK_FREQ_HZ` constant.
- Batch GPIO configuration now supports configuring pins to alternate modes
- Added Batch GPIO methods to set all pins in a port as inputs with either pullups or pulldowns. Useful for minimising power usage on unused pins, as leaving them in the default floating state can waste a lot of power through noise-induced schmitt trigger activations.
- The `pac::Sys` register block is now consumed by `Pmm::new()` and additionally returns an instance of `InfoMemory`. The `SYSCFGx` registers are touched internally by several peripherals in the HAL, but there was previously no mechanism to prevent users from accidentally modifying these registers afterwards. An instance of `pac::Sys` can be constructed unsafely using `pac::Sys::steal()` if it is required, but it is up to the user to ensure that control bits used by the HAL are not modified.
- Refactors to the Information Memory interface:
  - As above, rather than `InfoMemory::as_x()` methods consuming the `pac::Sys` register block, the `Pmm::new()` method returns an instance of `InfoMemory`.
  - `InfoMemory` now offers two modes of operation: The information memory is normally write protected, but `.write()` takes a closure where the info memory's write protection is temporarily disabled. Alternatively, `.into_unprotected()` disables the write protection entirely and returns a mutable reference to the underlying array.
- Fixed linker error in release mode in some examples: "undefined reference to `__mspabi_func_epilog`" by linking lgcc last in `.cargo/config.toml`. If you encounter this error in your project you can make the same fix.


## [v0.5.0] - 2025-10-30

### Additions
- Add support for low power modes
- Add SPI slave support. This includes modifying SPI configuration flow and `SpiErr`.
- Add support for I2C multi-master, slave, and master-slave roles.
- Add support for Smart Analog Combo and Enhanced Comparator modules (MSP430FR23xx only)
- Add support for reading from / writing to backup memory and information memory
- Add support for hardware CRC module
- Add implementations for embedded-hal 1.0 traits (including embedded-io and embedded-hal-nb).
- Support for delays when using sub-1MHz clock sources (e.g. ACLK, VLOCLK).
- Add methods to enable the internal voltage reference and temperature sensor.
- Add additional generic delay implementations for eh-0.2.7 DelayMs trait (u8, u32, i32).
- Derive `Debug` and `Copy` for `RecvError`.

### Changes
- MSRV updated to nightly-2023-09-01 (1.82) due to `msp430-rt` 0.4.1.
- Gate embedded-hal 0.2.7 implementations behind `embedded-hal-02` feature.
- Expose functionality from the traits dropped between eh-0.2.7 and eh-1.0 (ADC, timers, RTC, watchdog, etc.) as methods on structs instead.
- The SPI struct has been renamed from `SpiBus` to `Spi` to avoid naming conflicts with the new embedded-hal 1.0 trait `SpiBus`.
- Ensure crate builds successfully back to `nightly-2023-09-01`.
- Replace public references to `void::Void` with `core::convert::Infallible`.

### Bugfixes
- Fix SPI flushing bug.
- Fix GPIO pins labelled with incorrect SPI functionality for eUSCI A0 and A1.
- Fixed a bug that would sometimes cause an infinite loop during clock configuration (same bug mentioned in v0.4.0).
- Bring I2C implementation inline with the contracts mentioned in embedded-hal.

## [v0.4.1] - 2025-01-25

- Fix doc.rs build issue

## [v0.4.0] - 2025-01-22

- Add support for ADC interface
- Add support for SPI interface
- Add support for I2C interface
- Add `Delay` object, allowing for millisecond delays
- Change `ClockConfig::freeze` to return `Delay` in addition to its other return values
- Mitigate issue of device hanging after clock configuration by adding NOPs

## [v0.3.3] - 2022-12-24

- Bump `msp430fr2355` to v0.5.2 to ensure atomic PAC operations are single-instruction

## [v0.3.2] - 2022-10-26

- Bump `msp430fr2355` to v0.5.1
- Fix documentation generation on doc.rs

## [v0.3.1] - 2022-10-26

- Remove erroneous line in docs

## [v0.3.0] - 2022-10-26

- Bump `msp430fr2355` to v0.5
- Add CI pipeline
- Update dependencies to latest ecosystem versions
