#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Llsm {
    #[doc = "VLLS0 if PMCTRL\\[STOPM\\]=VLLSx, reserved if PMCTRL\\[STOPM\\]=LLSx."]
    _000 = 0x0,
    #[doc = "VLLS1 if PMCTRL\\[STOPM\\]=VLLSx, reserved if PMCTRL\\[STOPM\\]=LLSx."]
    _001 = 0x01,
    #[doc = "VLLS2 if PMCTRL\\[STOPM\\]=VLLSx, LLS2 if PMCTRL\\[STOPM\\]=LLSx."]
    _010 = 0x02,
    #[doc = "VLLS3 if PMCTRL\\[STOPM\\]=VLLSx, LLS3 if PMCTRL\\[STOPM\\]=LLSx."]
    _011 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl Llsm {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Llsm {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Llsm {
    #[inline(always)]
    fn from(val: u8) -> Llsm {
        Llsm::from_bits(val)
    }
}
impl From<Llsm> for u8 {
    #[inline(always)]
    fn from(val: Llsm) -> u8 {
        Llsm::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pstopo {
    #[doc = "STOP - Normal Stop mode."]
    _00 = 0x0,
    #[doc = "PSTOP1 - Partial Stop with both system and bus clocks disabled."]
    _01 = 0x01,
    #[doc = "PSTOP2 - Partial Stop with system clock disabled and bus clock enabled."]
    _10 = 0x02,
    _RESERVED_3 = 0x03,
}
impl Pstopo {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pstopo {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pstopo {
    #[inline(always)]
    fn from(val: u8) -> Pstopo {
        Pstopo::from_bits(val)
    }
}
impl From<Pstopo> for u8 {
    #[inline(always)]
    fn from(val: Pstopo) -> u8 {
        Pstopo::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Runm {
    #[doc = "Normal Run mode (RUN)."]
    _00 = 0x0,
    _RESERVED_1 = 0x01,
    #[doc = "Very-Low-Power Run mode (VLPR)."]
    _10 = 0x02,
    #[doc = "High Speed Run mode (HSRUN)."]
    _11 = 0x03,
}
impl Runm {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Runm {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Runm {
    #[inline(always)]
    fn from(val: u8) -> Runm {
        Runm::from_bits(val)
    }
}
impl From<Runm> for u8 {
    #[inline(always)]
    fn from(val: Runm) -> u8 {
        Runm::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Stopm {
    #[doc = "Normal Stop (STOP)."]
    _000 = 0x0,
    _RESERVED_1 = 0x01,
    #[doc = "Very-Low-Power Stop (VLPS)."]
    _010 = 0x02,
    #[doc = "Low-Leakage Stop (LLSx)."]
    _011 = 0x03,
    #[doc = "Very-Low-Leakage Stop (VLLSx)."]
    _100 = 0x04,
    _RESERVED_5 = 0x05,
    #[doc = "Reseved."]
    _110 = 0x06,
    _RESERVED_7 = 0x07,
}
impl Stopm {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Stopm {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Stopm {
    #[inline(always)]
    fn from(val: u8) -> Stopm {
        Stopm::from_bits(val)
    }
}
impl From<Stopm> for u8 {
    #[inline(always)]
    fn from(val: Stopm) -> u8 {
        Stopm::to_bits(val)
    }
}
