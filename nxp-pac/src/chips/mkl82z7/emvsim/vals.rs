#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Getu(u8);
impl Getu {
    #[doc = "no additional ETUs inserted (default)."]
    pub const _0: Self = Self(0x0);
    #[doc = "1 additional ETU inserted."]
    pub const _1: Self = Self(0x01);
}
impl Getu {
    pub const fn from_bits(val: u8) -> Getu {
        Self(val & 0xff)
    }
    pub const fn to_bits(self) -> u8 {
        self.0
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Getu {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        match self.0 {
            0x0 => f.write_str("_0"),
            0x01 => f.write_str("_1"),
            other => core::write!(f, "0x{:02X}", other),
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Getu {
    fn format(&self, f: defmt::Formatter) {
        match self.0 {
            0x0 => defmt::write!(f, "_0"),
            0x01 => defmt::write!(f, "_1"),
            other => defmt::write!(f, "0x{:02X}", other),
        }
    }
}
impl From<u8> for Getu {
    #[inline(always)]
    fn from(val: u8) -> Getu {
        Getu::from_bits(val)
    }
}
impl From<Getu> for u8 {
    #[inline(always)]
    fn from(val: Getu) -> u8 {
        Getu::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Gpcnt0ClkSel {
    #[doc = "Disabled / Reset (default)."]
    _00 = 0x0,
    #[doc = "Card Clock."]
    _01 = 0x01,
    #[doc = "Receive Clock."]
    _10 = 0x02,
    #[doc = "ETU Clock (transmit clock)."]
    _11 = 0x03,
}
impl Gpcnt0ClkSel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Gpcnt0ClkSel {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Gpcnt0ClkSel {
    #[inline(always)]
    fn from(val: u8) -> Gpcnt0ClkSel {
        Gpcnt0ClkSel::from_bits(val)
    }
}
impl From<Gpcnt0ClkSel> for u8 {
    #[inline(always)]
    fn from(val: Gpcnt0ClkSel) -> u8 {
        Gpcnt0ClkSel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Gpcnt1ClkSel {
    #[doc = "Disabled / Reset (default)."]
    _00 = 0x0,
    #[doc = "Card Clock."]
    _01 = 0x01,
    #[doc = "Receive Clock."]
    _10 = 0x02,
    #[doc = "ETU Clock (transmit clock)."]
    _11 = 0x03,
}
impl Gpcnt1ClkSel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Gpcnt1ClkSel {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Gpcnt1ClkSel {
    #[inline(always)]
    fn from(val: u8) -> Gpcnt1ClkSel {
        Gpcnt1ClkSel::from_bits(val)
    }
}
impl From<Gpcnt1ClkSel> for u8 {
    #[inline(always)]
    fn from(val: Gpcnt1ClkSel) -> u8 {
        Gpcnt1ClkSel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum RnckThd {
    #[doc = "Zero Threshold. RTE will not be set."]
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
impl RnckThd {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> RnckThd {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for RnckThd {
    #[inline(always)]
    fn from(val: u8) -> RnckThd {
        RnckThd::from_bits(val)
    }
}
impl From<RnckThd> for u8 {
    #[inline(always)]
    fn from(val: RnckThd) -> u8 {
        RnckThd::to_bits(val)
    }
}
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct RxCnt(u8);
impl RxCnt {
    #[doc = "FIFO is emtpy."]
    pub const _0: Self = Self(0x0);
}
impl RxCnt {
    pub const fn from_bits(val: u8) -> RxCnt {
        Self(val & 0xff)
    }
    pub const fn to_bits(self) -> u8 {
        self.0
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for RxCnt {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        match self.0 {
            0x0 => f.write_str("_0"),
            other => core::write!(f, "0x{:02X}", other),
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for RxCnt {
    fn format(&self, f: defmt::Formatter) {
        match self.0 {
            0x0 => defmt::write!(f, "_0"),
            other => defmt::write!(f, "0x{:02X}", other),
        }
    }
}
impl From<u8> for RxCnt {
    #[inline(always)]
    fn from(val: u8) -> RxCnt {
        RxCnt::from_bits(val)
    }
}
impl From<RxCnt> for u8 {
    #[inline(always)]
    fn from(val: RxCnt) -> u8 {
        RxCnt::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum TnckThd {
    #[doc = "TNTE will never be set; retransmission after NACK reception is disabled."]
    _0 = 0x0,
    #[doc = "TNTE will be set after 1 nack is received; 0 retransmissions occurs."]
    _1 = 0x01,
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
impl TnckThd {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> TnckThd {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for TnckThd {
    #[inline(always)]
    fn from(val: u8) -> TnckThd {
        TnckThd::from_bits(val)
    }
}
impl From<TnckThd> for u8 {
    #[inline(always)]
    fn from(val: TnckThd) -> u8 {
        TnckThd::to_bits(val)
    }
}
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct TxCnt(u8);
impl TxCnt {
    #[doc = "FIFO is emtpy."]
    pub const _0: Self = Self(0x0);
}
impl TxCnt {
    pub const fn from_bits(val: u8) -> TxCnt {
        Self(val & 0xff)
    }
    pub const fn to_bits(self) -> u8 {
        self.0
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for TxCnt {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        match self.0 {
            0x0 => f.write_str("_0"),
            other => core::write!(f, "0x{:02X}", other),
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for TxCnt {
    fn format(&self, f: defmt::Formatter) {
        match self.0 {
            0x0 => defmt::write!(f, "_0"),
            other => defmt::write!(f, "0x{:02X}", other),
        }
    }
}
impl From<u8> for TxCnt {
    #[inline(always)]
    fn from(val: u8) -> TxCnt {
        TxCnt::from_bits(val)
    }
}
impl From<TxCnt> for u8 {
    #[inline(always)]
    fn from(val: TxCnt) -> u8 {
        TxCnt::to_bits(val)
    }
}
