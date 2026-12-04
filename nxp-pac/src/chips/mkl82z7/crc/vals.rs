#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum CtrlTot {
    #[doc = "No transposition."]
    _00 = 0x0,
    #[doc = "Bits in bytes are transposed; bytes are not transposed."]
    _01 = 0x01,
    #[doc = "Both bits in bytes and bytes are transposed."]
    _10 = 0x02,
    #[doc = "Only bytes are transposed; no bits in a byte are transposed."]
    _11 = 0x03,
}
impl CtrlTot {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> CtrlTot {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for CtrlTot {
    #[inline(always)]
    fn from(val: u8) -> CtrlTot {
        CtrlTot::from_bits(val)
    }
}
impl From<CtrlTot> for u8 {
    #[inline(always)]
    fn from(val: CtrlTot) -> u8 {
        CtrlTot::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum CtrlTotr {
    #[doc = "No transposition."]
    _00 = 0x0,
    #[doc = "Bits in bytes are transposed; bytes are not transposed."]
    _01 = 0x01,
    #[doc = "Both bits in bytes and bytes are transposed."]
    _10 = 0x02,
    #[doc = "Only bytes are transposed; no bits in a byte are transposed."]
    _11 = 0x03,
}
impl CtrlTotr {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> CtrlTotr {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for CtrlTotr {
    #[inline(always)]
    fn from(val: u8) -> CtrlTotr {
        CtrlTotr::from_bits(val)
    }
}
impl From<CtrlTotr> for u8 {
    #[inline(always)]
    fn from(val: CtrlTotr) -> u8 {
        CtrlTotr::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum CtrlhuTot {
    #[doc = "No Transposition."]
    _00 = 0x0,
    #[doc = "Bits in bytes are transposed, bytes are not transposed."]
    _01 = 0x01,
    #[doc = "Both bits in bytes and bytes are transposed."]
    _10 = 0x02,
    #[doc = "Only bytes are transposed; no bits in a byte are transposed."]
    _11 = 0x03,
}
impl CtrlhuTot {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> CtrlhuTot {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for CtrlhuTot {
    #[inline(always)]
    fn from(val: u8) -> CtrlhuTot {
        CtrlhuTot::from_bits(val)
    }
}
impl From<CtrlhuTot> for u8 {
    #[inline(always)]
    fn from(val: CtrlhuTot) -> u8 {
        CtrlhuTot::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum CtrlhuTotr {
    #[doc = "No Transposition."]
    _00 = 0x0,
    #[doc = "Bits in bytes are transposed, bytes are not transposed."]
    _01 = 0x01,
    #[doc = "Both bits in bytes and bytes are transposed."]
    _10 = 0x02,
    #[doc = "Only bytes are transposed; no bits in a byte are transposed."]
    _11 = 0x03,
}
impl CtrlhuTotr {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> CtrlhuTotr {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for CtrlhuTotr {
    #[inline(always)]
    fn from(val: u8) -> CtrlhuTotr {
        CtrlhuTotr::from_bits(val)
    }
}
impl From<CtrlhuTotr> for u8 {
    #[inline(always)]
    fn from(val: CtrlhuTotr) -> u8 {
        CtrlhuTotr::to_bits(val)
    }
}
