#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![doc = "Peripheral access API (generated using chiptool v0.1.0 (d54bc66 2026-11-16))"]
#[derive(Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Interrupt {
    #[doc = "0 - DMA0_DMA4"]
    DMA0_DMA4 = 0,
    #[doc = "1 - DMA1_DMA5"]
    DMA1_DMA5 = 1,
    #[doc = "2 - DMA2_DMA6"]
    DMA2_DMA6 = 2,
    #[doc = "3 - DMA3_DMA7"]
    DMA3_DMA7 = 3,
    #[doc = "4 - DMA_ERROR"]
    DMA_ERROR = 4,
    #[doc = "5 - FLEXIO0"]
    FLEXIO0 = 5,
    #[doc = "6 - TPM0"]
    TPM0 = 6,
    #[doc = "7 - TPM1"]
    TPM1 = 7,
    #[doc = "8 - TPM2"]
    TPM2 = 8,
    #[doc = "9 - PIT0"]
    PIT0 = 9,
    #[doc = "10 - SPI0"]
    SPI0 = 10,
    #[doc = "11 - EMVSIM0"]
    EMVSIM0 = 11,
    #[doc = "12 - LPUART0"]
    LPUART0 = 12,
    #[doc = "13 - LPUART1"]
    LPUART1 = 13,
    #[doc = "14 - I2C0"]
    I2C0 = 14,
    #[doc = "15 - QSPI0"]
    QSPI0 = 15,
    #[doc = "17 - PORTA"]
    PORTA = 17,
    #[doc = "18 - PORTB"]
    PORTB = 18,
    #[doc = "19 - PORTC"]
    PORTC = 19,
    #[doc = "20 - PORTD"]
    PORTD = 20,
    #[doc = "21 - PORTE"]
    PORTE = 21,
    #[doc = "22 - LLWU"]
    LLWU = 22,
    #[doc = "23 - LTC0"]
    LTC0 = 23,
    #[doc = "24 - USB0"]
    USB0 = 24,
    #[doc = "25 - ADC0"]
    ADC0 = 25,
    #[doc = "26 - LPTMR0"]
    LPTMR0 = 26,
    #[doc = "27 - RTC_SECONDS"]
    RTC_SECONDS = 27,
    #[doc = "28 - INTMUX0_0"]
    INTMUX0_0 = 28,
    #[doc = "29 - INTMUX0_1"]
    INTMUX0_1 = 29,
    #[doc = "30 - INTMUX0_2"]
    INTMUX0_2 = 30,
    #[doc = "31 - INTMUX0_3"]
    INTMUX0_3 = 31,
}
unsafe impl cortex_m::interrupt::InterruptNumber for Interrupt {
    #[inline(always)]
    fn number(self) -> u16 {
        self as u16
    }
}
#[cfg(feature = "rt")]
mod _vectors;
#[doc = "AIPS-Lite Bridge"]
pub const AIPS: aips::Aips = unsafe { aips::Aips::from_ptr(0x4000_0000usize as _) };
#[doc = "Enhanced direct memory access controller"]
pub const DMA: dma::Dma = unsafe { dma::Dma::from_ptr(0x4000_8000usize as _) };
#[doc = "Memory protection unit"]
pub const MPU: mpu::Mpu = unsafe { mpu::Mpu::from_ptr(0x4000_d000usize as _) };
#[doc = "Flash Memory Interface"]
pub const FTFA: ftfa::Ftfa = unsafe { ftfa::Ftfa::from_ptr(0x4002_0000usize as _) };
#[doc = "DMA channel multiplexor"]
pub const DMAMUX: dmamux::Dmamux = unsafe { dmamux::Dmamux::from_ptr(0x4002_1000usize as _) };
#[doc = "Interrupt Multiplexer"]
pub const INTMUX0: intmux::Intmux = unsafe { intmux::Intmux::from_ptr(0x4002_4000usize as _) };
#[doc = "TRNG0"]
pub const TRNG0: trng::Trng = unsafe { trng::Trng::from_ptr(0x4002_5000usize as _) };
#[doc = "Serial Peripheral Interface"]
pub const SPI0: spi::Spi = unsafe { spi::Spi::from_ptr(0x4002_c000usize as _) };
#[doc = "Serial Peripheral Interface"]
pub const SPI1: spi::Spi = unsafe { spi::Spi::from_ptr(0x4002_d000usize as _) };
#[doc = "Cyclic Redundancy Check"]
pub const CRC: crc::Crc = unsafe { crc::Crc::from_ptr(0x4003_2000usize as _) };
#[doc = "Periodic Interrupt Timer"]
pub const PIT0: pit::Pit = unsafe { pit::Pit::from_ptr(0x4003_7000usize as _) };
#[doc = "Timer/PWM Module"]
pub const TPM0: tpm::Tpm = unsafe { tpm::Tpm::from_ptr(0x4003_8000usize as _) };
#[doc = "Timer/PWM Module"]
pub const TPM1: tpm_small::Tpm = unsafe { tpm_small::Tpm::from_ptr(0x4003_9000usize as _) };
#[doc = "Timer/PWM Module"]
pub const TPM2: tpm_small::Tpm = unsafe { tpm_small::Tpm::from_ptr(0x4003_a000usize as _) };
#[doc = "Analog-to-Digital Converter"]
pub const ADC0: adc::Adc = unsafe { adc::Adc::from_ptr(0x4003_b000usize as _) };
#[doc = "Secure Real Time Clock"]
pub const RTC: rtc::Rtc = unsafe { rtc::Rtc::from_ptr(0x4003_d000usize as _) };
#[doc = "VBAT register file"]
pub const RFVBAT: rfvbat::Rfvbat = unsafe { rfvbat::Rfvbat::from_ptr(0x4003_e000usize as _) };
#[doc = "12-Bit Digital-to-Analog Converter"]
pub const DAC0: dac::Dac = unsafe { dac::Dac::from_ptr(0x4003_f000usize as _) };
#[doc = "Low Power Timer"]
pub const LPTMR0: lptmr::Lptmr = unsafe { lptmr::Lptmr::from_ptr(0x4004_0000usize as _) };
#[doc = "System register file"]
pub const RFSYS: rfsys::Rfsys = unsafe { rfsys::Rfsys::from_ptr(0x4004_1000usize as _) };
#[doc = "Low Power Timer"]
pub const LPTMR1: lptmr::Lptmr = unsafe { lptmr::Lptmr::from_ptr(0x4004_4000usize as _) };
#[doc = "Touch sense input"]
pub const TSI0: tsi::Tsi = unsafe { tsi::Tsi::from_ptr(0x4004_5000usize as _) };
#[doc = "System Integration Module"]
pub const SIM: sim::Sim = unsafe { sim::Sim::from_ptr(0x4004_7000usize as _) };
#[doc = "Pin Control and Interrupts"]
pub const PORTA: port::Port = unsafe { port::Port::from_ptr(0x4004_9000usize as _) };
#[doc = "Pin Control and Interrupts"]
pub const PORTB: port::Port = unsafe { port::Port::from_ptr(0x4004_a000usize as _) };
#[doc = "Pin Control and Interrupts"]
pub const PORTC: port::Port = unsafe { port::Port::from_ptr(0x4004_b000usize as _) };
#[doc = "Pin Control and Interrupts"]
pub const PORTD: port::Port = unsafe { port::Port::from_ptr(0x4004_c000usize as _) };
#[doc = "Pin Control and Interrupts"]
pub const PORTE: port::Port = unsafe { port::Port::from_ptr(0x4004_d000usize as _) };
#[doc = "EMVSIM"]
pub const EMVSIM0: emvsim::Emvsim = unsafe { emvsim::Emvsim::from_ptr(0x4004_e000usize as _) };
#[doc = "EMVSIM"]
pub const EMVSIM1: emvsim::Emvsim = unsafe { emvsim::Emvsim::from_ptr(0x4004_f000usize as _) };
#[doc = "LTC"]
pub const LTC0: ltc::Ltc = unsafe { ltc::Ltc::from_ptr(0x4005_1000usize as _) };
#[doc = "Generation 2008 Watchdog Timer"]
pub const WDOG: wdog::Wdog = unsafe { wdog::Wdog::from_ptr(0x4005_2000usize as _) };
#[doc = "Universal Asynchronous Receiver/Transmitter"]
pub const LPUART0: lpuart::Lpuart = unsafe { lpuart::Lpuart::from_ptr(0x4005_4000usize as _) };
#[doc = "Universal Asynchronous Receiver/Transmitter"]
pub const LPUART1: lpuart::Lpuart = unsafe { lpuart::Lpuart::from_ptr(0x4005_5000usize as _) };
#[doc = "Universal Asynchronous Receiver/Transmitter"]
pub const LPUART2: lpuart::Lpuart = unsafe { lpuart::Lpuart::from_ptr(0x4005_6000usize as _) };
#[doc = "QuadSPI"]
pub const QSPI0: qspi::Qspi = unsafe { qspi::Qspi::from_ptr(0x4005_a000usize as _) };
#[doc = "The FLEXIO Memory Map/Register Definition can be found here."]
pub const FLEXIO0: flexio::Flexio = unsafe { flexio::Flexio::from_ptr(0x4005_f000usize as _) };
#[doc = "External Watchdog Monitor"]
pub const EWM: ewm::Ewm = unsafe { ewm::Ewm::from_ptr(0x4006_1000usize as _) };
#[doc = "Multipurpose Clock Generator module"]
pub const MCG: mcg::Mcg = unsafe { mcg::Mcg::from_ptr(0x4006_4000usize as _) };
#[doc = "Oscillator"]
pub const OSC: osc::Osc = unsafe { osc::Osc::from_ptr(0x4006_5000usize as _) };
#[doc = "Inter-Integrated Circuit"]
pub const I2C0: i2c::I2c = unsafe { i2c::I2c::from_ptr(0x4006_6000usize as _) };
#[doc = "Inter-Integrated Circuit"]
pub const I2C1: i2c::I2c = unsafe { i2c::I2c::from_ptr(0x4006_7000usize as _) };
#[doc = "Universal Serial Bus, OTG Capable Controller"]
pub const USB0: usb::Usb = unsafe { usb::Usb::from_ptr(0x4007_2000usize as _) };
#[doc = "High-Speed Comparator (CMP), Voltage Reference (VREF) Digital-to-Analog Converter (DAC), and Analog Mux (ANMUX)"]
pub const CMP0: cmp::Cmp = unsafe { cmp::Cmp::from_ptr(0x4007_3000usize as _) };
#[doc = "Voltage Reference"]
pub const VREF: vref::Vref = unsafe { vref::Vref::from_ptr(0x4007_4000usize as _) };
#[doc = "Low leakage wakeup unit"]
pub const LLWU: llwu::Llwu = unsafe { llwu::Llwu::from_ptr(0x4007_c000usize as _) };
#[doc = "Power Management Controller"]
pub const PMC: pmc::Pmc = unsafe { pmc::Pmc::from_ptr(0x4007_d000usize as _) };
#[doc = "System Mode Controller"]
pub const SMC: smc::Smc = unsafe { smc::Smc::from_ptr(0x4007_e000usize as _) };
#[doc = "Reset Control Module"]
pub const RCM: rcm::Rcm = unsafe { rcm::Rcm::from_ptr(0x4007_f000usize as _) };
#[doc = "General Purpose Input/Output"]
pub const GPIOA: gpio::Gpio = unsafe { gpio::Gpio::from_ptr(0x400f_f000usize as _) };
#[doc = "General Purpose Input/Output"]
pub const GPIOB: gpio::Gpio = unsafe { gpio::Gpio::from_ptr(0x400f_f040usize as _) };
#[doc = "General Purpose Input/Output"]
pub const GPIOC: gpio::Gpio = unsafe { gpio::Gpio::from_ptr(0x400f_f080usize as _) };
#[doc = "General Purpose Input/Output"]
pub const GPIOD: gpio::Gpio = unsafe { gpio::Gpio::from_ptr(0x400f_f0c0usize as _) };
#[doc = "General Purpose Input/Output"]
pub const GPIOE: gpio::Gpio = unsafe { gpio::Gpio::from_ptr(0x400f_f100usize as _) };
#[doc = "Micro Trace Buffer"]
pub const MTB: mtb::Mtb = unsafe { mtb::Mtb::from_ptr(0xf000_0000usize as _) };
#[doc = "MTB data watchpoint and trace"]
pub const MTBDWT: mtbdwt::Mtbdwt = unsafe { mtbdwt::Mtbdwt::from_ptr(0xf000_1000usize as _) };
#[doc = "System ROM"]
pub const ROM: rom::Rom = unsafe { rom::Rom::from_ptr(0xf000_2000usize as _) };
#[doc = "Core Platform Miscellaneous Control Module"]
pub const MCM: mcm::Mcm = unsafe { mcm::Mcm::from_ptr(0xf000_3000usize as _) };
#[doc = "General Purpose Input/Output"]
pub const FGPIOA: gpio::Gpio = unsafe { gpio::Gpio::from_ptr(0xf800_0000usize as _) };
#[doc = "General Purpose Input/Output"]
pub const FGPIOB: gpio::Gpio = unsafe { gpio::Gpio::from_ptr(0xf800_0040usize as _) };
#[doc = "General Purpose Input/Output"]
pub const FGPIOC: gpio::Gpio = unsafe { gpio::Gpio::from_ptr(0xf800_0080usize as _) };
#[doc = "General Purpose Input/Output"]
pub const FGPIOD: gpio::Gpio = unsafe { gpio::Gpio::from_ptr(0xf800_00c0usize as _) };
#[doc = "General Purpose Input/Output"]
pub const FGPIOE: gpio::Gpio = unsafe { gpio::Gpio::from_ptr(0xf800_0100usize as _) };
#[doc = r" Number available in the NVIC for configuring priority"]
#[cfg(feature = "rt")]
pub const NVIC_PRIO_BITS: u8 = 2;
#[cfg(feature = "rt")]
pub use Interrupt as interrupt;
#[cfg(feature = "rt")]
pub use cortex_m_rt::interrupt;
pub mod adc;
pub mod aips;
pub mod cmp;
pub mod common;
pub mod crc;
pub mod dac;
pub mod dma;
pub mod dmamux;
pub mod emvsim;
pub mod ewm;
pub mod flexio;
pub mod ftfa;
pub mod gpio;
pub mod i2c;
pub mod intmux;
pub mod llwu;
pub mod lptmr;
pub mod lpuart;
pub mod ltc;
pub mod mcg;
pub mod mcm;
pub mod mpu;
pub mod mtb;
pub mod mtbdwt;
pub mod osc;
pub mod pit;
pub mod pmc;
pub mod port;
pub mod qspi;
pub mod rcm;
pub mod rfsys;
pub mod rfvbat;
pub mod rom;
pub mod rtc;
pub mod sim;
pub mod smc;
pub mod spi;
pub mod tpm;
pub mod tpm_small;
pub mod trng;
pub mod tsi;
pub mod usb;
pub mod vref;
pub mod wdog;
