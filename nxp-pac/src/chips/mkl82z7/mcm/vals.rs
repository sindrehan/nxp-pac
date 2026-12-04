#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Amc(u8);
impl Amc {
    #[doc = "A bus master connection to AXBS input port n is absent."]
    pub const _0: Self = Self(0x0);
    #[doc = "A bus master connection to AXBS input port n is present."]
    pub const _1: Self = Self(0x01);
}
impl Amc {
    pub const fn from_bits(val: u8) -> Amc {
        Self(val & 0xff)
    }
    pub const fn to_bits(self) -> u8 {
        self.0
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Amc {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        match self.0 {
            0x0 => f.write_str("_0"),
            0x01 => f.write_str("_1"),
            other => core::write!(f, "0x{:02X}", other),
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Amc {
    fn format(&self, f: defmt::Formatter) {
        match self.0 {
            0x0 => defmt::write!(f, "_0"),
            0x01 => defmt::write!(f, "_1"),
            other => defmt::write!(f, "0x{:02X}", other),
        }
    }
}
impl From<u8> for Amc {
    #[inline(always)]
    fn from(val: u8) -> Amc {
        Amc::from_bits(val)
    }
}
impl From<Amc> for u8 {
    #[inline(always)]
    fn from(val: Amc) -> u8 {
        Amc::to_bits(val)
    }
}
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Asc(u8);
impl Asc {
    #[doc = "A bus slave connection to AXBS input port n is absent."]
    pub const _0: Self = Self(0x0);
    #[doc = "A bus slave connection to AXBS input port n is present."]
    pub const _1: Self = Self(0x01);
}
impl Asc {
    pub const fn from_bits(val: u8) -> Asc {
        Self(val & 0xff)
    }
    pub const fn to_bits(self) -> u8 {
        self.0
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Asc {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        match self.0 {
            0x0 => f.write_str("_0"),
            0x01 => f.write_str("_1"),
            other => core::write!(f, "0x{:02X}", other),
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Asc {
    fn format(&self, f: defmt::Formatter) {
        match self.0 {
            0x0 => defmt::write!(f, "_0"),
            0x01 => defmt::write!(f, "_1"),
            other => defmt::write!(f, "0x{:02X}", other),
        }
    }
}
impl From<u8> for Asc {
    #[inline(always)]
    fn from(val: u8) -> Asc {
        Asc::from_bits(val)
    }
}
impl From<Asc> for u8 {
    #[inline(always)]
    fn from(val: Asc) -> u8 {
        Asc::to_bits(val)
    }
}
