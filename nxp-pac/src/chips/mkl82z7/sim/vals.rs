#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Adc0trgsel {
    #[doc = "External trigger pin input (EXTRG)."]
    _0000 = 0x0,
    #[doc = "High speed comparator 0 output."]
    _0001 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    #[doc = "PIT trigger 0."]
    _0100 = 0x04,
    #[doc = "PIT trigger 1."]
    _0101 = 0x05,
    #[doc = "PIT trigger 2."]
    _0110 = 0x06,
    #[doc = "PIT trigger 3."]
    _0111 = 0x07,
    #[doc = "TPM0 trigger."]
    _1000 = 0x08,
    #[doc = "TPM1 trigger."]
    _1001 = 0x09,
    #[doc = "TPM2 trigger."]
    _1010 = 0x0a,
    #[doc = "Low-power timer1 (LPTMR1) trigger."]
    _1011 = 0x0b,
    #[doc = "RTC alarm."]
    _1100 = 0x0c,
    #[doc = "RTC seconds."]
    _1101 = 0x0d,
    #[doc = "Low-power timer (LPTMR) trigger."]
    _1110 = 0x0e,
    #[doc = "TPM1 channel 0 (A pretrigger) and channel 1 (B pretrigger)."]
    _1111 = 0x0f,
}
impl Adc0trgsel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Adc0trgsel {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Adc0trgsel {
    #[inline(always)]
    fn from(val: u8) -> Adc0trgsel {
        Adc0trgsel::from_bits(val)
    }
}
impl From<Adc0trgsel> for u8 {
    #[inline(always)]
    fn from(val: Adc0trgsel) -> u8 {
        Adc0trgsel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Clkout {
    _RESERVED_0 = 0x0,
    _RESERVED_1 = 0x01,
    #[doc = "Flash clock."]
    _010 = 0x02,
    #[doc = "LPO clock (1 kHz)."]
    _011 = 0x03,
    #[doc = "MCGIRCLK."]
    _100 = 0x04,
    #[doc = "RTC 32.768kHz clock."]
    _101 = 0x05,
    #[doc = "OSCERCLK0."]
    _110 = 0x06,
    #[doc = "IRC 48 MHz clock."]
    _111 = 0x07,
}
impl Clkout {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Clkout {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Clkout {
    #[inline(always)]
    fn from(val: u8) -> Clkout {
        Clkout::from_bits(val)
    }
}
impl From<Clkout> for u8 {
    #[inline(always)]
    fn from(val: Clkout) -> u8 {
        Clkout::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Emvsimsrc {
    #[doc = "Clock disabled."]
    _00 = 0x0,
    #[doc = "MCGFLLCLK ,MCGPLLCLK, or IRC48M clock as selected by SOPT2\\[PLLFLLSEL\\], and then divided by the PLLFLLCLK fractional divider as configured by SIM_CLKDIV3\\[PLLFLLFRAC\\] and SIM_CLKDIV3\\[PLLFLLDIV\\]."]
    _01 = 0x01,
    #[doc = "OSCERCLK clock."]
    _10 = 0x02,
    #[doc = "MCGIRCLK clock."]
    _11 = 0x03,
}
impl Emvsimsrc {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Emvsimsrc {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Emvsimsrc {
    #[inline(always)]
    fn from(val: u8) -> Emvsimsrc {
        Emvsimsrc::from_bits(val)
    }
}
impl From<Emvsimsrc> for u8 {
    #[inline(always)]
    fn from(val: Emvsimsrc) -> u8 {
        Emvsimsrc::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Familyid {
    #[doc = "KL0x Family."]
    _0000 = 0x0,
    #[doc = "KL1x Family."]
    _0001 = 0x01,
    #[doc = "KL2x Family."]
    _0010 = 0x02,
    #[doc = "KL3x Family)."]
    _0011 = 0x03,
    #[doc = "KL4x Family)."]
    _0100 = 0x04,
    _RESERVED_5 = 0x05,
    #[doc = "KL6x Family."]
    _0110 = 0x06,
    #[doc = "KL7x Family."]
    _0111 = 0x07,
    _RESERVED_8 = 0x08,
    #[doc = "KL8x Family."]
    _1001 = 0x09,
    _RESERVED_a = 0x0a,
    _RESERVED_b = 0x0b,
    _RESERVED_c = 0x0c,
    _RESERVED_d = 0x0d,
    _RESERVED_e = 0x0e,
    _RESERVED_f = 0x0f,
}
impl Familyid {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Familyid {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Familyid {
    #[inline(always)]
    fn from(val: u8) -> Familyid {
        Familyid::from_bits(val)
    }
}
impl From<Familyid> for u8 {
    #[inline(always)]
    fn from(val: Familyid) -> u8 {
        Familyid::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Flexiosrc {
    #[doc = "System clock."]
    _00 = 0x0,
    #[doc = "MCGFLLCLK, or MCGPLLCLK, or IRC48M clock as selected by SOPT2\\[PLLFLLSEL\\]."]
    _01 = 0x01,
    #[doc = "OSCERCLK clock."]
    _10 = 0x02,
    #[doc = "MCGIRCLK clock."]
    _11 = 0x03,
}
impl Flexiosrc {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Flexiosrc {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Flexiosrc {
    #[inline(always)]
    fn from(val: u8) -> Flexiosrc {
        Flexiosrc::from_bits(val)
    }
}
impl From<Flexiosrc> for u8 {
    #[inline(always)]
    fn from(val: Flexiosrc) -> u8 {
        Flexiosrc::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Lpuart0rxsrc {
    #[doc = "LPUART0_RX pin."]
    _00 = 0x0,
    #[doc = "CMP0."]
    _01 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
}
impl Lpuart0rxsrc {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Lpuart0rxsrc {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Lpuart0rxsrc {
    #[inline(always)]
    fn from(val: u8) -> Lpuart0rxsrc {
        Lpuart0rxsrc::from_bits(val)
    }
}
impl From<Lpuart0rxsrc> for u8 {
    #[inline(always)]
    fn from(val: Lpuart0rxsrc) -> u8 {
        Lpuart0rxsrc::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Lpuart0txsrc {
    #[doc = "LPUART0_TX pin."]
    _00 = 0x0,
    #[doc = "LPUART0_TX pin modulated with TPM1 channel 0 output."]
    _01 = 0x01,
    #[doc = "LPUART0_TX pin modulated with TPM2 channel 0 output."]
    _10 = 0x02,
    _RESERVED_3 = 0x03,
}
impl Lpuart0txsrc {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Lpuart0txsrc {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Lpuart0txsrc {
    #[inline(always)]
    fn from(val: u8) -> Lpuart0txsrc {
        Lpuart0txsrc::from_bits(val)
    }
}
impl From<Lpuart0txsrc> for u8 {
    #[inline(always)]
    fn from(val: Lpuart0txsrc) -> u8 {
        Lpuart0txsrc::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Lpuart1rxsrc {
    #[doc = "LPUART1_RX pin."]
    _00 = 0x0,
    #[doc = "CMP0."]
    _01 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
}
impl Lpuart1rxsrc {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Lpuart1rxsrc {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Lpuart1rxsrc {
    #[inline(always)]
    fn from(val: u8) -> Lpuart1rxsrc {
        Lpuart1rxsrc::from_bits(val)
    }
}
impl From<Lpuart1rxsrc> for u8 {
    #[inline(always)]
    fn from(val: Lpuart1rxsrc) -> u8 {
        Lpuart1rxsrc::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Lpuart1txsrc {
    #[doc = "LPUART1_TX pin."]
    _00 = 0x0,
    #[doc = "LPUART1_TX pin modulated with TPM1 channel 0 output."]
    _01 = 0x01,
    #[doc = "LPUART1_TX pin modulated with TPM2 channel 0 output."]
    _10 = 0x02,
    _RESERVED_3 = 0x03,
}
impl Lpuart1txsrc {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Lpuart1txsrc {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Lpuart1txsrc {
    #[inline(always)]
    fn from(val: u8) -> Lpuart1txsrc {
        Lpuart1txsrc::from_bits(val)
    }
}
impl From<Lpuart1txsrc> for u8 {
    #[inline(always)]
    fn from(val: Lpuart1txsrc) -> u8 {
        Lpuart1txsrc::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Lpuartsrc {
    #[doc = "Clock disabled."]
    _00 = 0x0,
    #[doc = "MCGFLLCLK ,MCGPLLCLK, or IRC48M clock as selected by SOPT2\\[PLLFLLSEL\\], and then divided by the PLLFLLCLK fractional divider as configured by SIM_CLKDIV3\\[PLLFLLFRAC\\] and SIM_CLKDIV3\\[PLLFLLDIV\\]."]
    _01 = 0x01,
    #[doc = "OSCERCLK clock."]
    _10 = 0x02,
    #[doc = "MCGIRCLK clock."]
    _11 = 0x03,
}
impl Lpuartsrc {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Lpuartsrc {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Lpuartsrc {
    #[inline(always)]
    fn from(val: u8) -> Lpuartsrc {
        Lpuartsrc::from_bits(val)
    }
}
impl From<Lpuartsrc> for u8 {
    #[inline(always)]
    fn from(val: Lpuartsrc) -> u8 {
        Lpuartsrc::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Osc32ksel {
    #[doc = "System oscillator (OSC32KCLK)."]
    _00 = 0x0,
    _RESERVED_1 = 0x01,
    #[doc = "RTC oscillator."]
    _10 = 0x02,
    #[doc = "LPO 1 kHz."]
    _11 = 0x03,
}
impl Osc32ksel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Osc32ksel {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Osc32ksel {
    #[inline(always)]
    fn from(val: u8) -> Osc32ksel {
        Osc32ksel::from_bits(val)
    }
}
impl From<Osc32ksel> for u8 {
    #[inline(always)]
    fn from(val: Osc32ksel) -> u8 {
        Osc32ksel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Outdiv1 {
    #[doc = "Divide-by-1."]
    _0000 = 0x0,
    #[doc = "Divide-by-2."]
    _0001 = 0x01,
    #[doc = "Divide-by-3."]
    _0010 = 0x02,
    #[doc = "Divide-by-4."]
    _0011 = 0x03,
    #[doc = "Divide-by-5."]
    _0100 = 0x04,
    #[doc = "Divide-by-6."]
    _0101 = 0x05,
    #[doc = "Divide-by-7."]
    _0110 = 0x06,
    #[doc = "Divide-by-8."]
    _0111 = 0x07,
    #[doc = "Divide-by-9."]
    _1000 = 0x08,
    #[doc = "Divide-by-10."]
    _1001 = 0x09,
    #[doc = "Divide-by-11."]
    _1010 = 0x0a,
    #[doc = "Divide-by-12."]
    _1011 = 0x0b,
    #[doc = "Divide-by-13."]
    _1100 = 0x0c,
    #[doc = "Divide-by-14."]
    _1101 = 0x0d,
    #[doc = "Divide-by-15."]
    _1110 = 0x0e,
    #[doc = "Divide-by-16."]
    _1111 = 0x0f,
}
impl Outdiv1 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Outdiv1 {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Outdiv1 {
    #[inline(always)]
    fn from(val: u8) -> Outdiv1 {
        Outdiv1::from_bits(val)
    }
}
impl From<Outdiv1> for u8 {
    #[inline(always)]
    fn from(val: Outdiv1) -> u8 {
        Outdiv1::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Outdiv2 {
    #[doc = "Divide-by-1."]
    _0000 = 0x0,
    #[doc = "Divide-by-2."]
    _0001 = 0x01,
    #[doc = "Divide-by-3."]
    _0010 = 0x02,
    #[doc = "Divide-by-4."]
    _0011 = 0x03,
    #[doc = "Divide-by-5."]
    _0100 = 0x04,
    #[doc = "Divide-by-6."]
    _0101 = 0x05,
    #[doc = "Divide-by-7."]
    _0110 = 0x06,
    #[doc = "Divide-by-8."]
    _0111 = 0x07,
    #[doc = "Divide-by-9."]
    _1000 = 0x08,
    #[doc = "Divide-by-10."]
    _1001 = 0x09,
    #[doc = "Divide-by-11."]
    _1010 = 0x0a,
    #[doc = "Divide-by-12."]
    _1011 = 0x0b,
    #[doc = "Divide-by-13."]
    _1100 = 0x0c,
    #[doc = "Divide-by-14."]
    _1101 = 0x0d,
    #[doc = "Divide-by-15."]
    _1110 = 0x0e,
    #[doc = "Divide-by-16."]
    _1111 = 0x0f,
}
impl Outdiv2 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Outdiv2 {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Outdiv2 {
    #[inline(always)]
    fn from(val: u8) -> Outdiv2 {
        Outdiv2::from_bits(val)
    }
}
impl From<Outdiv2> for u8 {
    #[inline(always)]
    fn from(val: Outdiv2) -> u8 {
        Outdiv2::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Outdiv4 {
    #[doc = "Divide-by-1."]
    _0000 = 0x0,
    #[doc = "Divide-by-2."]
    _0001 = 0x01,
    #[doc = "Divide-by-3."]
    _0010 = 0x02,
    #[doc = "Divide-by-4."]
    _0011 = 0x03,
    #[doc = "Divide-by-5."]
    _0100 = 0x04,
    #[doc = "Divide-by-6."]
    _0101 = 0x05,
    #[doc = "Divide-by-7."]
    _0110 = 0x06,
    #[doc = "Divide-by-8."]
    _0111 = 0x07,
    #[doc = "Divide-by-9."]
    _1000 = 0x08,
    #[doc = "Divide-by-10."]
    _1001 = 0x09,
    #[doc = "Divide-by-11."]
    _1010 = 0x0a,
    #[doc = "Divide-by-12."]
    _1011 = 0x0b,
    #[doc = "Divide-by-13."]
    _1100 = 0x0c,
    #[doc = "Divide-by-14."]
    _1101 = 0x0d,
    #[doc = "Divide-by-15."]
    _1110 = 0x0e,
    #[doc = "Divide-by-16."]
    _1111 = 0x0f,
}
impl Outdiv4 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Outdiv4 {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Outdiv4 {
    #[inline(always)]
    fn from(val: u8) -> Outdiv4 {
        Outdiv4::from_bits(val)
    }
}
impl From<Outdiv4> for u8 {
    #[inline(always)]
    fn from(val: Outdiv4) -> u8 {
        Outdiv4::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Outdiv5 {
    #[doc = "Divide-by-1."]
    _0000 = 0x0,
    #[doc = "Divide-by-2."]
    _0001 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
    _RESERVED_8 = 0x08,
    _RESERVED_9 = 0x09,
    _RESERVED_a = 0x0a,
    _RESERVED_b = 0x0b,
    _RESERVED_c = 0x0c,
    _RESERVED_d = 0x0d,
    _RESERVED_e = 0x0e,
    _RESERVED_f = 0x0f,
}
impl Outdiv5 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Outdiv5 {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Outdiv5 {
    #[inline(always)]
    fn from(val: u8) -> Outdiv5 {
        Outdiv5::from_bits(val)
    }
}
impl From<Outdiv5> for u8 {
    #[inline(always)]
    fn from(val: Outdiv5) -> u8 {
        Outdiv5::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pfsize {
    _RESERVED_0 = 0x0,
    _RESERVED_1 = 0x01,
    _RESERVED_2 = 0x02,
    #[doc = "32 KB of program flash memory."]
    _0011 = 0x03,
    _RESERVED_4 = 0x04,
    #[doc = "64 KB of program flash memory."]
    _0101 = 0x05,
    _RESERVED_6 = 0x06,
    #[doc = "128 KB of program flash memory."]
    _0111 = 0x07,
    _RESERVED_8 = 0x08,
    #[doc = "256 KB of program flash memory."]
    _1001 = 0x09,
    _RESERVED_a = 0x0a,
    #[doc = "512 KB of program flash memory."]
    _1011 = 0x0b,
    _RESERVED_c = 0x0c,
    #[doc = "1024 KB of program flash memory."]
    _1101 = 0x0d,
    _RESERVED_e = 0x0e,
    #[doc = "128 KB of program flash memory."]
    _1111 = 0x0f,
}
impl Pfsize {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pfsize {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pfsize {
    #[inline(always)]
    fn from(val: u8) -> Pfsize {
        Pfsize::from_bits(val)
    }
}
impl From<Pfsize> for u8 {
    #[inline(always)]
    fn from(val: Pfsize) -> u8 {
        Pfsize::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pinid {
    _RESERVED_0 = 0x0,
    _RESERVED_1 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    #[doc = "64-pin."]
    _0101 = 0x05,
    #[doc = "80-pin."]
    _0110 = 0x06,
    _RESERVED_7 = 0x07,
    #[doc = "100-pin."]
    _1000 = 0x08,
    #[doc = "121-pin."]
    _1001 = 0x09,
    _RESERVED_a = 0x0a,
    #[doc = "Custom pinout (WLCSP)."]
    _1011 = 0x0b,
    _RESERVED_c = 0x0c,
    _RESERVED_d = 0x0d,
    _RESERVED_e = 0x0e,
    _RESERVED_f = 0x0f,
}
impl Pinid {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pinid {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pinid {
    #[inline(always)]
    fn from(val: u8) -> Pinid {
        Pinid::from_bits(val)
    }
}
impl From<Pinid> for u8 {
    #[inline(always)]
    fn from(val: Pinid) -> u8 {
        Pinid::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pllfllsel {
    #[doc = "MCGFLLCLK clock."]
    _00 = 0x0,
    #[doc = "MCGPLLCLK clock."]
    _01 = 0x01,
    _RESERVED_2 = 0x02,
    #[doc = "IRC48 MHz clock."]
    _11 = 0x03,
}
impl Pllfllsel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pllfllsel {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pllfllsel {
    #[inline(always)]
    fn from(val: u8) -> Pllfllsel {
        Pllfllsel::from_bits(val)
    }
}
impl From<Pllfllsel> for u8 {
    #[inline(always)]
    fn from(val: Pllfllsel) -> u8 {
        Pllfllsel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Ramsize {
    _RESERVED_0 = 0x0,
    #[doc = "8 KB."]
    _0001 = 0x01,
    _RESERVED_2 = 0x02,
    #[doc = "16 KB."]
    _0011 = 0x03,
    #[doc = "24 KB."]
    _0100 = 0x04,
    #[doc = "32 KB."]
    _0101 = 0x05,
    #[doc = "48 KB."]
    _0110 = 0x06,
    #[doc = "64 KB."]
    _0111 = 0x07,
    #[doc = "96 KB."]
    _1000 = 0x08,
    #[doc = "128 KB."]
    _1001 = 0x09,
    _RESERVED_a = 0x0a,
    #[doc = "256 KB."]
    _1011 = 0x0b,
    _RESERVED_c = 0x0c,
    _RESERVED_d = 0x0d,
    _RESERVED_e = 0x0e,
    _RESERVED_f = 0x0f,
}
impl Ramsize {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Ramsize {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Ramsize {
    #[inline(always)]
    fn from(val: u8) -> Ramsize {
        Ramsize::from_bits(val)
    }
}
impl From<Ramsize> for u8 {
    #[inline(always)]
    fn from(val: Ramsize) -> u8 {
        Ramsize::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Subfamid {
    #[doc = "KLx0 Subfamily."]
    _0000 = 0x0,
    #[doc = "KLx1 Subfamily."]
    _0001 = 0x01,
    #[doc = "KLx2 Subfamily."]
    _0010 = 0x02,
    #[doc = "KLx3 Subfamily."]
    _0011 = 0x03,
    #[doc = "KLx4 Subfamily."]
    _0100 = 0x04,
    #[doc = "KLx5 Subfamily."]
    _0101 = 0x05,
    #[doc = "KLx6 Subfamily."]
    _0110 = 0x06,
    #[doc = "KLx7 Subfamily."]
    _0111 = 0x07,
    #[doc = "KLx8 Subfamily."]
    _1000 = 0x08,
    #[doc = "KLx9 Subfamily."]
    _1001 = 0x09,
    _RESERVED_a = 0x0a,
    _RESERVED_b = 0x0b,
    _RESERVED_c = 0x0c,
    _RESERVED_d = 0x0d,
    _RESERVED_e = 0x0e,
    _RESERVED_f = 0x0f,
}
impl Subfamid {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Subfamid {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Subfamid {
    #[inline(always)]
    fn from(val: u8) -> Subfamid {
        Subfamid::from_bits(val)
    }
}
impl From<Subfamid> for u8 {
    #[inline(always)]
    fn from(val: Subfamid) -> u8 {
        Subfamid::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Tpm1ch0src {
    #[doc = "TPM1_CH0 signal."]
    _00 = 0x0,
    #[doc = "CMP0 output."]
    _01 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
}
impl Tpm1ch0src {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Tpm1ch0src {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Tpm1ch0src {
    #[inline(always)]
    fn from(val: u8) -> Tpm1ch0src {
        Tpm1ch0src::from_bits(val)
    }
}
impl From<Tpm1ch0src> for u8 {
    #[inline(always)]
    fn from(val: Tpm1ch0src) -> u8 {
        Tpm1ch0src::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Tpm2ch0src {
    #[doc = "TPM2_CH0 signal."]
    _00 = 0x0,
    #[doc = "CMP0 output."]
    _01 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
}
impl Tpm2ch0src {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Tpm2ch0src {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Tpm2ch0src {
    #[inline(always)]
    fn from(val: u8) -> Tpm2ch0src {
        Tpm2ch0src::from_bits(val)
    }
}
impl From<Tpm2ch0src> for u8 {
    #[inline(always)]
    fn from(val: Tpm2ch0src) -> u8 {
        Tpm2ch0src::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Tpmsrc {
    #[doc = "Clock disabled."]
    _00 = 0x0,
    #[doc = "MCGFLLCLK, or MCGPLLCLK, or IRC48M clock as selected by SOPT2\\[PLLFLLSEL\\]."]
    _01 = 0x01,
    #[doc = "OSCERCLK clock."]
    _10 = 0x02,
    #[doc = "MCGIRCLK clock."]
    _11 = 0x03,
}
impl Tpmsrc {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Tpmsrc {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Tpmsrc {
    #[inline(always)]
    fn from(val: u8) -> Tpmsrc {
        Tpmsrc::from_bits(val)
    }
}
impl From<Tpmsrc> for u8 {
    #[inline(always)]
    fn from(val: Tpmsrc) -> u8 {
        Tpmsrc::to_bits(val)
    }
}
