#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Dlytapsela {
    #[doc = "Select 1 delay chain tap."]
    _000000 = 0x0,
    #[doc = "Select 2 delay chain tap."]
    _000001 = 0x01,
    #[doc = "Select 3 delay chain tap."]
    _0000010 = 0x02,
    #[doc = "Select 4 delay chain tap."]
    _0000011 = 0x03,
    #[doc = "Select 5 delay chain tap."]
    _00000100 = 0x04,
    #[doc = "Select 6 delay chain tap."]
    _00000101 = 0x05,
    #[doc = "Select 7 delay chain tap."]
    _00000110 = 0x06,
    #[doc = "Select 8 delay chain tap."]
    _00000111 = 0x07,
    #[doc = "Select 9 delay chain tap."]
    _000001000 = 0x08,
    #[doc = "Select 10 delay chain tap."]
    _000001001 = 0x09,
    #[doc = "Select 11 delay chain tap."]
    _000001010 = 0x0a,
    #[doc = "Select 12 delay chain tap."]
    _000001011 = 0x0b,
    #[doc = "Select 13 delay chain tap."]
    _000001100 = 0x0c,
    #[doc = "Select 14 delay chain tap."]
    _000001101 = 0x0d,
    #[doc = "Select 15 delay chain tap."]
    _000001110 = 0x0e,
    #[doc = "Select 16 delay chain tap."]
    _000001111 = 0x0f,
    #[doc = "Select 17 delay chain tap."]
    _0000010000 = 0x10,
    #[doc = "Select 18 delay chain tap."]
    _0000010001 = 0x11,
    #[doc = "Select 19 delay chain tap."]
    _0000010010 = 0x12,
    #[doc = "Select 20 delay chain tap."]
    _0000010011 = 0x13,
    #[doc = "Select 21 delay chain tap."]
    _0000010100 = 0x14,
    #[doc = "Select 22 delay chain tap."]
    _0000010101 = 0x15,
    #[doc = "Select 23 delay chain tap."]
    _0000010110 = 0x16,
    #[doc = "Select 24 delay chain tap."]
    _0000010111 = 0x17,
    #[doc = "Select 25 delay chain tap."]
    _0000011000 = 0x18,
    #[doc = "Select 26 delay chain tap."]
    _0000011001 = 0x19,
    #[doc = "Select 27 delay chain tap."]
    _0000011010 = 0x1a,
    #[doc = "Select 28 delay chain tap."]
    _0000011011 = 0x1b,
    #[doc = "Select 29 delay chain tap."]
    _0000011100 = 0x1c,
    #[doc = "Select 30 delay chain tap."]
    _0000011101 = 0x1d,
    #[doc = "Select 31 delay chain tap."]
    _0000011110 = 0x1e,
    #[doc = "Select 32 delay chain tap."]
    _0000011111 = 0x1f,
    #[doc = "Select 33 delay chain tap."]
    _00000100000 = 0x20,
    #[doc = "Select 34 delay chain tap."]
    _00000100001 = 0x21,
    #[doc = "Select 35 delay chain tap."]
    _00000100010 = 0x22,
    #[doc = "Select 36 delay chain tap."]
    _00000100011 = 0x23,
    #[doc = "Select 37 delay chain tap."]
    _00000100100 = 0x24,
    #[doc = "Select 38 delay chain tap."]
    _00000100101 = 0x25,
    #[doc = "Select 39 delay chain tap."]
    _00000100110 = 0x26,
    #[doc = "Select 40 delay chain tap."]
    _00000100111 = 0x27,
    #[doc = "Select 41 delay chain tap."]
    _00000101000 = 0x28,
    #[doc = "Select 42 delay chain tap."]
    _00000101001 = 0x29,
    #[doc = "Select 43 delay chain tap."]
    _00000101010 = 0x2a,
    #[doc = "Select 44 delay chain tap."]
    _00000101011 = 0x2b,
    #[doc = "Select 45 delay chain tap."]
    _00000101100 = 0x2c,
    #[doc = "Select 46 delay chain tap."]
    _00000101101 = 0x2d,
    #[doc = "Select 47 delay chain tap."]
    _00000101110 = 0x2e,
    #[doc = "Select 48 delay chain tap."]
    _00000101111 = 0x2f,
    #[doc = "Select 49 delay chain tap."]
    _00000110000 = 0x30,
    #[doc = "Select 50 delay chain tap."]
    _00000110001 = 0x31,
    #[doc = "Select 51 delay chain tap."]
    _00000110010 = 0x32,
    #[doc = "Select 52 delay chain tap."]
    _00000110011 = 0x33,
    #[doc = "Select 53 delay chain tap."]
    _00000110100 = 0x34,
    #[doc = "Select 54 delay chain tap."]
    _00000110101 = 0x35,
    #[doc = "Select 55 delay chain tap."]
    _00000110110 = 0x36,
    #[doc = "Select 56 delay chain tap."]
    _00000110111 = 0x37,
    #[doc = "Select 57 delay chain tap."]
    _00000111000 = 0x38,
    #[doc = "Select 58 delay chain tap."]
    _00000111001 = 0x39,
    #[doc = "Select 59 delay chain tap."]
    _00000111010 = 0x3a,
    #[doc = "Select 60 delay chain tap."]
    _00000111011 = 0x3b,
    #[doc = "Select 61 delay chain tap."]
    _00000111100 = 0x3c,
    #[doc = "Select 62 delay chain tap."]
    _00000111101 = 0x3d,
    #[doc = "Select 63 delay chain tap."]
    _00000111110 = 0x3e,
    #[doc = "Select 64 delay chain tap."]
    _00000111111 = 0x3f,
}
impl Dlytapsela {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Dlytapsela {
        unsafe { core::mem::transmute(val & 0x3f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Dlytapsela {
    #[inline(always)]
    fn from(val: u8) -> Dlytapsela {
        Dlytapsela::from_bits(val)
    }
}
impl From<Dlytapsela> for u8 {
    #[inline(always)]
    fn from(val: Dlytapsela) -> u8 {
        Dlytapsela::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Dlytapselb {
    #[doc = "Select 1 delay chain tap."]
    _000000 = 0x0,
    #[doc = "Select 2 delay chain tap."]
    _000001 = 0x01,
    #[doc = "Select 3 delay chain tap."]
    _0000010 = 0x02,
    #[doc = "Select 4 delay chain tap."]
    _0000011 = 0x03,
    #[doc = "Select 5 delay chain tap."]
    _00000100 = 0x04,
    #[doc = "Select 6 delay chain tap."]
    _00000101 = 0x05,
    #[doc = "Select 7 delay chain tap."]
    _00000110 = 0x06,
    #[doc = "Select 8 delay chain tap."]
    _00000111 = 0x07,
    #[doc = "Select 9 delay chain tap."]
    _000001000 = 0x08,
    #[doc = "Select 10 delay chain tap."]
    _000001001 = 0x09,
    #[doc = "Select 11 delay chain tap."]
    _000001010 = 0x0a,
    #[doc = "Select 12 delay chain tap."]
    _000001011 = 0x0b,
    #[doc = "Select 13 delay chain tap."]
    _000001100 = 0x0c,
    #[doc = "Select 14 delay chain tap."]
    _000001101 = 0x0d,
    #[doc = "Select 15 delay chain tap."]
    _000001110 = 0x0e,
    #[doc = "Select 16 delay chain tap."]
    _000001111 = 0x0f,
    #[doc = "Select 17 delay chain tap."]
    _0000010000 = 0x10,
    #[doc = "Select 18 delay chain tap."]
    _0000010001 = 0x11,
    #[doc = "Select 19 delay chain tap."]
    _0000010010 = 0x12,
    #[doc = "Select 20 delay chain tap."]
    _0000010011 = 0x13,
    #[doc = "Select 21 delay chain tap."]
    _0000010100 = 0x14,
    #[doc = "Select 22 delay chain tap."]
    _0000010101 = 0x15,
    #[doc = "Select 23 delay chain tap."]
    _0000010110 = 0x16,
    #[doc = "Select 24 delay chain tap."]
    _0000010111 = 0x17,
    #[doc = "Select 25 delay chain tap."]
    _0000011000 = 0x18,
    #[doc = "Select 26 delay chain tap."]
    _0000011001 = 0x19,
    #[doc = "Select 27 delay chain tap."]
    _0000011010 = 0x1a,
    #[doc = "Select 28 delay chain tap."]
    _0000011011 = 0x1b,
    #[doc = "Select 29 delay chain tap."]
    _0000011100 = 0x1c,
    #[doc = "Select 30 delay chain tap."]
    _0000011101 = 0x1d,
    #[doc = "Select 31 delay chain tap."]
    _0000011110 = 0x1e,
    #[doc = "Select 32 delay chain tap."]
    _0000011111 = 0x1f,
    #[doc = "Select 33 delay chain tap."]
    _00000100000 = 0x20,
    #[doc = "Select 34 delay chain tap."]
    _00000100001 = 0x21,
    #[doc = "Select 35 delay chain tap."]
    _00000100010 = 0x22,
    #[doc = "Select 36 delay chain tap."]
    _00000100011 = 0x23,
    #[doc = "Select 37 delay chain tap."]
    _00000100100 = 0x24,
    #[doc = "Select 38 delay chain tap."]
    _00000100101 = 0x25,
    #[doc = "Select 39 delay chain tap."]
    _00000100110 = 0x26,
    #[doc = "Select 40 delay chain tap."]
    _00000100111 = 0x27,
    #[doc = "Select 41 delay chain tap."]
    _00000101000 = 0x28,
    #[doc = "Select 42 delay chain tap."]
    _00000101001 = 0x29,
    #[doc = "Select 43 delay chain tap."]
    _00000101010 = 0x2a,
    #[doc = "Select 44 delay chain tap."]
    _00000101011 = 0x2b,
    #[doc = "Select 45 delay chain tap."]
    _00000101100 = 0x2c,
    #[doc = "Select 46 delay chain tap."]
    _00000101101 = 0x2d,
    #[doc = "Select 47 delay chain tap."]
    _00000101110 = 0x2e,
    #[doc = "Select 48 delay chain tap."]
    _00000101111 = 0x2f,
    #[doc = "Select 49 delay chain tap."]
    _00000110000 = 0x30,
    #[doc = "Select 50 delay chain tap."]
    _00000110001 = 0x31,
    #[doc = "Select 51 delay chain tap."]
    _00000110010 = 0x32,
    #[doc = "Select 52 delay chain tap."]
    _00000110011 = 0x33,
    #[doc = "Select 53 delay chain tap."]
    _00000110100 = 0x34,
    #[doc = "Select 54 delay chain tap."]
    _00000110101 = 0x35,
    #[doc = "Select 55 delay chain tap."]
    _00000110110 = 0x36,
    #[doc = "Select 56 delay chain tap."]
    _00000110111 = 0x37,
    #[doc = "Select 57 delay chain tap."]
    _00000111000 = 0x38,
    #[doc = "Select 58 delay chain tap."]
    _00000111001 = 0x39,
    #[doc = "Select 59 delay chain tap."]
    _00000111010 = 0x3a,
    #[doc = "Select 60 delay chain tap."]
    _00000111011 = 0x3b,
    #[doc = "Select 61 delay chain tap."]
    _00000111100 = 0x3c,
    #[doc = "Select 62 delay chain tap."]
    _00000111101 = 0x3d,
    #[doc = "Select 63 delay chain tap."]
    _00000111110 = 0x3e,
    #[doc = "Select 64 delay chain tap."]
    _00000111111 = 0x3f,
}
impl Dlytapselb {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Dlytapselb {
        unsafe { core::mem::transmute(val & 0x3f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Dlytapselb {
    #[inline(always)]
    fn from(val: u8) -> Dlytapselb {
        Dlytapselb::from_bits(val)
    }
}
impl From<Dlytapselb> for u8 {
    #[inline(always)]
    fn from(val: Dlytapselb) -> u8 {
        Dlytapselb::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Dqsphasel {
    #[doc = "No phase shift."]
    _00 = 0x0,
    #[doc = "Select 45 degree phase shift."]
    _01 = 0x01,
    #[doc = "Select 90 degree phase shift."]
    _10 = 0x02,
    #[doc = "Select 135 degree phase shift."]
    _11 = 0x03,
}
impl Dqsphasel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Dqsphasel {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Dqsphasel {
    #[inline(always)]
    fn from(val: u8) -> Dqsphasel {
        Dqsphasel::from_bits(val)
    }
}
impl From<Dqsphasel> for u8 {
    #[inline(always)]
    fn from(val: Dqsphasel) -> u8 {
        Dqsphasel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pad0 {
    #[doc = "1 Pad."]
    _00 = 0x0,
    #[doc = "2 Pads."]
    _01 = 0x01,
    #[doc = "4 Pads."]
    _10 = 0x02,
    #[doc = "8 Pads."]
    _11 = 0x03,
}
impl Pad0 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pad0 {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pad0 {
    #[inline(always)]
    fn from(val: u8) -> Pad0 {
        Pad0::from_bits(val)
    }
}
impl From<Pad0> for u8 {
    #[inline(always)]
    fn from(val: Pad0) -> u8 {
        Pad0::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pad1 {
    #[doc = "1 Pad."]
    _00 = 0x0,
    #[doc = "2 Pads."]
    _01 = 0x01,
    #[doc = "4 Pads."]
    _10 = 0x02,
    #[doc = "8 Pads."]
    _11 = 0x03,
}
impl Pad1 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pad1 {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pad1 {
    #[inline(always)]
    fn from(val: u8) -> Pad1 {
        Pad1::from_bits(val)
    }
}
impl From<Pad1> for u8 {
    #[inline(always)]
    fn from(val: Pad1) -> u8 {
        Pad1::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Qspisrc {
    #[doc = "Core/system clock."]
    _000 = 0x0,
    #[doc = "MCGFLL clock."]
    _001 = 0x01,
    #[doc = "MCGPLL clock."]
    _010 = 0x02,
    #[doc = "MCGPLL 2x clock (DDR mode specific)."]
    _011 = 0x03,
    #[doc = "IRC48M clock."]
    _100 = 0x04,
    #[doc = "OSCERCLK clock."]
    _101 = 0x05,
    #[doc = "MCGIRCLK clock."]
    _110 = 0x06,
    _RESERVED_7 = 0x07,
}
impl Qspisrc {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Qspisrc {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Qspisrc {
    #[inline(always)]
    fn from(val: u8) -> Qspisrc {
        Qspisrc::from_bits(val)
    }
}
impl From<Qspisrc> for u8 {
    #[inline(always)]
    fn from(val: Qspisrc) -> u8 {
        Qspisrc::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Tdh {
    #[doc = "Data aligned with the posedge of Internal reference clock of QuadSPI."]
    _00 = 0x0,
    #[doc = "Data aligned with 2x serial flash half clock."]
    _01 = 0x01,
    #[doc = "Data aligned with 4x serial flash half clock."]
    _10 = 0x02,
    _RESERVED_3 = 0x03,
}
impl Tdh {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Tdh {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Tdh {
    #[inline(always)]
    fn from(val: u8) -> Tdh {
        Tdh::from_bits(val)
    }
}
impl From<Tdh> for u8 {
    #[inline(always)]
    fn from(val: Tdh) -> u8 {
        Tdh::to_bits(val)
    }
}
