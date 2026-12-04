#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Fslacc {
    #[doc = "Freescale factory access granted."]
    _00 = 0x0,
    #[doc = "Freescale factory access denied."]
    _01 = 0x01,
    #[doc = "Freescale factory access denied."]
    _10 = 0x02,
    #[doc = "Freescale factory access granted."]
    _11 = 0x03,
}
impl Fslacc {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Fslacc {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Fslacc {
    #[inline(always)]
    fn from(val: u8) -> Fslacc {
        Fslacc::from_bits(val)
    }
}
impl From<Fslacc> for u8 {
    #[inline(always)]
    fn from(val: Fslacc) -> u8 {
        Fslacc::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Keyen {
    #[doc = "Backdoor key access disabled."]
    _00 = 0x0,
    #[doc = "Backdoor key access disabled (preferred KEYEN state to disable backdoor key access)."]
    _01 = 0x01,
    #[doc = "Backdoor key access enabled."]
    _10 = 0x02,
    #[doc = "Backdoor key access disabled."]
    _11 = 0x03,
}
impl Keyen {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Keyen {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Keyen {
    #[inline(always)]
    fn from(val: u8) -> Keyen {
        Keyen::from_bits(val)
    }
}
impl From<Keyen> for u8 {
    #[inline(always)]
    fn from(val: Keyen) -> u8 {
        Keyen::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Meen {
    #[doc = "Mass erase is enabled."]
    _00 = 0x0,
    #[doc = "Mass erase is enabled."]
    _01 = 0x01,
    #[doc = "Mass erase is disabled."]
    _10 = 0x02,
    #[doc = "Mass erase is enabled."]
    _11 = 0x03,
}
impl Meen {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Meen {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Meen {
    #[inline(always)]
    fn from(val: u8) -> Meen {
        Meen::from_bits(val)
    }
}
impl From<Meen> for u8 {
    #[inline(always)]
    fn from(val: Meen) -> u8 {
        Meen::to_bits(val)
    }
}
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Numsg(u8);
impl Numsg {
    #[doc = "Program flash memory is divided into 32 segments (64 Kbytes, 128 Kbytes)."]
    pub const _100000: Self = Self(0x20);
    #[doc = "Program flash memory is divided into 40 segments (160 Kbytes)."]
    pub const _101000: Self = Self(0x28);
    #[doc = "Program flash memory is divided into 64 segments (256 Kbytes, 512 Kbytes)."]
    pub const _1000000: Self = Self(0x40);
}
impl Numsg {
    pub const fn from_bits(val: u8) -> Numsg {
        Self(val & 0xff)
    }
    pub const fn to_bits(self) -> u8 {
        self.0
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Numsg {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        match self.0 {
            0x20 => f.write_str("_100000"),
            0x28 => f.write_str("_101000"),
            0x40 => f.write_str("_1000000"),
            other => core::write!(f, "0x{:02X}", other),
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Numsg {
    fn format(&self, f: defmt::Formatter) {
        match self.0 {
            0x20 => defmt::write!(f, "_100000"),
            0x28 => defmt::write!(f, "_101000"),
            0x40 => defmt::write!(f, "_1000000"),
            other => defmt::write!(f, "0x{:02X}", other),
        }
    }
}
impl From<u8> for Numsg {
    #[inline(always)]
    fn from(val: u8) -> Numsg {
        Numsg::from_bits(val)
    }
}
impl From<Numsg> for u8 {
    #[inline(always)]
    fn from(val: Numsg) -> u8 {
        Numsg::to_bits(val)
    }
}
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Prot(u8);
impl Prot {
    #[doc = "Program flash region is protected."]
    pub const _0: Self = Self(0x0);
    #[doc = "Program flash region is not protected."]
    pub const _1: Self = Self(0x01);
}
impl Prot {
    pub const fn from_bits(val: u8) -> Prot {
        Self(val & 0xff)
    }
    pub const fn to_bits(self) -> u8 {
        self.0
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Prot {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        match self.0 {
            0x0 => f.write_str("_0"),
            0x01 => f.write_str("_1"),
            other => core::write!(f, "0x{:02X}", other),
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Prot {
    fn format(&self, f: defmt::Formatter) {
        match self.0 {
            0x0 => defmt::write!(f, "_0"),
            0x01 => defmt::write!(f, "_1"),
            other => defmt::write!(f, "0x{:02X}", other),
        }
    }
}
impl From<u8> for Prot {
    #[inline(always)]
    fn from(val: u8) -> Prot {
        Prot::from_bits(val)
    }
}
impl From<Prot> for u8 {
    #[inline(always)]
    fn from(val: Prot) -> u8 {
        Prot::to_bits(val)
    }
}
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Sa(u8);
impl Sa {
    #[doc = "Associated segment is accessible in supervisor mode only."]
    pub const _0: Self = Self(0x0);
    #[doc = "Associated segment is accessible in user or supervisor mode."]
    pub const _1: Self = Self(0x01);
}
impl Sa {
    pub const fn from_bits(val: u8) -> Sa {
        Self(val & 0xff)
    }
    pub const fn to_bits(self) -> u8 {
        self.0
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Sa {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        match self.0 {
            0x0 => f.write_str("_0"),
            0x01 => f.write_str("_1"),
            other => core::write!(f, "0x{:02X}", other),
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sa {
    fn format(&self, f: defmt::Formatter) {
        match self.0 {
            0x0 => defmt::write!(f, "_0"),
            0x01 => defmt::write!(f, "_1"),
            other => defmt::write!(f, "0x{:02X}", other),
        }
    }
}
impl From<u8> for Sa {
    #[inline(always)]
    fn from(val: u8) -> Sa {
        Sa::from_bits(val)
    }
}
impl From<Sa> for u8 {
    #[inline(always)]
    fn from(val: Sa) -> u8 {
        Sa::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Sec {
    #[doc = "MCU security status is secure."]
    _00 = 0x0,
    #[doc = "MCU security status is secure."]
    _01 = 0x01,
    #[doc = "MCU security status is unsecure. (The standard shipping condition of the flash memory module is unsecure.)."]
    _10 = 0x02,
    #[doc = "MCU security status is secure."]
    _11 = 0x03,
}
impl Sec {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Sec {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Sec {
    #[inline(always)]
    fn from(val: u8) -> Sec {
        Sec::from_bits(val)
    }
}
impl From<Sec> for u8 {
    #[inline(always)]
    fn from(val: Sec) -> u8 {
        Sec::to_bits(val)
    }
}
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Xa(u8);
impl Xa {
    #[doc = "Associated segment is accessible in execute mode only (as an instruction fetch)."]
    pub const _0: Self = Self(0x0);
    #[doc = "Associated segment is accessible as data or in execute mode."]
    pub const _1: Self = Self(0x01);
}
impl Xa {
    pub const fn from_bits(val: u8) -> Xa {
        Self(val & 0xff)
    }
    pub const fn to_bits(self) -> u8 {
        self.0
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Xa {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        match self.0 {
            0x0 => f.write_str("_0"),
            0x01 => f.write_str("_1"),
            other => core::write!(f, "0x{:02X}", other),
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Xa {
    fn format(&self, f: defmt::Formatter) {
        match self.0 {
            0x0 => defmt::write!(f, "_0"),
            0x01 => defmt::write!(f, "_1"),
            other => defmt::write!(f, "0x{:02X}", other),
        }
    }
}
impl From<u8> for Xa {
    #[inline(always)]
    fn from(val: u8) -> Xa {
        Xa::from_bits(val)
    }
}
impl From<Xa> for u8 {
    #[inline(always)]
    fn from(val: Xa) -> u8 {
        Xa::to_bits(val)
    }
}
