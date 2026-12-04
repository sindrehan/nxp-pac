#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Tcr(u8);
impl Tcr {
    #[doc = "Time Prescaler Register overflows every 32768 clock cycles."]
    pub const _0: Self = Self(0x0);
    #[doc = "Time Prescaler Register overflows every 32767 clock cycles."]
    pub const _1: Self = Self(0x01);
    #[doc = "Time Prescaler Register overflows every 32641 clock cycles."]
    pub const _1111111: Self = Self(0x7f);
    #[doc = "Time Prescaler Register overflows every 32896 clock cycles."]
    pub const _10000000: Self = Self(0x80);
    #[doc = "Time Prescaler Register overflows every 32769 clock cycles."]
    pub const _11111111: Self = Self(0xff);
}
impl Tcr {
    pub const fn from_bits(val: u8) -> Tcr {
        Self(val & 0xff)
    }
    pub const fn to_bits(self) -> u8 {
        self.0
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Tcr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        match self.0 {
            0x0 => f.write_str("_0"),
            0x01 => f.write_str("_1"),
            0x7f => f.write_str("_1111111"),
            0x80 => f.write_str("_10000000"),
            0xff => f.write_str("_11111111"),
            other => core::write!(f, "0x{:02X}", other),
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Tcr {
    fn format(&self, f: defmt::Formatter) {
        match self.0 {
            0x0 => defmt::write!(f, "_0"),
            0x01 => defmt::write!(f, "_1"),
            0x7f => defmt::write!(f, "_1111111"),
            0x80 => defmt::write!(f, "_10000000"),
            0xff => defmt::write!(f, "_11111111"),
            other => defmt::write!(f, "0x{:02X}", other),
        }
    }
}
impl From<u8> for Tcr {
    #[inline(always)]
    fn from(val: u8) -> Tcr {
        Tcr::from_bits(val)
    }
}
impl From<Tcr> for u8 {
    #[inline(always)]
    fn from(val: Tcr) -> u8 {
        Tcr::to_bits(val)
    }
}
