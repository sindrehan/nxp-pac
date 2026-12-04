#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Flt {
    #[doc = "No filter/bypass."]
    _0 = 0x0,
    _RESERVED_1 = 0x01,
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
impl Flt {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Flt {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Flt {
    #[inline(always)]
    fn from(val: u8) -> Flt {
        Flt::from_bits(val)
    }
}
impl From<Flt> for u8 {
    #[inline(always)]
    fn from(val: Flt) -> u8 {
        Flt::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Mult {
    #[doc = "mul = 1."]
    _00 = 0x0,
    #[doc = "mul = 2."]
    _01 = 0x01,
    #[doc = "mul = 4."]
    _10 = 0x02,
    _RESERVED_3 = 0x03,
}
impl Mult {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Mult {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Mult {
    #[inline(always)]
    fn from(val: u8) -> Mult {
        Mult::from_bits(val)
    }
}
impl From<Mult> for u8 {
    #[inline(always)]
    fn from(val: Mult) -> u8 {
        Mult::to_bits(val)
    }
}
