#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Inte(u32);
impl Inte {
    #[doc = "Interrupt is disabled."]
    pub const _0: Self = Self(0x0);
    #[doc = "Interrupt is enabled."]
    pub const _1: Self = Self(0x01);
}
impl Inte {
    pub const fn from_bits(val: u32) -> Inte {
        Self(val & 0xffff_ffff)
    }
    pub const fn to_bits(self) -> u32 {
        self.0
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Inte {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        match self.0 {
            0x0 => f.write_str("_0"),
            0x01 => f.write_str("_1"),
            other => core::write!(f, "0x{:02X}", other),
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Inte {
    fn format(&self, f: defmt::Formatter) {
        match self.0 {
            0x0 => defmt::write!(f, "_0"),
            0x01 => defmt::write!(f, "_1"),
            other => defmt::write!(f, "0x{:02X}", other),
        }
    }
}
impl From<u32> for Inte {
    #[inline(always)]
    fn from(val: u32) -> Inte {
        Inte::from_bits(val)
    }
}
impl From<Inte> for u32 {
    #[inline(always)]
    fn from(val: Inte) -> u32 {
        Inte::to_bits(val)
    }
}
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Intp(u32);
impl Intp {
    #[doc = "No interrupt."]
    pub const _0: Self = Self(0x0);
    #[doc = "Interrupt is pending."]
    pub const _1: Self = Self(0x01);
}
impl Intp {
    pub const fn from_bits(val: u32) -> Intp {
        Self(val & 0xffff_ffff)
    }
    pub const fn to_bits(self) -> u32 {
        self.0
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Intp {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        match self.0 {
            0x0 => f.write_str("_0"),
            0x01 => f.write_str("_1"),
            other => core::write!(f, "0x{:02X}", other),
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Intp {
    fn format(&self, f: defmt::Formatter) {
        match self.0 {
            0x0 => defmt::write!(f, "_0"),
            0x01 => defmt::write!(f, "_1"),
            other => defmt::write!(f, "0x{:02X}", other),
        }
    }
}
impl From<u32> for Intp {
    #[inline(always)]
    fn from(val: u32) -> Intp {
        Intp::from_bits(val)
    }
}
impl From<Intp> for u32 {
    #[inline(always)]
    fn from(val: Intp) -> u32 {
        Intp::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Irqn {
    #[doc = "32 interrupt inputs."]
    _00 = 0x0,
    _RESERVED_1 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
}
impl Irqn {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Irqn {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Irqn {
    #[inline(always)]
    fn from(val: u8) -> Irqn {
        Irqn::from_bits(val)
    }
}
impl From<Irqn> for u8 {
    #[inline(always)]
    fn from(val: Irqn) -> u8 {
        Irqn::to_bits(val)
    }
}
