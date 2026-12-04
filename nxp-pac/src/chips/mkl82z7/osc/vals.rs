#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Erps {
    #[doc = "The divisor ratio is 1."]
    _00 = 0x0,
    #[doc = "The divisor ratio is 2."]
    _01 = 0x01,
    #[doc = "The divisor ratio is 4."]
    _10 = 0x02,
    #[doc = "The divisor ratio is 8."]
    _11 = 0x03,
}
impl Erps {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Erps {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Erps {
    #[inline(always)]
    fn from(val: u8) -> Erps {
        Erps::from_bits(val)
    }
}
impl From<Erps> for u8 {
    #[inline(always)]
    fn from(val: Erps) -> u8 {
        Erps::to_bits(val)
    }
}
