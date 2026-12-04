#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Dvolt {
    #[doc = "DV = 1.026 V; VP = 1.328 V; Vm = 0.302 V."]
    _00 = 0x0,
    #[doc = "DV = 0.592 V; VP = 1.111 V; Vm = 0.519 V."]
    _01 = 0x01,
    #[doc = "DV = 0.342 V; VP = 0.986 V; Vm = 0.644 V."]
    _10 = 0x02,
    #[doc = "DV = 0.197 V; VP = 0.914 V; Vm = 0.716 V."]
    _11 = 0x03,
}
impl Dvolt {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Dvolt {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Dvolt {
    #[inline(always)]
    fn from(val: u8) -> Dvolt {
        Dvolt::from_bits(val)
    }
}
impl From<Dvolt> for u8 {
    #[inline(always)]
    fn from(val: Dvolt) -> u8 {
        Dvolt::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Extchrg {
    #[doc = "500 nA."]
    _000 = 0x0,
    #[doc = "1 uA."]
    _001 = 0x01,
    #[doc = "2 uA."]
    _010 = 0x02,
    #[doc = "4 uA."]
    _011 = 0x03,
    #[doc = "8 uA."]
    _100 = 0x04,
    #[doc = "16 uA."]
    _101 = 0x05,
    #[doc = "32 uA."]
    _110 = 0x06,
    #[doc = "64 uA."]
    _111 = 0x07,
}
impl Extchrg {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Extchrg {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Extchrg {
    #[inline(always)]
    fn from(val: u8) -> Extchrg {
        Extchrg::from_bits(val)
    }
}
impl From<Extchrg> for u8 {
    #[inline(always)]
    fn from(val: Extchrg) -> u8 {
        Extchrg::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Mode {
    #[doc = "Set TSI in capacitive sensing(non-noise detection) mode."]
    _0000 = 0x0,
    _RESERVED_1 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    #[doc = "Set TSI analog to work in single threshold noise detection mode and the frequency limitation circuit is disabled."]
    _0100 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
    #[doc = "Set TSI analog to work in single threshold noise detection mode and the frequency limitation circuit is enabled to work in higher frequencies operations."]
    _1000 = 0x08,
    _RESERVED_9 = 0x09,
    _RESERVED_a = 0x0a,
    _RESERVED_b = 0x0b,
    #[doc = "Set TSI analog to work in automatic noise detection mode."]
    _1100 = 0x0c,
    _RESERVED_d = 0x0d,
    _RESERVED_e = 0x0e,
    _RESERVED_f = 0x0f,
}
impl Mode {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Mode {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Mode {
    #[inline(always)]
    fn from(val: u8) -> Mode {
        Mode::from_bits(val)
    }
}
impl From<Mode> for u8 {
    #[inline(always)]
    fn from(val: Mode) -> u8 {
        Mode::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Nscn {
    #[doc = "Once per electrode."]
    _00000 = 0x0,
    #[doc = "Twice per electrode."]
    _00001 = 0x01,
    #[doc = "3 times per electrode."]
    _00010 = 0x02,
    #[doc = "4 times per electrode."]
    _00011 = 0x03,
    #[doc = "5 times per electrode."]
    _00100 = 0x04,
    #[doc = "6 times per electrode."]
    _00101 = 0x05,
    #[doc = "7 times per electrode."]
    _00110 = 0x06,
    #[doc = "8 times per electrode."]
    _00111 = 0x07,
    #[doc = "9 times per electrode."]
    _01000 = 0x08,
    #[doc = "10 times per electrode."]
    _01001 = 0x09,
    #[doc = "11 times per electrode."]
    _01010 = 0x0a,
    #[doc = "12 times per electrode."]
    _01011 = 0x0b,
    #[doc = "13 times per electrode."]
    _01100 = 0x0c,
    #[doc = "14 times per electrode."]
    _01101 = 0x0d,
    #[doc = "15 times per electrode."]
    _01110 = 0x0e,
    #[doc = "16 times per electrode."]
    _01111 = 0x0f,
    #[doc = "17 times per electrode."]
    _10000 = 0x10,
    #[doc = "18 times per electrode."]
    _10001 = 0x11,
    #[doc = "19 times per electrode."]
    _10010 = 0x12,
    #[doc = "20 times per electrode."]
    _10011 = 0x13,
    #[doc = "21 times per electrode."]
    _10100 = 0x14,
    #[doc = "22 times per electrode."]
    _10101 = 0x15,
    #[doc = "23 times per electrode."]
    _10110 = 0x16,
    #[doc = "24 times per electrode."]
    _10111 = 0x17,
    #[doc = "25 times per electrode."]
    _11000 = 0x18,
    #[doc = "26 times per electrode."]
    _11001 = 0x19,
    #[doc = "27 times per electrode."]
    _11010 = 0x1a,
    #[doc = "28 times per electrode."]
    _11011 = 0x1b,
    #[doc = "29 times per electrode."]
    _11100 = 0x1c,
    #[doc = "30 times per electrode."]
    _11101 = 0x1d,
    #[doc = "31 times per electrode."]
    _11110 = 0x1e,
    #[doc = "32 times per electrode."]
    _11111 = 0x1f,
}
impl Nscn {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Nscn {
        unsafe { core::mem::transmute(val & 0x1f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Nscn {
    #[inline(always)]
    fn from(val: u8) -> Nscn {
        Nscn::from_bits(val)
    }
}
impl From<Nscn> for u8 {
    #[inline(always)]
    fn from(val: Nscn) -> u8 {
        Nscn::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Ps {
    #[doc = "Electrode Oscillator Frequency divided by 1."]
    _000 = 0x0,
    #[doc = "Electrode Oscillator Frequency divided by 2."]
    _001 = 0x01,
    #[doc = "Electrode Oscillator Frequency divided by 4."]
    _010 = 0x02,
    #[doc = "Electrode Oscillator Frequency divided by 8."]
    _011 = 0x03,
    #[doc = "Electrode Oscillator Frequency divided by 16."]
    _100 = 0x04,
    #[doc = "Electrode Oscillator Frequency divided by 32."]
    _101 = 0x05,
    #[doc = "Electrode Oscillator Frequency divided by 64."]
    _110 = 0x06,
    #[doc = "Electrode Oscillator Frequency divided by 128."]
    _111 = 0x07,
}
impl Ps {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Ps {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Ps {
    #[inline(always)]
    fn from(val: u8) -> Ps {
        Ps::from_bits(val)
    }
}
impl From<Ps> for u8 {
    #[inline(always)]
    fn from(val: Ps) -> u8 {
        Ps::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Refchrg {
    #[doc = "500 nA."]
    _000 = 0x0,
    #[doc = "1 uA."]
    _001 = 0x01,
    #[doc = "2 uA."]
    _010 = 0x02,
    #[doc = "4 uA."]
    _011 = 0x03,
    #[doc = "8 uA."]
    _100 = 0x04,
    #[doc = "16 uA."]
    _101 = 0x05,
    #[doc = "32 uA."]
    _110 = 0x06,
    #[doc = "64 uA."]
    _111 = 0x07,
}
impl Refchrg {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Refchrg {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Refchrg {
    #[inline(always)]
    fn from(val: u8) -> Refchrg {
        Refchrg::from_bits(val)
    }
}
impl From<Refchrg> for u8 {
    #[inline(always)]
    fn from(val: Refchrg) -> u8 {
        Refchrg::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Tsich {
    #[doc = "Channel 0."]
    _0000 = 0x0,
    #[doc = "Channel 1."]
    _0001 = 0x01,
    #[doc = "Channel 2."]
    _0010 = 0x02,
    #[doc = "Channel 3."]
    _0011 = 0x03,
    #[doc = "Channel 4."]
    _0100 = 0x04,
    #[doc = "Channel 5."]
    _0101 = 0x05,
    #[doc = "Channel 6."]
    _0110 = 0x06,
    #[doc = "Channel 7."]
    _0111 = 0x07,
    #[doc = "Channel 8."]
    _1000 = 0x08,
    #[doc = "Channel 9."]
    _1001 = 0x09,
    #[doc = "Channel 10."]
    _1010 = 0x0a,
    #[doc = "Channel 11."]
    _1011 = 0x0b,
    #[doc = "Channel 12."]
    _1100 = 0x0c,
    #[doc = "Channel 13."]
    _1101 = 0x0d,
    #[doc = "Channel 14."]
    _1110 = 0x0e,
    #[doc = "Channel 15."]
    _1111 = 0x0f,
}
impl Tsich {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Tsich {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Tsich {
    #[inline(always)]
    fn from(val: u8) -> Tsich {
        Tsich::from_bits(val)
    }
}
impl From<Tsich> for u8 {
    #[inline(always)]
    fn from(val: Tsich) -> u8 {
        Tsich::to_bits(val)
    }
}
