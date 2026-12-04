#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Clks {
    #[doc = "Encoding 0 - Output of FLL or PLL is selected (depends on PLLS control bit)."]
    _00 = 0x0,
    #[doc = "Encoding 1 - Internal reference clock is selected."]
    _01 = 0x01,
    #[doc = "Encoding 2 - External reference clock is selected."]
    _10 = 0x02,
    #[doc = "Encoding 3 - Reserved."]
    _11 = 0x03,
}
impl Clks {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Clks {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Clks {
    #[inline(always)]
    fn from(val: u8) -> Clks {
        Clks::from_bits(val)
    }
}
impl From<Clks> for u8 {
    #[inline(always)]
    fn from(val: Clks) -> u8 {
        Clks::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Clkst {
    #[doc = "Encoding 0 - Output of the FLL is selected (reset default)."]
    _00 = 0x0,
    #[doc = "Encoding 1 - Internal reference clock is selected."]
    _01 = 0x01,
    #[doc = "Encoding 2 - External reference clock is selected."]
    _10 = 0x02,
    #[doc = "Encoding 3 - Output of the PLL is selected."]
    _11 = 0x03,
}
impl Clkst {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Clkst {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Clkst {
    #[inline(always)]
    fn from(val: u8) -> Clkst {
        Clkst::from_bits(val)
    }
}
impl From<Clkst> for u8 {
    #[inline(always)]
    fn from(val: Clkst) -> u8 {
        Clkst::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum DrstDrs {
    #[doc = "Encoding 0 - Low range (reset default)."]
    _00 = 0x0,
    #[doc = "Encoding 1 - Mid range."]
    _01 = 0x01,
    #[doc = "Encoding 2 - Mid-high range."]
    _10 = 0x02,
    #[doc = "Encoding 3 - High range."]
    _11 = 0x03,
}
impl DrstDrs {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> DrstDrs {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for DrstDrs {
    #[inline(always)]
    fn from(val: u8) -> DrstDrs {
        DrstDrs::from_bits(val)
    }
}
impl From<DrstDrs> for u8 {
    #[inline(always)]
    fn from(val: DrstDrs) -> u8 {
        DrstDrs::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Fcrdiv {
    #[doc = "Divide Factor is 1."]
    _000 = 0x0,
    #[doc = "Divide Factor is 2."]
    _001 = 0x01,
    #[doc = "Divide Factor is 4."]
    _010 = 0x02,
    #[doc = "Divide Factor is 8."]
    _011 = 0x03,
    #[doc = "Divide Factor is 16."]
    _100 = 0x04,
    #[doc = "Divide Factor is 32."]
    _101 = 0x05,
    #[doc = "Divide Factor is 64."]
    _110 = 0x06,
    #[doc = "Divide Factor is 128."]
    _111 = 0x07,
}
impl Fcrdiv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Fcrdiv {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Fcrdiv {
    #[inline(always)]
    fn from(val: u8) -> Fcrdiv {
        Fcrdiv::from_bits(val)
    }
}
impl From<Fcrdiv> for u8 {
    #[inline(always)]
    fn from(val: Fcrdiv) -> u8 {
        Fcrdiv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Frdiv {
    #[doc = "If RANGE = 0 or OSCSEL=1 , Divide Factor is 1; for all other RANGE values, Divide Factor is 32."]
    _000 = 0x0,
    #[doc = "If RANGE = 0 or OSCSEL=1 , Divide Factor is 2; for all other RANGE values, Divide Factor is 64."]
    _001 = 0x01,
    #[doc = "If RANGE = 0 or OSCSEL=1 , Divide Factor is 4; for all other RANGE values, Divide Factor is 128."]
    _010 = 0x02,
    #[doc = "If RANGE = 0 or OSCSEL=1 , Divide Factor is 8; for all other RANGE values, Divide Factor is 256."]
    _011 = 0x03,
    #[doc = "If RANGE = 0 or OSCSEL=1 , Divide Factor is 16; for all other RANGE values, Divide Factor is 512."]
    _100 = 0x04,
    #[doc = "If RANGE = 0 or OSCSEL=1 , Divide Factor is 32; for all other RANGE values, Divide Factor is 1024."]
    _101 = 0x05,
    #[doc = "If RANGE = 0 or OSCSEL=1 , Divide Factor is 64; for all other RANGE values, Divide Factor is 1280."]
    _110 = 0x06,
    #[doc = "If RANGE = 0 or OSCSEL=1 , Divide Factor is 128; for all other RANGE values, Divide Factor is 1536."]
    _111 = 0x07,
}
impl Frdiv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Frdiv {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Frdiv {
    #[inline(always)]
    fn from(val: u8) -> Frdiv {
        Frdiv::from_bits(val)
    }
}
impl From<Frdiv> for u8 {
    #[inline(always)]
    fn from(val: Frdiv) -> u8 {
        Frdiv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Oscsel {
    #[doc = "Selects Oscillator (OSCCLK0)."]
    _00 = 0x0,
    #[doc = "Selects 32 kHz RTC Oscillator."]
    _01 = 0x01,
    #[doc = "Selects Oscillator (OSCCLK1)."]
    _10 = 0x02,
    _RESERVED_3 = 0x03,
}
impl Oscsel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Oscsel {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Oscsel {
    #[inline(always)]
    fn from(val: u8) -> Oscsel {
        Oscsel::from_bits(val)
    }
}
impl From<Oscsel> for u8 {
    #[inline(always)]
    fn from(val: Oscsel) -> u8 {
        Oscsel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Range {
    #[doc = "Encoding 0 - Low frequency range selected for the crystal oscillator."]
    _00 = 0x0,
    #[doc = "Encoding 1 - High frequency range selected for the crystal oscillator."]
    _01 = 0x01,
    #[doc = "Encoding 2 - Very high frequency range selected for the crystal oscillator."]
    _10 = 0x02,
    #[doc = "Encoding 2 - Very high frequency range selected for the crystal oscillator."]
    _11 = 0x03,
}
impl Range {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Range {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Range {
    #[inline(always)]
    fn from(val: u8) -> Range {
        Range::from_bits(val)
    }
}
impl From<Range> for u8 {
    #[inline(always)]
    fn from(val: Range) -> u8 {
        Range::to_bits(val)
    }
}
