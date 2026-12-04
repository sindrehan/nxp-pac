#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Tokenpid {
    _RESERVED_0 = 0x0,
    #[doc = "OUT Token. USB Module performs an OUT (TX) transaction."]
    _0001 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
    _RESERVED_8 = 0x08,
    #[doc = "IN Token. USB Module performs an In (RX) transaction."]
    _1001 = 0x09,
    _RESERVED_a = 0x0a,
    _RESERVED_b = 0x0b,
    _RESERVED_c = 0x0c,
    #[doc = "SETUP Token. USB Module performs a SETUP (TX) transaction."]
    _1101 = 0x0d,
    _RESERVED_e = 0x0e,
    _RESERVED_f = 0x0f,
}
impl Tokenpid {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Tokenpid {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Tokenpid {
    #[inline(always)]
    fn from(val: u8) -> Tokenpid {
        Tokenpid::from_bits(val)
    }
}
impl From<Tokenpid> for u8 {
    #[inline(always)]
    fn from(val: Tokenpid) -> u8 {
        Tokenpid::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum WakeOnThis {
    _RESERVED_0 = 0x0,
    #[doc = "Wake up on receiving OUT/SETUP token packet."]
    _0001 = 0x01,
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
    #[doc = "Wake up on receiving SETUP token packet.All other values are reserved."]
    _1101 = 0x0d,
    _RESERVED_e = 0x0e,
    _RESERVED_f = 0x0f,
}
impl WakeOnThis {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> WakeOnThis {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for WakeOnThis {
    #[inline(always)]
    fn from(val: u8) -> WakeOnThis {
        WakeOnThis::from_bits(val)
    }
}
impl From<WakeOnThis> for u8 {
    #[inline(always)]
    fn from(val: WakeOnThis) -> u8 {
        WakeOnThis::to_bits(val)
    }
}
