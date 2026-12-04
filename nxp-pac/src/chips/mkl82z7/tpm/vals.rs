#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Cmod {
    #[doc = "TPM counter is disabled."]
    _00 = 0x0,
    #[doc = "TPM counter increments on every TPM counter clock."]
    _01 = 0x01,
    #[doc = "TPM counter increments on rising edge of TPM_EXTCLK synchronized to the TPM counter clock."]
    _10 = 0x02,
    _RESERVED_3 = 0x03,
}
impl Cmod {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Cmod {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Cmod {
    #[inline(always)]
    fn from(val: u8) -> Cmod {
        Cmod::from_bits(val)
    }
}
impl From<Cmod> for u8 {
    #[inline(always)]
    fn from(val: Cmod) -> u8 {
        Cmod::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Dbgmode {
    #[doc = "TPM counter is paused and does not increment during debug mode. Trigger inputs and input capture events are also ignored."]
    _00 = 0x0,
    _RESERVED_1 = 0x01,
    _RESERVED_2 = 0x02,
    #[doc = "TPM counter continues in debug mode."]
    _11 = 0x03,
}
impl Dbgmode {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Dbgmode {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Dbgmode {
    #[inline(always)]
    fn from(val: u8) -> Dbgmode {
        Dbgmode::from_bits(val)
    }
}
impl From<Dbgmode> for u8 {
    #[inline(always)]
    fn from(val: Dbgmode) -> u8 {
        Dbgmode::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Ps {
    #[doc = "Divide by 1."]
    _000 = 0x0,
    #[doc = "Divide by 2."]
    _001 = 0x01,
    #[doc = "Divide by 4."]
    _010 = 0x02,
    #[doc = "Divide by 8."]
    _011 = 0x03,
    #[doc = "Divide by 16."]
    _100 = 0x04,
    #[doc = "Divide by 32."]
    _101 = 0x05,
    #[doc = "Divide by 64."]
    _110 = 0x06,
    #[doc = "Divide by 128."]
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
pub enum Trgsel {
    _RESERVED_0 = 0x0,
    #[doc = "Channel 0 pin input capture."]
    _0001 = 0x01,
    #[doc = "Channel 1 pin input capture."]
    _0010 = 0x02,
    #[doc = "Channel 0 or Channel 1 pin input capture."]
    _0011 = 0x03,
    #[doc = "Channel 2 pin input capture."]
    _0100 = 0x04,
    #[doc = "Channel 0 or Channel 2 pin input capture."]
    _0101 = 0x05,
    #[doc = "Channel 1 or Channel 2 pin input capture."]
    _0110 = 0x06,
    #[doc = "Channel 0 or Channel 1 or Channel 2 pin input capture."]
    _0111 = 0x07,
    #[doc = "Channel 3 pin input capture."]
    _1000 = 0x08,
    #[doc = "Channel 0 or Channel 3 pin input capture."]
    _1001 = 0x09,
    #[doc = "Channel 1 or Channel 3 pin input capture."]
    _1010 = 0x0a,
    #[doc = "Channel 0 or Channel 1 or Channel 3 pin input capture."]
    _1011 = 0x0b,
    #[doc = "Channel 2 or Channel 3 pin input capture."]
    _1100 = 0x0c,
    #[doc = "Channel 0 or Channel 2 or Channel 3 pin input capture."]
    _1101 = 0x0d,
    #[doc = "Channel 1 or Channel 2 or Channel 3 pin input capture."]
    _1110 = 0x0e,
    #[doc = "Channel 0 or Channel 1 or Channel 2 or Channel 3 pin input capture."]
    _1111 = 0x0f,
}
impl Trgsel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Trgsel {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Trgsel {
    #[inline(always)]
    fn from(val: u8) -> Trgsel {
        Trgsel::from_bits(val)
    }
}
impl From<Trgsel> for u8 {
    #[inline(always)]
    fn from(val: Trgsel) -> u8 {
        Trgsel::to_bits(val)
    }
}
