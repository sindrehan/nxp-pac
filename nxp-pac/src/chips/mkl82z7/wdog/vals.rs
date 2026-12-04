#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Bytesel {
    #[doc = "Byte 0 selected."]
    _00 = 0x0,
    #[doc = "Byte 1 selected."]
    _01 = 0x01,
    #[doc = "Byte 2 selected."]
    _10 = 0x02,
    #[doc = "Byte 3 selected."]
    _11 = 0x03,
}
impl Bytesel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Bytesel {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Bytesel {
    #[inline(always)]
    fn from(val: u8) -> Bytesel {
        Bytesel::from_bits(val)
    }
}
impl From<Bytesel> for u8 {
    #[inline(always)]
    fn from(val: Bytesel) -> u8 {
        Bytesel::to_bits(val)
    }
}
