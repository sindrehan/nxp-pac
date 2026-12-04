#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Eattr {
    #[doc = "User mode, instruction access."]
    _000 = 0x0,
    #[doc = "User mode, data access."]
    _001 = 0x01,
    #[doc = "Supervisor mode, instruction access."]
    _010 = 0x02,
    #[doc = "Supervisor mode, data access."]
    _011 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl Eattr {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Eattr {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Eattr {
    #[inline(always)]
    fn from(val: u8) -> Eattr {
        Eattr::from_bits(val)
    }
}
impl From<Eattr> for u8 {
    #[inline(always)]
    fn from(val: Eattr) -> u8 {
        Eattr::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Nrgd {
    #[doc = "8 region descriptors."]
    _0000 = 0x0,
    #[doc = "12 region descriptors."]
    _0001 = 0x01,
    #[doc = "16 region descriptors."]
    _0010 = 0x02,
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
impl Nrgd {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Nrgd {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Nrgd {
    #[inline(always)]
    fn from(val: u8) -> Nrgd {
        Nrgd::from_bits(val)
    }
}
impl From<Nrgd> for u8 {
    #[inline(always)]
    fn from(val: Nrgd) -> u8 {
        Nrgd::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum RgdWord2M3sm {
    #[doc = "r/w/x; read, write and execute allowed."]
    _00 = 0x0,
    #[doc = "r/x; read and execute allowed, but no write."]
    _01 = 0x01,
    #[doc = "r/w; read and write allowed, but no execute."]
    _10 = 0x02,
    #[doc = "Same as User mode defined in M3UM."]
    _11 = 0x03,
}
impl RgdWord2M3sm {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> RgdWord2M3sm {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for RgdWord2M3sm {
    #[inline(always)]
    fn from(val: u8) -> RgdWord2M3sm {
        RgdWord2M3sm::from_bits(val)
    }
}
impl From<RgdWord2M3sm> for u8 {
    #[inline(always)]
    fn from(val: RgdWord2M3sm) -> u8 {
        RgdWord2M3sm::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum RgdWord2M3um {
    #[doc = "An attempted access of that mode may be terminated with an access error (if not allowed by another descriptor) and the access not performed."]
    _0 = 0x0,
    #[doc = "Allows the given access type to occur."]
    _1 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl RgdWord2M3um {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> RgdWord2M3um {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for RgdWord2M3um {
    #[inline(always)]
    fn from(val: u8) -> RgdWord2M3um {
        RgdWord2M3um::from_bits(val)
    }
}
impl From<RgdWord2M3um> for u8 {
    #[inline(always)]
    fn from(val: RgdWord2M3um) -> u8 {
        RgdWord2M3um::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum RgdaacM3sm {
    #[doc = "r/w/x; read, write and execute allowed."]
    _00 = 0x0,
    #[doc = "r/x; read and execute allowed, but no write."]
    _01 = 0x01,
    #[doc = "r/w; read and write allowed, but no execute."]
    _10 = 0x02,
    #[doc = "Same as User mode defined in M3UM."]
    _11 = 0x03,
}
impl RgdaacM3sm {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> RgdaacM3sm {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for RgdaacM3sm {
    #[inline(always)]
    fn from(val: u8) -> RgdaacM3sm {
        RgdaacM3sm::from_bits(val)
    }
}
impl From<RgdaacM3sm> for u8 {
    #[inline(always)]
    fn from(val: RgdaacM3sm) -> u8 {
        RgdaacM3sm::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum RgdaacM3um {
    #[doc = "An attempted access of that mode may be terminated with an access error (if not allowed by another descriptor) and the access not performed."]
    _0 = 0x0,
    #[doc = "Allows the given access type to occur."]
    _1 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl RgdaacM3um {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> RgdaacM3um {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for RgdaacM3um {
    #[inline(always)]
    fn from(val: u8) -> RgdaacM3um {
        RgdaacM3um::from_bits(val)
    }
}
impl From<RgdaacM3um> for u8 {
    #[inline(always)]
    fn from(val: RgdaacM3um) -> u8 {
        RgdaacM3um::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Sperr {
    #[doc = "No error has occurred for slave port n."]
    _0 = 0x0,
    #[doc = "An error has occurred for slave port n."]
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
}
impl Sperr {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Sperr {
        unsafe { core::mem::transmute(val & 0x1f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Sperr {
    #[inline(always)]
    fn from(val: u8) -> Sperr {
        Sperr::from_bits(val)
    }
}
impl From<Sperr> for u8 {
    #[inline(always)]
    fn from(val: Sperr) -> u8 {
        Sperr::to_bits(val)
    }
}
