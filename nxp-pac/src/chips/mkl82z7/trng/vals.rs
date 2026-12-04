#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum OscDiv {
    #[doc = "use ring oscillator with no divide."]
    _00 = 0x0,
    #[doc = "use ring oscillator divided-by-2."]
    _01 = 0x01,
    #[doc = "use ring oscillator divided-by-4."]
    _10 = 0x02,
    #[doc = "use ring oscillator divided-by-8."]
    _11 = 0x03,
}
impl OscDiv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> OscDiv {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for OscDiv {
    #[inline(always)]
    fn from(val: u8) -> OscDiv {
        OscDiv::from_bits(val)
    }
}
impl From<OscDiv> for u8 {
    #[inline(always)]
    fn from(val: OscDiv) -> u8 {
        OscDiv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum SampMode {
    #[doc = "use Von Neumann data into both Entropy shifter and Statistical Checker."]
    _00 = 0x0,
    #[doc = "use raw data into both Entropy shifter and Statistical Checker."]
    _01 = 0x01,
    #[doc = "use Von Neumann data into Entropy shifter. Use raw data into Statistical Checker."]
    _10 = 0x02,
    _RESERVED_3 = 0x03,
}
impl SampMode {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> SampMode {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for SampMode {
    #[inline(always)]
    fn from(val: u8) -> SampMode {
        SampMode::from_bits(val)
    }
}
impl From<SampMode> for u8 {
    #[inline(always)]
    fn from(val: SampMode) -> u8 {
        SampMode::to_bits(val)
    }
}
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Trng0ConfigOpt(u8);
impl Trng0ConfigOpt {
    #[doc = "TRNG_CONFIG_OPT for TRNG."]
    pub const _0x00: Self = Self(0x0);
}
impl Trng0ConfigOpt {
    pub const fn from_bits(val: u8) -> Trng0ConfigOpt {
        Self(val & 0xff)
    }
    pub const fn to_bits(self) -> u8 {
        self.0
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0ConfigOpt {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        match self.0 {
            0x0 => f.write_str("_0x00"),
            other => core::write!(f, "0x{:02X}", other),
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0ConfigOpt {
    fn format(&self, f: defmt::Formatter) {
        match self.0 {
            0x0 => defmt::write!(f, "_0x00"),
            other => defmt::write!(f, "0x{:02X}", other),
        }
    }
}
impl From<u8> for Trng0ConfigOpt {
    #[inline(always)]
    fn from(val: u8) -> Trng0ConfigOpt {
        Trng0ConfigOpt::from_bits(val)
    }
}
impl From<Trng0ConfigOpt> for u8 {
    #[inline(always)]
    fn from(val: Trng0ConfigOpt) -> u8 {
        Trng0ConfigOpt::to_bits(val)
    }
}
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Trng0EcoRev(u8);
impl Trng0EcoRev {
    #[doc = "TRNG_ECO_REV for TRNG."]
    pub const _0x00: Self = Self(0x0);
}
impl Trng0EcoRev {
    pub const fn from_bits(val: u8) -> Trng0EcoRev {
        Self(val & 0xff)
    }
    pub const fn to_bits(self) -> u8 {
        self.0
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0EcoRev {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        match self.0 {
            0x0 => f.write_str("_0x00"),
            other => core::write!(f, "0x{:02X}", other),
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0EcoRev {
    fn format(&self, f: defmt::Formatter) {
        match self.0 {
            0x0 => defmt::write!(f, "_0x00"),
            other => defmt::write!(f, "0x{:02X}", other),
        }
    }
}
impl From<u8> for Trng0EcoRev {
    #[inline(always)]
    fn from(val: u8) -> Trng0EcoRev {
        Trng0EcoRev::from_bits(val)
    }
}
impl From<Trng0EcoRev> for u8 {
    #[inline(always)]
    fn from(val: Trng0EcoRev) -> u8 {
        Trng0EcoRev::to_bits(val)
    }
}
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Trng0Era(u8);
impl Trng0Era {
    #[doc = "COMPILE_OPT for TRNG."]
    pub const _0x00: Self = Self(0x0);
}
impl Trng0Era {
    pub const fn from_bits(val: u8) -> Trng0Era {
        Self(val & 0xff)
    }
    pub const fn to_bits(self) -> u8 {
        self.0
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Era {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        match self.0 {
            0x0 => f.write_str("_0x00"),
            other => core::write!(f, "0x{:02X}", other),
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Era {
    fn format(&self, f: defmt::Formatter) {
        match self.0 {
            0x0 => defmt::write!(f, "_0x00"),
            other => defmt::write!(f, "0x{:02X}", other),
        }
    }
}
impl From<u8> for Trng0Era {
    #[inline(always)]
    fn from(val: u8) -> Trng0Era {
        Trng0Era::from_bits(val)
    }
}
impl From<Trng0Era> for u8 {
    #[inline(always)]
    fn from(val: Trng0Era) -> u8 {
        Trng0Era::to_bits(val)
    }
}
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Trng0IntgOpt(u8);
impl Trng0IntgOpt {
    #[doc = "INTG_OPT for TRNG."]
    pub const _0x00: Self = Self(0x0);
}
impl Trng0IntgOpt {
    pub const fn from_bits(val: u8) -> Trng0IntgOpt {
        Self(val & 0xff)
    }
    pub const fn to_bits(self) -> u8 {
        self.0
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0IntgOpt {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        match self.0 {
            0x0 => f.write_str("_0x00"),
            other => core::write!(f, "0x{:02X}", other),
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0IntgOpt {
    fn format(&self, f: defmt::Formatter) {
        match self.0 {
            0x0 => defmt::write!(f, "_0x00"),
            other => defmt::write!(f, "0x{:02X}", other),
        }
    }
}
impl From<u8> for Trng0IntgOpt {
    #[inline(always)]
    fn from(val: u8) -> Trng0IntgOpt {
        Trng0IntgOpt::from_bits(val)
    }
}
impl From<Trng0IntgOpt> for u8 {
    #[inline(always)]
    fn from(val: Trng0IntgOpt) -> u8 {
        Trng0IntgOpt::to_bits(val)
    }
}
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Trng0MajRev(u8);
impl Trng0MajRev {
    #[doc = "Major revision number for TRNG."]
    pub const _0x01: Self = Self(0x01);
}
impl Trng0MajRev {
    pub const fn from_bits(val: u8) -> Trng0MajRev {
        Self(val & 0xff)
    }
    pub const fn to_bits(self) -> u8 {
        self.0
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0MajRev {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        match self.0 {
            0x01 => f.write_str("_0x01"),
            other => core::write!(f, "0x{:02X}", other),
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0MajRev {
    fn format(&self, f: defmt::Formatter) {
        match self.0 {
            0x01 => defmt::write!(f, "_0x01"),
            other => defmt::write!(f, "0x{:02X}", other),
        }
    }
}
impl From<u8> for Trng0MajRev {
    #[inline(always)]
    fn from(val: u8) -> Trng0MajRev {
        Trng0MajRev::from_bits(val)
    }
}
impl From<Trng0MajRev> for u8 {
    #[inline(always)]
    fn from(val: Trng0MajRev) -> u8 {
        Trng0MajRev::to_bits(val)
    }
}
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Trng0MinRev(u8);
impl Trng0MinRev {
    #[doc = "Minor revision number for TRNG."]
    pub const _0x00: Self = Self(0x0);
}
impl Trng0MinRev {
    pub const fn from_bits(val: u8) -> Trng0MinRev {
        Self(val & 0xff)
    }
    pub const fn to_bits(self) -> u8 {
        self.0
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0MinRev {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        match self.0 {
            0x0 => f.write_str("_0x00"),
            other => core::write!(f, "0x{:02X}", other),
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0MinRev {
    fn format(&self, f: defmt::Formatter) {
        match self.0 {
            0x0 => defmt::write!(f, "_0x00"),
            other => defmt::write!(f, "0x{:02X}", other),
        }
    }
}
impl From<u8> for Trng0MinRev {
    #[inline(always)]
    fn from(val: u8) -> Trng0MinRev {
        Trng0MinRev::from_bits(val)
    }
}
impl From<Trng0MinRev> for u8 {
    #[inline(always)]
    fn from(val: Trng0MinRev) -> u8 {
        Trng0MinRev::to_bits(val)
    }
}
