#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Bootrom {
    #[doc = "Boot from Flash."]
    _00 = 0x0,
    #[doc = "Boot from ROM due to BOOTCFG0 pin assertion."]
    _01 = 0x01,
    #[doc = "Boot form ROM due to FOPT\\[7\\] configuration."]
    _10 = 0x02,
    #[doc = "Boot from ROM due to both BOOTCFG0 pin assertion and FOPT\\[7\\] configuration."]
    _11 = 0x03,
}
impl Bootrom {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Bootrom {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Bootrom {
    #[inline(always)]
    fn from(val: u8) -> Bootrom {
        Bootrom::from_bits(val)
    }
}
impl From<Bootrom> for u8 {
    #[inline(always)]
    fn from(val: Bootrom) -> u8 {
        Bootrom::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Forcerom {
    #[doc = "No effect."]
    _00 = 0x0,
    #[doc = "Force boot from ROM with RCM_MR\\[1\\] set."]
    _01 = 0x01,
    #[doc = "Force boot from ROM with RCM_MR\\[2\\] set."]
    _10 = 0x02,
    #[doc = "Force boot from ROM with RCM_MR\\[2:1\\] set."]
    _11 = 0x03,
}
impl Forcerom {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Forcerom {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Forcerom {
    #[inline(always)]
    fn from(val: u8) -> Forcerom {
        Forcerom::from_bits(val)
    }
}
impl From<Forcerom> for u8 {
    #[inline(always)]
    fn from(val: Forcerom) -> u8 {
        Forcerom::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Rstfltsel {
    #[doc = "Bus clock filter count is 1."]
    _00000 = 0x0,
    #[doc = "Bus clock filter count is 2."]
    _00001 = 0x01,
    #[doc = "Bus clock filter count is 3."]
    _00010 = 0x02,
    #[doc = "Bus clock filter count is 4."]
    _00011 = 0x03,
    #[doc = "Bus clock filter count is 5."]
    _00100 = 0x04,
    #[doc = "Bus clock filter count is 6."]
    _00101 = 0x05,
    #[doc = "Bus clock filter count is 7."]
    _00110 = 0x06,
    #[doc = "Bus clock filter count is 8."]
    _00111 = 0x07,
    #[doc = "Bus clock filter count is 9."]
    _01000 = 0x08,
    #[doc = "Bus clock filter count is 10."]
    _01001 = 0x09,
    #[doc = "Bus clock filter count is 11."]
    _01010 = 0x0a,
    #[doc = "Bus clock filter count is 12."]
    _01011 = 0x0b,
    #[doc = "Bus clock filter count is 13."]
    _01100 = 0x0c,
    #[doc = "Bus clock filter count is 14."]
    _01101 = 0x0d,
    #[doc = "Bus clock filter count is 15."]
    _01110 = 0x0e,
    #[doc = "Bus clock filter count is 16."]
    _01111 = 0x0f,
    #[doc = "Bus clock filter count is 17."]
    _10000 = 0x10,
    #[doc = "Bus clock filter count is 18."]
    _10001 = 0x11,
    #[doc = "Bus clock filter count is 19."]
    _10010 = 0x12,
    #[doc = "Bus clock filter count is 20."]
    _10011 = 0x13,
    #[doc = "Bus clock filter count is 21."]
    _10100 = 0x14,
    #[doc = "Bus clock filter count is 22."]
    _10101 = 0x15,
    #[doc = "Bus clock filter count is 23."]
    _10110 = 0x16,
    #[doc = "Bus clock filter count is 24."]
    _10111 = 0x17,
    #[doc = "Bus clock filter count is 25."]
    _11000 = 0x18,
    #[doc = "Bus clock filter count is 26."]
    _11001 = 0x19,
    #[doc = "Bus clock filter count is 27."]
    _11010 = 0x1a,
    #[doc = "Bus clock filter count is 28."]
    _11011 = 0x1b,
    #[doc = "Bus clock filter count is 29."]
    _11100 = 0x1c,
    #[doc = "Bus clock filter count is 30."]
    _11101 = 0x1d,
    #[doc = "Bus clock filter count is 31."]
    _11110 = 0x1e,
    #[doc = "Bus clock filter count is 32."]
    _11111 = 0x1f,
}
impl Rstfltsel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Rstfltsel {
        unsafe { core::mem::transmute(val & 0x1f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Rstfltsel {
    #[inline(always)]
    fn from(val: u8) -> Rstfltsel {
        Rstfltsel::from_bits(val)
    }
}
impl From<Rstfltsel> for u8 {
    #[inline(always)]
    fn from(val: Rstfltsel) -> u8 {
        Rstfltsel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Rstfltsrw {
    #[doc = "All filtering disabled."]
    _00 = 0x0,
    #[doc = "Bus clock filter enabled for normal operation."]
    _01 = 0x01,
    #[doc = "LPO clock filter enabled for normal operation."]
    _10 = 0x02,
    _RESERVED_3 = 0x03,
}
impl Rstfltsrw {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Rstfltsrw {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Rstfltsrw {
    #[inline(always)]
    fn from(val: u8) -> Rstfltsrw {
        Rstfltsrw::from_bits(val)
    }
}
impl From<Rstfltsrw> for u8 {
    #[inline(always)]
    fn from(val: Rstfltsrw) -> u8 {
        Rstfltsrw::to_bits(val)
    }
}
