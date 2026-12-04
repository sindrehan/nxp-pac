#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum As {
    #[doc = "Update."]
    _00 = 0x0,
    #[doc = "Initialize."]
    _01 = 0x01,
    #[doc = "Finalize."]
    _10 = 0x02,
    #[doc = "Initialize/Finalize."]
    _11 = 0x03,
}
impl As {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> As {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for As {
    #[inline(always)]
    fn from(val: u8) -> As {
        As::from_bits(val)
    }
}
impl From<As> for u8 {
    #[inline(always)]
    fn from(val: As) -> u8 {
        As::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Cl1 {
    #[doc = "LTC General Error."]
    _0000 = 0x0,
    #[doc = "AES."]
    _0001 = 0x01,
    #[doc = "DES."]
    _0010 = 0x02,
    _RESERVED_3 = 0x03,
    #[doc = "MDHA."]
    _0100 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
    #[doc = "Public Key."]
    _1000 = 0x08,
    _RESERVED_9 = 0x09,
    _RESERVED_a = 0x0a,
    _RESERVED_b = 0x0b,
    _RESERVED_c = 0x0c,
    _RESERVED_d = 0x0d,
    _RESERVED_e = 0x0e,
    _RESERVED_f = 0x0f,
}
impl Cl1 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Cl1 {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Cl1 {
    #[inline(always)]
    fn from(val: u8) -> Cl1 {
        Cl1::from_bits(val)
    }
}
impl From<Cl1> for u8 {
    #[inline(always)]
    fn from(val: Cl1) -> u8 {
        Cl1::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Errid1 {
    _RESERVED_0 = 0x0,
    #[doc = "Mode Error."]
    _0001 = 0x01,
    #[doc = "Data Size Error, including PKHA N Register Size Error."]
    _0010 = 0x02,
    #[doc = "Key Size Error, including PKHA E Register Size Error."]
    _0011 = 0x03,
    #[doc = "PKHA A Register Size Error."]
    _0100 = 0x04,
    #[doc = "PKHA B Register Size Error."]
    _0101 = 0x05,
    #[doc = "Data Arrived out of Sequence Error."]
    _0110 = 0x06,
    #[doc = "PKHA Divide by Zero Error."]
    _0111 = 0x07,
    #[doc = "PKHA Modulus Even Error."]
    _1000 = 0x08,
    #[doc = "DES Key Parity Error."]
    _1001 = 0x09,
    #[doc = "ICV Check Failed."]
    _1010 = 0x0a,
    #[doc = "Internal Hardware Failure."]
    _1011 = 0x0b,
    #[doc = "CCM AAD Size Error (either 1. AAD flag in B0 =1 and no AAD type provided, 2. AAD flag in B0 = 0 and AAD povided, or 3. AAD flag in B0 =1 and not enough AAD provided - expecting more based on AAD size.)."]
    _1100 = 0x0c,
    _RESERVED_d = 0x0d,
    _RESERVED_e = 0x0e,
    #[doc = "Invalid Crypto Engine Selected."]
    _1111 = 0x0f,
}
impl Errid1 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Errid1 {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Errid1 {
    #[inline(always)]
    fn from(val: u8) -> Errid1 {
        Errid1::from_bits(val)
    }
}
impl From<Errid1> for u8 {
    #[inline(always)]
    fn from(val: Errid1) -> u8 {
        Errid1::to_bits(val)
    }
}
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Ltc0MdAlg(u8);
impl Ltc0MdAlg {
    #[doc = "AES."]
    pub const _00010000: Self = Self(0x10);
    #[doc = "DES."]
    pub const _00100000: Self = Self(0x20);
    #[doc = "3DES."]
    pub const _00100001: Self = Self(0x21);
    #[doc = "MDHA - SHA-1."]
    pub const _01000001: Self = Self(0x41);
    #[doc = "MDHA - SHA-224."]
    pub const _01000010: Self = Self(0x42);
    #[doc = "MDHA - SHA-256."]
    pub const _01000011: Self = Self(0x43);
}
impl Ltc0MdAlg {
    pub const fn from_bits(val: u8) -> Ltc0MdAlg {
        Self(val & 0xff)
    }
    pub const fn to_bits(self) -> u8 {
        self.0
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0MdAlg {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        match self.0 {
            0x10 => f.write_str("_00010000"),
            0x20 => f.write_str("_00100000"),
            0x21 => f.write_str("_00100001"),
            0x41 => f.write_str("_01000001"),
            0x42 => f.write_str("_01000010"),
            0x43 => f.write_str("_01000011"),
            other => core::write!(f, "0x{:02X}", other),
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0MdAlg {
    fn format(&self, f: defmt::Formatter) {
        match self.0 {
            0x10 => defmt::write!(f, "_00010000"),
            0x20 => defmt::write!(f, "_00100000"),
            0x21 => defmt::write!(f, "_00100001"),
            0x41 => defmt::write!(f, "_01000001"),
            0x42 => defmt::write!(f, "_01000010"),
            0x43 => defmt::write!(f, "_01000011"),
            other => defmt::write!(f, "0x{:02X}", other),
        }
    }
}
impl From<u8> for Ltc0MdAlg {
    #[inline(always)]
    fn from(val: u8) -> Ltc0MdAlg {
        Ltc0MdAlg::from_bits(val)
    }
}
impl From<Ltc0MdAlg> for u8 {
    #[inline(always)]
    fn from(val: Ltc0MdAlg) -> u8 {
        Ltc0MdAlg::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Ltc0MdpkAlg {
    _RESERVED_0 = 0x0,
    _RESERVED_1 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
    #[doc = "PKHA."]
    _1000 = 0x08,
    _RESERVED_9 = 0x09,
    _RESERVED_a = 0x0a,
    _RESERVED_b = 0x0b,
    _RESERVED_c = 0x0c,
    _RESERVED_d = 0x0d,
    _RESERVED_e = 0x0e,
    _RESERVED_f = 0x0f,
}
impl Ltc0MdpkAlg {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Ltc0MdpkAlg {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Ltc0MdpkAlg {
    #[inline(always)]
    fn from(val: u8) -> Ltc0MdpkAlg {
        Ltc0MdpkAlg::from_bits(val)
    }
}
impl From<Ltc0MdpkAlg> for u8 {
    #[inline(always)]
    fn from(val: Ltc0MdpkAlg) -> u8 {
        Ltc0MdpkAlg::to_bits(val)
    }
}
