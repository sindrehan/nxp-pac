#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Dacbfmd {
    #[doc = "Normal mode."]
    _00 = 0x0,
    #[doc = "Swing mode."]
    _01 = 0x01,
    #[doc = "One-Time Scan mode."]
    _10 = 0x02,
    #[doc = "FIFO mode."]
    _11 = 0x03,
}
impl Dacbfmd {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Dacbfmd {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Dacbfmd {
    #[inline(always)]
    fn from(val: u8) -> Dacbfmd {
        Dacbfmd::from_bits(val)
    }
}
impl From<Dacbfmd> for u8 {
    #[inline(always)]
    fn from(val: Dacbfmd) -> u8 {
        Dacbfmd::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Dacbfwm {
    #[doc = "In normal mode, 1 word . In FIFO mode, 2 or less than 2 data remaining in FIFO will set watermark status bit."]
    _00 = 0x0,
    #[doc = "In normal mode, 2 words . In FIFO mode, Max/4 or less than Max/4 data remaining in FIFO will set watermark status bit."]
    _01 = 0x01,
    #[doc = "In normal mode, 3 words . In FIFO mode, Max/2 or less than Max/2 data remaining in FIFO will set watermark status bit."]
    _10 = 0x02,
    #[doc = "In normal mode, 4 words . In FIFO mode, Max-2 or less than Max-2 data remaining in FIFO will set watermark status bit."]
    _11 = 0x03,
}
impl Dacbfwm {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Dacbfwm {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Dacbfwm {
    #[inline(always)]
    fn from(val: u8) -> Dacbfwm {
        Dacbfwm::from_bits(val)
    }
}
impl From<Dacbfwm> for u8 {
    #[inline(always)]
    fn from(val: Dacbfwm) -> u8 {
        Dacbfwm::to_bits(val)
    }
}
