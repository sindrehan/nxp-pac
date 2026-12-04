#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Datavsize {
    #[doc = "Byte."]
    _00 = 0x0,
    #[doc = "Halfword."]
    _01 = 0x01,
    #[doc = "Word."]
    _10 = 0x02,
    #[doc = "Reserved. Any attempts to use this value results in UNPREDICTABLE behavior."]
    _11 = 0x03,
}
impl Datavsize {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Datavsize {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Datavsize {
    #[inline(always)]
    fn from(val: u8) -> Datavsize {
        Datavsize::from_bits(val)
    }
}
impl From<Datavsize> for u8 {
    #[inline(always)]
    fn from(val: Datavsize) -> u8 {
        Datavsize::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Fct0Function {
    #[doc = "Disabled."]
    _0000 = 0x0,
    _RESERVED_1 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    #[doc = "Instruction fetch."]
    _0100 = 0x04,
    #[doc = "Data operand read."]
    _0101 = 0x05,
    #[doc = "Data operand write."]
    _0110 = 0x06,
    #[doc = "Data operand (read + write)."]
    _0111 = 0x07,
    _RESERVED_8 = 0x08,
    _RESERVED_9 = 0x09,
    _RESERVED_a = 0x0a,
    _RESERVED_b = 0x0b,
    _RESERVED_c = 0x0c,
    _RESERVED_d = 0x0d,
    _RESERVED_e = 0x0e,
    _RESERVED_f = 0x0f,
}
impl Fct0Function {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Fct0Function {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Fct0Function {
    #[inline(always)]
    fn from(val: u8) -> Fct0Function {
        Fct0Function::from_bits(val)
    }
}
impl From<Fct0Function> for u8 {
    #[inline(always)]
    fn from(val: Fct0Function) -> u8 {
        Fct0Function::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Fct1Function {
    #[doc = "Disabled."]
    _0000 = 0x0,
    _RESERVED_1 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    #[doc = "Instruction fetch."]
    _0100 = 0x04,
    #[doc = "Data operand read."]
    _0101 = 0x05,
    #[doc = "Data operand write."]
    _0110 = 0x06,
    #[doc = "Data operand (read + write)."]
    _0111 = 0x07,
    _RESERVED_8 = 0x08,
    _RESERVED_9 = 0x09,
    _RESERVED_a = 0x0a,
    _RESERVED_b = 0x0b,
    _RESERVED_c = 0x0c,
    _RESERVED_d = 0x0d,
    _RESERVED_e = 0x0e,
    _RESERVED_f = 0x0f,
}
impl Fct1Function {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Fct1Function {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Fct1Function {
    #[inline(always)]
    fn from(val: u8) -> Fct1Function {
        Fct1Function::from_bits(val)
    }
}
impl From<Fct1Function> for u8 {
    #[inline(always)]
    fn from(val: Fct1Function) -> u8 {
        Fct1Function::to_bits(val)
    }
}
