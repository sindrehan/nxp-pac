#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Lvdv {
    #[doc = "Low trip point selected (V LVD = V LVDL )."]
    _00 = 0x0,
    #[doc = "High trip point selected (V LVD = V LVDH )."]
    _01 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
}
impl Lvdv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Lvdv {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Lvdv {
    #[inline(always)]
    fn from(val: u8) -> Lvdv {
        Lvdv::from_bits(val)
    }
}
impl From<Lvdv> for u8 {
    #[inline(always)]
    fn from(val: Lvdv) -> u8 {
        Lvdv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Lvwv {
    #[doc = "Low trip point selected (VLVW = VLVW1)."]
    _00 = 0x0,
    #[doc = "Mid 1 trip point selected (VLVW = VLVW2)."]
    _01 = 0x01,
    #[doc = "Mid 2 trip point selected (VLVW = VLVW3)."]
    _10 = 0x02,
    #[doc = "High trip point selected (VLVW = VLVW4)."]
    _11 = 0x03,
}
impl Lvwv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Lvwv {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Lvwv {
    #[inline(always)]
    fn from(val: u8) -> Lvwv {
        Lvwv::from_bits(val)
    }
}
impl From<Lvwv> for u8 {
    #[inline(always)]
    fn from(val: Lvwv) -> u8 {
        Lvwv::to_bits(val)
    }
}
