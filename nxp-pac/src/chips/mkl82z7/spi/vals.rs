#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Ctas {
    #[doc = "CTAR0."]
    _000 = 0x0,
    #[doc = "CTAR1."]
    _001 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl Ctas {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Ctas {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Ctas {
    #[inline(always)]
    fn from(val: u8) -> Ctas {
        Ctas::from_bits(val)
    }
}
impl From<Ctas> for u8 {
    #[inline(always)]
    fn from(val: Ctas) -> u8 {
        Ctas::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Dconf {
    #[doc = "SPI."]
    _00 = 0x0,
    _RESERVED_1 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
}
impl Dconf {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Dconf {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Dconf {
    #[inline(always)]
    fn from(val: u8) -> Dconf {
        Dconf::from_bits(val)
    }
}
impl From<Dconf> for u8 {
    #[inline(always)]
    fn from(val: Dconf) -> u8 {
        Dconf::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pasc {
    #[doc = "Delay after Transfer Prescaler value is 1."]
    _00 = 0x0,
    #[doc = "Delay after Transfer Prescaler value is 3."]
    _01 = 0x01,
    #[doc = "Delay after Transfer Prescaler value is 5."]
    _10 = 0x02,
    #[doc = "Delay after Transfer Prescaler value is 7."]
    _11 = 0x03,
}
impl Pasc {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pasc {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pasc {
    #[inline(always)]
    fn from(val: u8) -> Pasc {
        Pasc::from_bits(val)
    }
}
impl From<Pasc> for u8 {
    #[inline(always)]
    fn from(val: Pasc) -> u8 {
        Pasc::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pbr {
    #[doc = "Baud Rate Prescaler value is 2."]
    _00 = 0x0,
    #[doc = "Baud Rate Prescaler value is 3."]
    _01 = 0x01,
    #[doc = "Baud Rate Prescaler value is 5."]
    _10 = 0x02,
    #[doc = "Baud Rate Prescaler value is 7."]
    _11 = 0x03,
}
impl Pbr {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pbr {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pbr {
    #[inline(always)]
    fn from(val: u8) -> Pbr {
        Pbr::from_bits(val)
    }
}
impl From<Pbr> for u8 {
    #[inline(always)]
    fn from(val: Pbr) -> u8 {
        Pbr::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pcs {
    #[doc = "Negate the PCS\\[x\\] signal."]
    _0 = 0x0,
    #[doc = "Assert the PCS\\[x\\] signal."]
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
    _RESERVED_10 = 0x10,
    _RESERVED_11 = 0x11,
    _RESERVED_12 = 0x12,
    _RESERVED_13 = 0x13,
    _RESERVED_14 = 0x14,
    _RESERVED_15 = 0x15,
    _RESERVED_16 = 0x16,
    _RESERVED_17 = 0x17,
    _RESERVED_18 = 0x18,
    _RESERVED_19 = 0x19,
    _RESERVED_1a = 0x1a,
    _RESERVED_1b = 0x1b,
    _RESERVED_1c = 0x1c,
    _RESERVED_1d = 0x1d,
    _RESERVED_1e = 0x1e,
    _RESERVED_1f = 0x1f,
    _RESERVED_20 = 0x20,
    _RESERVED_21 = 0x21,
    _RESERVED_22 = 0x22,
    _RESERVED_23 = 0x23,
    _RESERVED_24 = 0x24,
    _RESERVED_25 = 0x25,
    _RESERVED_26 = 0x26,
    _RESERVED_27 = 0x27,
    _RESERVED_28 = 0x28,
    _RESERVED_29 = 0x29,
    _RESERVED_2a = 0x2a,
    _RESERVED_2b = 0x2b,
    _RESERVED_2c = 0x2c,
    _RESERVED_2d = 0x2d,
    _RESERVED_2e = 0x2e,
    _RESERVED_2f = 0x2f,
    _RESERVED_30 = 0x30,
    _RESERVED_31 = 0x31,
    _RESERVED_32 = 0x32,
    _RESERVED_33 = 0x33,
    _RESERVED_34 = 0x34,
    _RESERVED_35 = 0x35,
    _RESERVED_36 = 0x36,
    _RESERVED_37 = 0x37,
    _RESERVED_38 = 0x38,
    _RESERVED_39 = 0x39,
    _RESERVED_3a = 0x3a,
    _RESERVED_3b = 0x3b,
    _RESERVED_3c = 0x3c,
    _RESERVED_3d = 0x3d,
    _RESERVED_3e = 0x3e,
    _RESERVED_3f = 0x3f,
}
impl Pcs {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pcs {
        unsafe { core::mem::transmute(val & 0x3f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pcs {
    #[inline(always)]
    fn from(val: u8) -> Pcs {
        Pcs::from_bits(val)
    }
}
impl From<Pcs> for u8 {
    #[inline(always)]
    fn from(val: Pcs) -> u8 {
        Pcs::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pcsis {
    #[doc = "The inactive state of PCSx is low."]
    _0 = 0x0,
    #[doc = "The inactive state of PCSx is high."]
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
    _RESERVED_10 = 0x10,
    _RESERVED_11 = 0x11,
    _RESERVED_12 = 0x12,
    _RESERVED_13 = 0x13,
    _RESERVED_14 = 0x14,
    _RESERVED_15 = 0x15,
    _RESERVED_16 = 0x16,
    _RESERVED_17 = 0x17,
    _RESERVED_18 = 0x18,
    _RESERVED_19 = 0x19,
    _RESERVED_1a = 0x1a,
    _RESERVED_1b = 0x1b,
    _RESERVED_1c = 0x1c,
    _RESERVED_1d = 0x1d,
    _RESERVED_1e = 0x1e,
    _RESERVED_1f = 0x1f,
    _RESERVED_20 = 0x20,
    _RESERVED_21 = 0x21,
    _RESERVED_22 = 0x22,
    _RESERVED_23 = 0x23,
    _RESERVED_24 = 0x24,
    _RESERVED_25 = 0x25,
    _RESERVED_26 = 0x26,
    _RESERVED_27 = 0x27,
    _RESERVED_28 = 0x28,
    _RESERVED_29 = 0x29,
    _RESERVED_2a = 0x2a,
    _RESERVED_2b = 0x2b,
    _RESERVED_2c = 0x2c,
    _RESERVED_2d = 0x2d,
    _RESERVED_2e = 0x2e,
    _RESERVED_2f = 0x2f,
    _RESERVED_30 = 0x30,
    _RESERVED_31 = 0x31,
    _RESERVED_32 = 0x32,
    _RESERVED_33 = 0x33,
    _RESERVED_34 = 0x34,
    _RESERVED_35 = 0x35,
    _RESERVED_36 = 0x36,
    _RESERVED_37 = 0x37,
    _RESERVED_38 = 0x38,
    _RESERVED_39 = 0x39,
    _RESERVED_3a = 0x3a,
    _RESERVED_3b = 0x3b,
    _RESERVED_3c = 0x3c,
    _RESERVED_3d = 0x3d,
    _RESERVED_3e = 0x3e,
    _RESERVED_3f = 0x3f,
}
impl Pcsis {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pcsis {
        unsafe { core::mem::transmute(val & 0x3f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pcsis {
    #[inline(always)]
    fn from(val: u8) -> Pcsis {
        Pcsis::from_bits(val)
    }
}
impl From<Pcsis> for u8 {
    #[inline(always)]
    fn from(val: Pcsis) -> u8 {
        Pcsis::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pcssck {
    #[doc = "PCS to SCK Prescaler value is 1."]
    _00 = 0x0,
    #[doc = "PCS to SCK Prescaler value is 3."]
    _01 = 0x01,
    #[doc = "PCS to SCK Prescaler value is 5."]
    _10 = 0x02,
    #[doc = "PCS to SCK Prescaler value is 7."]
    _11 = 0x03,
}
impl Pcssck {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pcssck {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pcssck {
    #[inline(always)]
    fn from(val: u8) -> Pcssck {
        Pcssck::from_bits(val)
    }
}
impl From<Pcssck> for u8 {
    #[inline(always)]
    fn from(val: Pcssck) -> u8 {
        Pcssck::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pdt {
    #[doc = "Delay after Transfer Prescaler value is 1."]
    _00 = 0x0,
    #[doc = "Delay after Transfer Prescaler value is 3."]
    _01 = 0x01,
    #[doc = "Delay after Transfer Prescaler value is 5."]
    _10 = 0x02,
    #[doc = "Delay after Transfer Prescaler value is 7."]
    _11 = 0x03,
}
impl Pdt {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pdt {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pdt {
    #[inline(always)]
    fn from(val: u8) -> Pdt {
        Pdt::from_bits(val)
    }
}
impl From<Pdt> for u8 {
    #[inline(always)]
    fn from(val: Pdt) -> u8 {
        Pdt::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum SmplPt {
    #[doc = "0 protocol clock cycles between SCK edge and SIN sample."]
    _00 = 0x0,
    #[doc = "1 protocol clock cycle between SCK edge and SIN sample."]
    _01 = 0x01,
    #[doc = "2 protocol clock cycles between SCK edge and SIN sample."]
    _10 = 0x02,
    _RESERVED_3 = 0x03,
}
impl SmplPt {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> SmplPt {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for SmplPt {
    #[inline(always)]
    fn from(val: u8) -> SmplPt {
        SmplPt::from_bits(val)
    }
}
impl From<SmplPt> for u8 {
    #[inline(always)]
    fn from(val: SmplPt) -> u8 {
        SmplPt::to_bits(val)
    }
}
