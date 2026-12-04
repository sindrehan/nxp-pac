#[doc = "RNG TRNG Entropy Read Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Ent0(pub u32);
impl Trng0Ent0 {
    #[doc = "Entropy Value."]
    #[must_use]
    #[inline(always)]
    pub const fn ent(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Entropy Value."]
    #[inline(always)]
    pub const fn set_ent(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Trng0Ent0 {
    #[inline(always)]
    fn default() -> Trng0Ent0 {
        Trng0Ent0(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Ent0 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Ent0")
            .field("ent", &self.ent())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Ent0 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Trng0Ent0 {{ ent: {=u32:?} }}", self.ent())
    }
}
#[doc = "RNG TRNG Entropy Read Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Ent1(pub u32);
impl Trng0Ent1 {
    #[doc = "Entropy Value."]
    #[must_use]
    #[inline(always)]
    pub const fn ent(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Entropy Value."]
    #[inline(always)]
    pub const fn set_ent(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Trng0Ent1 {
    #[inline(always)]
    fn default() -> Trng0Ent1 {
        Trng0Ent1(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Ent1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Ent1")
            .field("ent", &self.ent())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Ent1 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Trng0Ent1 {{ ent: {=u32:?} }}", self.ent())
    }
}
#[doc = "RNG TRNG Entropy Read Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Ent10(pub u32);
impl Trng0Ent10 {
    #[doc = "Entropy Value."]
    #[must_use]
    #[inline(always)]
    pub const fn ent(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Entropy Value."]
    #[inline(always)]
    pub const fn set_ent(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Trng0Ent10 {
    #[inline(always)]
    fn default() -> Trng0Ent10 {
        Trng0Ent10(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Ent10 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Ent10")
            .field("ent", &self.ent())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Ent10 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Trng0Ent10 {{ ent: {=u32:?} }}", self.ent())
    }
}
#[doc = "RNG TRNG Entropy Read Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Ent11(pub u32);
impl Trng0Ent11 {
    #[doc = "Entropy Value."]
    #[must_use]
    #[inline(always)]
    pub const fn ent(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Entropy Value."]
    #[inline(always)]
    pub const fn set_ent(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Trng0Ent11 {
    #[inline(always)]
    fn default() -> Trng0Ent11 {
        Trng0Ent11(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Ent11 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Ent11")
            .field("ent", &self.ent())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Ent11 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Trng0Ent11 {{ ent: {=u32:?} }}", self.ent())
    }
}
#[doc = "RNG TRNG Entropy Read Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Ent12(pub u32);
impl Trng0Ent12 {
    #[doc = "Entropy Value."]
    #[must_use]
    #[inline(always)]
    pub const fn ent(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Entropy Value."]
    #[inline(always)]
    pub const fn set_ent(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Trng0Ent12 {
    #[inline(always)]
    fn default() -> Trng0Ent12 {
        Trng0Ent12(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Ent12 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Ent12")
            .field("ent", &self.ent())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Ent12 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Trng0Ent12 {{ ent: {=u32:?} }}", self.ent())
    }
}
#[doc = "RNG TRNG Entropy Read Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Ent13(pub u32);
impl Trng0Ent13 {
    #[doc = "Entropy Value."]
    #[must_use]
    #[inline(always)]
    pub const fn ent(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Entropy Value."]
    #[inline(always)]
    pub const fn set_ent(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Trng0Ent13 {
    #[inline(always)]
    fn default() -> Trng0Ent13 {
        Trng0Ent13(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Ent13 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Ent13")
            .field("ent", &self.ent())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Ent13 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Trng0Ent13 {{ ent: {=u32:?} }}", self.ent())
    }
}
#[doc = "RNG TRNG Entropy Read Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Ent14(pub u32);
impl Trng0Ent14 {
    #[doc = "Entropy Value."]
    #[must_use]
    #[inline(always)]
    pub const fn ent(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Entropy Value."]
    #[inline(always)]
    pub const fn set_ent(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Trng0Ent14 {
    #[inline(always)]
    fn default() -> Trng0Ent14 {
        Trng0Ent14(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Ent14 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Ent14")
            .field("ent", &self.ent())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Ent14 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Trng0Ent14 {{ ent: {=u32:?} }}", self.ent())
    }
}
#[doc = "RNG TRNG Entropy Read Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Ent15(pub u32);
impl Trng0Ent15 {
    #[doc = "Entropy Value."]
    #[must_use]
    #[inline(always)]
    pub const fn ent(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Entropy Value."]
    #[inline(always)]
    pub const fn set_ent(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Trng0Ent15 {
    #[inline(always)]
    fn default() -> Trng0Ent15 {
        Trng0Ent15(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Ent15 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Ent15")
            .field("ent", &self.ent())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Ent15 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Trng0Ent15 {{ ent: {=u32:?} }}", self.ent())
    }
}
#[doc = "RNG TRNG Entropy Read Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Ent2(pub u32);
impl Trng0Ent2 {
    #[doc = "Entropy Value."]
    #[must_use]
    #[inline(always)]
    pub const fn ent(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Entropy Value."]
    #[inline(always)]
    pub const fn set_ent(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Trng0Ent2 {
    #[inline(always)]
    fn default() -> Trng0Ent2 {
        Trng0Ent2(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Ent2 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Ent2")
            .field("ent", &self.ent())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Ent2 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Trng0Ent2 {{ ent: {=u32:?} }}", self.ent())
    }
}
#[doc = "RNG TRNG Entropy Read Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Ent3(pub u32);
impl Trng0Ent3 {
    #[doc = "Entropy Value."]
    #[must_use]
    #[inline(always)]
    pub const fn ent(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Entropy Value."]
    #[inline(always)]
    pub const fn set_ent(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Trng0Ent3 {
    #[inline(always)]
    fn default() -> Trng0Ent3 {
        Trng0Ent3(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Ent3 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Ent3")
            .field("ent", &self.ent())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Ent3 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Trng0Ent3 {{ ent: {=u32:?} }}", self.ent())
    }
}
#[doc = "RNG TRNG Entropy Read Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Ent4(pub u32);
impl Trng0Ent4 {
    #[doc = "Entropy Value."]
    #[must_use]
    #[inline(always)]
    pub const fn ent(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Entropy Value."]
    #[inline(always)]
    pub const fn set_ent(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Trng0Ent4 {
    #[inline(always)]
    fn default() -> Trng0Ent4 {
        Trng0Ent4(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Ent4 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Ent4")
            .field("ent", &self.ent())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Ent4 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Trng0Ent4 {{ ent: {=u32:?} }}", self.ent())
    }
}
#[doc = "RNG TRNG Entropy Read Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Ent5(pub u32);
impl Trng0Ent5 {
    #[doc = "Entropy Value."]
    #[must_use]
    #[inline(always)]
    pub const fn ent(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Entropy Value."]
    #[inline(always)]
    pub const fn set_ent(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Trng0Ent5 {
    #[inline(always)]
    fn default() -> Trng0Ent5 {
        Trng0Ent5(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Ent5 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Ent5")
            .field("ent", &self.ent())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Ent5 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Trng0Ent5 {{ ent: {=u32:?} }}", self.ent())
    }
}
#[doc = "RNG TRNG Entropy Read Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Ent6(pub u32);
impl Trng0Ent6 {
    #[doc = "Entropy Value."]
    #[must_use]
    #[inline(always)]
    pub const fn ent(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Entropy Value."]
    #[inline(always)]
    pub const fn set_ent(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Trng0Ent6 {
    #[inline(always)]
    fn default() -> Trng0Ent6 {
        Trng0Ent6(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Ent6 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Ent6")
            .field("ent", &self.ent())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Ent6 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Trng0Ent6 {{ ent: {=u32:?} }}", self.ent())
    }
}
#[doc = "RNG TRNG Entropy Read Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Ent7(pub u32);
impl Trng0Ent7 {
    #[doc = "Entropy Value."]
    #[must_use]
    #[inline(always)]
    pub const fn ent(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Entropy Value."]
    #[inline(always)]
    pub const fn set_ent(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Trng0Ent7 {
    #[inline(always)]
    fn default() -> Trng0Ent7 {
        Trng0Ent7(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Ent7 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Ent7")
            .field("ent", &self.ent())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Ent7 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Trng0Ent7 {{ ent: {=u32:?} }}", self.ent())
    }
}
#[doc = "RNG TRNG Entropy Read Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Ent8(pub u32);
impl Trng0Ent8 {
    #[doc = "Entropy Value."]
    #[must_use]
    #[inline(always)]
    pub const fn ent(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Entropy Value."]
    #[inline(always)]
    pub const fn set_ent(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Trng0Ent8 {
    #[inline(always)]
    fn default() -> Trng0Ent8 {
        Trng0Ent8(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Ent8 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Ent8")
            .field("ent", &self.ent())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Ent8 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Trng0Ent8 {{ ent: {=u32:?} }}", self.ent())
    }
}
#[doc = "RNG TRNG Entropy Read Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Ent9(pub u32);
impl Trng0Ent9 {
    #[doc = "Entropy Value."]
    #[must_use]
    #[inline(always)]
    pub const fn ent(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Entropy Value."]
    #[inline(always)]
    pub const fn set_ent(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Trng0Ent9 {
    #[inline(always)]
    fn default() -> Trng0Ent9 {
        Trng0Ent9(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Ent9 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Ent9")
            .field("ent", &self.ent())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Ent9 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Trng0Ent9 {{ ent: {=u32:?} }}", self.ent())
    }
}
#[doc = "TRNG0 Frequency Count Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Frqcnt(pub u32);
impl Trng0Frqcnt {
    #[doc = "Frequency Count."]
    #[must_use]
    #[inline(always)]
    pub const fn frq_ct(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x003f_ffff;
        val as u32
    }
    #[doc = "Frequency Count."]
    #[inline(always)]
    pub const fn set_frq_ct(&mut self, val: u32) {
        self.0 = (self.0 & !(0x003f_ffff << 0usize)) | (((val as u32) & 0x003f_ffff) << 0usize);
    }
}
impl Default for Trng0Frqcnt {
    #[inline(always)]
    fn default() -> Trng0Frqcnt {
        Trng0Frqcnt(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Frqcnt {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Frqcnt")
            .field("frq_ct", &self.frq_ct())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Frqcnt {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Trng0Frqcnt {{ frq_ct: {=u32:?} }}", self.frq_ct())
    }
}
#[doc = "TRNG0 Frequency Count Maximum Limit Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Frqmax(pub u32);
impl Trng0Frqmax {
    #[doc = "Frequency Counter Maximum Limit."]
    #[must_use]
    #[inline(always)]
    pub const fn frq_max(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x003f_ffff;
        val as u32
    }
    #[doc = "Frequency Counter Maximum Limit."]
    #[inline(always)]
    pub const fn set_frq_max(&mut self, val: u32) {
        self.0 = (self.0 & !(0x003f_ffff << 0usize)) | (((val as u32) & 0x003f_ffff) << 0usize);
    }
}
impl Default for Trng0Frqmax {
    #[inline(always)]
    fn default() -> Trng0Frqmax {
        Trng0Frqmax(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Frqmax {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Frqmax")
            .field("frq_max", &self.frq_max())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Frqmax {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Trng0Frqmax {{ frq_max: {=u32:?} }}", self.frq_max())
    }
}
#[doc = "TRNG0 Frequency Count Minimum Limit Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Frqmin(pub u32);
impl Trng0Frqmin {
    #[doc = "Frequency Count Minimum Limit."]
    #[must_use]
    #[inline(always)]
    pub const fn frq_min(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x003f_ffff;
        val as u32
    }
    #[doc = "Frequency Count Minimum Limit."]
    #[inline(always)]
    pub const fn set_frq_min(&mut self, val: u32) {
        self.0 = (self.0 & !(0x003f_ffff << 0usize)) | (((val as u32) & 0x003f_ffff) << 0usize);
    }
}
impl Default for Trng0Frqmin {
    #[inline(always)]
    fn default() -> Trng0Frqmin {
        Trng0Frqmin(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Frqmin {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Frqmin")
            .field("frq_min", &self.frq_min())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Frqmin {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Trng0Frqmin {{ frq_min: {=u32:?} }}", self.frq_min())
    }
}
#[doc = "TRNG0 Interrupt Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0IntCtrl(pub u32);
impl Trng0IntCtrl {
    #[doc = "Bit position that can be cleared if corresponding bit of INT_STATUS has been asserted."]
    #[must_use]
    #[inline(always)]
    pub const fn hw_err(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Bit position that can be cleared if corresponding bit of INT_STATUS has been asserted."]
    #[inline(always)]
    pub const fn set_hw_err(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Same behavior as bit 0 above."]
    #[must_use]
    #[inline(always)]
    pub const fn ent_val(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Same behavior as bit 0 above."]
    #[inline(always)]
    pub const fn set_ent_val(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Same behavior as bit 0 above."]
    #[must_use]
    #[inline(always)]
    pub const fn frq_ct_fail(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Same behavior as bit 0 above."]
    #[inline(always)]
    pub const fn set_frq_ct_fail(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Reserved but writeable."]
    #[must_use]
    #[inline(always)]
    pub const fn unused(&self) -> u32 {
        let val = (self.0 >> 3usize) & 0x1fff_ffff;
        val as u32
    }
    #[doc = "Reserved but writeable."]
    #[inline(always)]
    pub const fn set_unused(&mut self, val: u32) {
        self.0 = (self.0 & !(0x1fff_ffff << 3usize)) | (((val as u32) & 0x1fff_ffff) << 3usize);
    }
}
impl Default for Trng0IntCtrl {
    #[inline(always)]
    fn default() -> Trng0IntCtrl {
        Trng0IntCtrl(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0IntCtrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0IntCtrl")
            .field("hw_err", &self.hw_err())
            .field("ent_val", &self.ent_val())
            .field("frq_ct_fail", &self.frq_ct_fail())
            .field("unused", &self.unused())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0IntCtrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Trng0IntCtrl {{ hw_err: {=bool:?}, ent_val: {=bool:?}, frq_ct_fail: {=bool:?}, unused: {=u32:?} }}",
            self.hw_err(),
            self.ent_val(),
            self.frq_ct_fail(),
            self.unused()
        )
    }
}
#[doc = "TRNG0 Mask Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0IntMask(pub u32);
impl Trng0IntMask {
    #[doc = "Bit position that can be cleared if corresponding bit of INT_STATUS has been asserted."]
    #[must_use]
    #[inline(always)]
    pub const fn hw_err(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Bit position that can be cleared if corresponding bit of INT_STATUS has been asserted."]
    #[inline(always)]
    pub const fn set_hw_err(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Same behavior as bit 0 above."]
    #[must_use]
    #[inline(always)]
    pub const fn ent_val(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Same behavior as bit 0 above."]
    #[inline(always)]
    pub const fn set_ent_val(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Same behavior as bit 0 above."]
    #[must_use]
    #[inline(always)]
    pub const fn frq_ct_fail(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Same behavior as bit 0 above."]
    #[inline(always)]
    pub const fn set_frq_ct_fail(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
}
impl Default for Trng0IntMask {
    #[inline(always)]
    fn default() -> Trng0IntMask {
        Trng0IntMask(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0IntMask {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0IntMask")
            .field("hw_err", &self.hw_err())
            .field("ent_val", &self.ent_val())
            .field("frq_ct_fail", &self.frq_ct_fail())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0IntMask {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Trng0IntMask {{ hw_err: {=bool:?}, ent_val: {=bool:?}, frq_ct_fail: {=bool:?} }}",
            self.hw_err(),
            self.ent_val(),
            self.frq_ct_fail()
        )
    }
}
#[doc = "TRNG0 Interrupt Status Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0IntStatus(pub u32);
impl Trng0IntStatus {
    #[doc = "Read: Error status."]
    #[must_use]
    #[inline(always)]
    pub const fn hw_err(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Read: Error status."]
    #[inline(always)]
    pub const fn set_hw_err(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Read only: Entropy Valid."]
    #[must_use]
    #[inline(always)]
    pub const fn ent_val(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Read only: Entropy Valid."]
    #[inline(always)]
    pub const fn set_ent_val(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Read only: Frequency Count Fail."]
    #[must_use]
    #[inline(always)]
    pub const fn frq_ct_fail(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Read only: Frequency Count Fail."]
    #[inline(always)]
    pub const fn set_frq_ct_fail(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
}
impl Default for Trng0IntStatus {
    #[inline(always)]
    fn default() -> Trng0IntStatus {
        Trng0IntStatus(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0IntStatus {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0IntStatus")
            .field("hw_err", &self.hw_err())
            .field("ent_val", &self.ent_val())
            .field("frq_ct_fail", &self.frq_ct_fail())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0IntStatus {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Trng0IntStatus {{ hw_err: {=bool:?}, ent_val: {=bool:?}, frq_ct_fail: {=bool:?} }}",
            self.hw_err(),
            self.ent_val(),
            self.frq_ct_fail()
        )
    }
}
#[doc = "TRNG0 Miscellaneous Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Mctl(pub u32);
impl Trng0Mctl {
    #[doc = "Sample Mode."]
    #[must_use]
    #[inline(always)]
    pub const fn samp_mode(&self) -> super::vals::SampMode {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::SampMode::from_bits(val as u8)
    }
    #[doc = "Sample Mode."]
    #[inline(always)]
    pub const fn set_samp_mode(&mut self, val: super::vals::SampMode) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
    #[doc = "Oscillator Divide."]
    #[must_use]
    #[inline(always)]
    pub const fn osc_div(&self) -> super::vals::OscDiv {
        let val = (self.0 >> 2usize) & 0x03;
        super::vals::OscDiv::from_bits(val as u8)
    }
    #[doc = "Oscillator Divide."]
    #[inline(always)]
    pub const fn set_osc_div(&mut self, val: super::vals::OscDiv) {
        self.0 = (self.0 & !(0x03 << 2usize)) | (((val.to_bits() as u32) & 0x03) << 2usize);
    }
    #[doc = "This bit is unused but write-able. Must be left as zero."]
    #[must_use]
    #[inline(always)]
    pub const fn unused(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "This bit is unused but write-able. Must be left as zero."]
    #[inline(always)]
    pub const fn set_unused(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "TRNG Access Mode."]
    #[must_use]
    #[inline(always)]
    pub const fn trng_acc(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "TRNG Access Mode."]
    #[inline(always)]
    pub const fn set_trng_acc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Reset Defaults."]
    #[must_use]
    #[inline(always)]
    pub const fn rst_def(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Reset Defaults."]
    #[inline(always)]
    pub const fn set_rst_def(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Force System Clock."]
    #[must_use]
    #[inline(always)]
    pub const fn for_sclk(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Force System Clock."]
    #[inline(always)]
    pub const fn set_for_sclk(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "Read only: Frequency Count Fail."]
    #[must_use]
    #[inline(always)]
    pub const fn fct_fail(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Read only: Frequency Count Fail."]
    #[inline(always)]
    pub const fn set_fct_fail(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Read only: Frequency Count Valid. Indicates that a valid frequency count may be read from FRQCNT."]
    #[must_use]
    #[inline(always)]
    pub const fn fct_val(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Read only: Frequency Count Valid. Indicates that a valid frequency count may be read from FRQCNT."]
    #[inline(always)]
    pub const fn set_fct_val(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Read only: Entropy Valid."]
    #[must_use]
    #[inline(always)]
    pub const fn ent_val(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Read only: Entropy Valid."]
    #[inline(always)]
    pub const fn set_ent_val(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Read only: Test point inside ring oscillator."]
    #[must_use]
    #[inline(always)]
    pub const fn tst_out(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "Read only: Test point inside ring oscillator."]
    #[inline(always)]
    pub const fn set_tst_out(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "Read: Error status."]
    #[must_use]
    #[inline(always)]
    pub const fn err(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Read: Error status."]
    #[inline(always)]
    pub const fn set_err(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "TRNG_OK_TO_STOP."]
    #[must_use]
    #[inline(always)]
    pub const fn tstop_ok(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "TRNG_OK_TO_STOP."]
    #[inline(always)]
    pub const fn set_tstop_ok(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Programming Mode Select."]
    #[must_use]
    #[inline(always)]
    pub const fn prgm(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Programming Mode Select."]
    #[inline(always)]
    pub const fn set_prgm(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
}
impl Default for Trng0Mctl {
    #[inline(always)]
    fn default() -> Trng0Mctl {
        Trng0Mctl(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Mctl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Mctl")
            .field("samp_mode", &self.samp_mode())
            .field("osc_div", &self.osc_div())
            .field("unused", &self.unused())
            .field("trng_acc", &self.trng_acc())
            .field("rst_def", &self.rst_def())
            .field("for_sclk", &self.for_sclk())
            .field("fct_fail", &self.fct_fail())
            .field("fct_val", &self.fct_val())
            .field("ent_val", &self.ent_val())
            .field("tst_out", &self.tst_out())
            .field("err", &self.err())
            .field("tstop_ok", &self.tstop_ok())
            .field("prgm", &self.prgm())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Mctl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Trng0Mctl {{ samp_mode: {:?}, osc_div: {:?}, unused: {=bool:?}, trng_acc: {=bool:?}, rst_def: {=bool:?}, for_sclk: {=bool:?}, fct_fail: {=bool:?}, fct_val: {=bool:?}, ent_val: {=bool:?}, tst_out: {=bool:?}, err: {=bool:?}, tstop_ok: {=bool:?}, prgm: {=bool:?} }}",
            self.samp_mode(),
            self.osc_div(),
            self.unused(),
            self.trng_acc(),
            self.rst_def(),
            self.for_sclk(),
            self.fct_fail(),
            self.fct_val(),
            self.ent_val(),
            self.tst_out(),
            self.err(),
            self.tstop_ok(),
            self.prgm()
        )
    }
}
#[doc = "TRNG0 Statistical Check Poker Count 1 and 0 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Pkrcnt10(pub u32);
impl Trng0Pkrcnt10 {
    #[doc = "Poker 0h Count."]
    #[must_use]
    #[inline(always)]
    pub const fn pkr_0_ct(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Poker 0h Count."]
    #[inline(always)]
    pub const fn set_pkr_0_ct(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
    #[doc = "Poker 1h Count."]
    #[must_use]
    #[inline(always)]
    pub const fn pkr_1_ct(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0xffff;
        val as u16
    }
    #[doc = "Poker 1h Count."]
    #[inline(always)]
    pub const fn set_pkr_1_ct(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
    }
}
impl Default for Trng0Pkrcnt10 {
    #[inline(always)]
    fn default() -> Trng0Pkrcnt10 {
        Trng0Pkrcnt10(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Pkrcnt10 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Pkrcnt10")
            .field("pkr_0_ct", &self.pkr_0_ct())
            .field("pkr_1_ct", &self.pkr_1_ct())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Pkrcnt10 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Trng0Pkrcnt10 {{ pkr_0_ct: {=u16:?}, pkr_1_ct: {=u16:?} }}",
            self.pkr_0_ct(),
            self.pkr_1_ct()
        )
    }
}
#[doc = "TRNG0 Statistical Check Poker Count 3 and 2 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Pkrcnt32(pub u32);
impl Trng0Pkrcnt32 {
    #[doc = "Poker 2h Count."]
    #[must_use]
    #[inline(always)]
    pub const fn pkr_2_ct(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Poker 2h Count."]
    #[inline(always)]
    pub const fn set_pkr_2_ct(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
    #[doc = "Poker 3h Count."]
    #[must_use]
    #[inline(always)]
    pub const fn pkr_3_ct(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0xffff;
        val as u16
    }
    #[doc = "Poker 3h Count."]
    #[inline(always)]
    pub const fn set_pkr_3_ct(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
    }
}
impl Default for Trng0Pkrcnt32 {
    #[inline(always)]
    fn default() -> Trng0Pkrcnt32 {
        Trng0Pkrcnt32(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Pkrcnt32 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Pkrcnt32")
            .field("pkr_2_ct", &self.pkr_2_ct())
            .field("pkr_3_ct", &self.pkr_3_ct())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Pkrcnt32 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Trng0Pkrcnt32 {{ pkr_2_ct: {=u16:?}, pkr_3_ct: {=u16:?} }}",
            self.pkr_2_ct(),
            self.pkr_3_ct()
        )
    }
}
#[doc = "TRNG0 Statistical Check Poker Count 5 and 4 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Pkrcnt54(pub u32);
impl Trng0Pkrcnt54 {
    #[doc = "Poker 4h Count."]
    #[must_use]
    #[inline(always)]
    pub const fn pkr_4_ct(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Poker 4h Count."]
    #[inline(always)]
    pub const fn set_pkr_4_ct(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
    #[doc = "Poker 5h Count."]
    #[must_use]
    #[inline(always)]
    pub const fn pkr_5_ct(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0xffff;
        val as u16
    }
    #[doc = "Poker 5h Count."]
    #[inline(always)]
    pub const fn set_pkr_5_ct(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
    }
}
impl Default for Trng0Pkrcnt54 {
    #[inline(always)]
    fn default() -> Trng0Pkrcnt54 {
        Trng0Pkrcnt54(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Pkrcnt54 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Pkrcnt54")
            .field("pkr_4_ct", &self.pkr_4_ct())
            .field("pkr_5_ct", &self.pkr_5_ct())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Pkrcnt54 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Trng0Pkrcnt54 {{ pkr_4_ct: {=u16:?}, pkr_5_ct: {=u16:?} }}",
            self.pkr_4_ct(),
            self.pkr_5_ct()
        )
    }
}
#[doc = "TRNG0 Statistical Check Poker Count 7 and 6 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Pkrcnt76(pub u32);
impl Trng0Pkrcnt76 {
    #[doc = "Poker 6h Count."]
    #[must_use]
    #[inline(always)]
    pub const fn pkr_6_ct(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Poker 6h Count."]
    #[inline(always)]
    pub const fn set_pkr_6_ct(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
    #[doc = "Poker 7h Count."]
    #[must_use]
    #[inline(always)]
    pub const fn pkr_7_ct(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0xffff;
        val as u16
    }
    #[doc = "Poker 7h Count."]
    #[inline(always)]
    pub const fn set_pkr_7_ct(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
    }
}
impl Default for Trng0Pkrcnt76 {
    #[inline(always)]
    fn default() -> Trng0Pkrcnt76 {
        Trng0Pkrcnt76(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Pkrcnt76 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Pkrcnt76")
            .field("pkr_6_ct", &self.pkr_6_ct())
            .field("pkr_7_ct", &self.pkr_7_ct())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Pkrcnt76 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Trng0Pkrcnt76 {{ pkr_6_ct: {=u16:?}, pkr_7_ct: {=u16:?} }}",
            self.pkr_6_ct(),
            self.pkr_7_ct()
        )
    }
}
#[doc = "TRNG0 Statistical Check Poker Count 9 and 8 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Pkrcnt98(pub u32);
impl Trng0Pkrcnt98 {
    #[doc = "Poker 8h Count."]
    #[must_use]
    #[inline(always)]
    pub const fn pkr_8_ct(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Poker 8h Count."]
    #[inline(always)]
    pub const fn set_pkr_8_ct(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
    #[doc = "Poker 9h Count."]
    #[must_use]
    #[inline(always)]
    pub const fn pkr_9_ct(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0xffff;
        val as u16
    }
    #[doc = "Poker 9h Count."]
    #[inline(always)]
    pub const fn set_pkr_9_ct(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
    }
}
impl Default for Trng0Pkrcnt98 {
    #[inline(always)]
    fn default() -> Trng0Pkrcnt98 {
        Trng0Pkrcnt98(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Pkrcnt98 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Pkrcnt98")
            .field("pkr_8_ct", &self.pkr_8_ct())
            .field("pkr_9_ct", &self.pkr_9_ct())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Pkrcnt98 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Trng0Pkrcnt98 {{ pkr_8_ct: {=u16:?}, pkr_9_ct: {=u16:?} }}",
            self.pkr_8_ct(),
            self.pkr_9_ct()
        )
    }
}
#[doc = "TRNG0 Statistical Check Poker Count B and A Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Pkrcntba(pub u32);
impl Trng0Pkrcntba {
    #[doc = "Poker Ah Count."]
    #[must_use]
    #[inline(always)]
    pub const fn pkr_a_ct(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Poker Ah Count."]
    #[inline(always)]
    pub const fn set_pkr_a_ct(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
    #[doc = "Poker Bh Count."]
    #[must_use]
    #[inline(always)]
    pub const fn pkr_b_ct(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0xffff;
        val as u16
    }
    #[doc = "Poker Bh Count."]
    #[inline(always)]
    pub const fn set_pkr_b_ct(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
    }
}
impl Default for Trng0Pkrcntba {
    #[inline(always)]
    fn default() -> Trng0Pkrcntba {
        Trng0Pkrcntba(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Pkrcntba {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Pkrcntba")
            .field("pkr_a_ct", &self.pkr_a_ct())
            .field("pkr_b_ct", &self.pkr_b_ct())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Pkrcntba {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Trng0Pkrcntba {{ pkr_a_ct: {=u16:?}, pkr_b_ct: {=u16:?} }}",
            self.pkr_a_ct(),
            self.pkr_b_ct()
        )
    }
}
#[doc = "TRNG0 Statistical Check Poker Count D and C Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Pkrcntdc(pub u32);
impl Trng0Pkrcntdc {
    #[doc = "Poker Ch Count."]
    #[must_use]
    #[inline(always)]
    pub const fn pkr_c_ct(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Poker Ch Count."]
    #[inline(always)]
    pub const fn set_pkr_c_ct(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
    #[doc = "Poker Dh Count."]
    #[must_use]
    #[inline(always)]
    pub const fn pkr_d_ct(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0xffff;
        val as u16
    }
    #[doc = "Poker Dh Count."]
    #[inline(always)]
    pub const fn set_pkr_d_ct(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
    }
}
impl Default for Trng0Pkrcntdc {
    #[inline(always)]
    fn default() -> Trng0Pkrcntdc {
        Trng0Pkrcntdc(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Pkrcntdc {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Pkrcntdc")
            .field("pkr_c_ct", &self.pkr_c_ct())
            .field("pkr_d_ct", &self.pkr_d_ct())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Pkrcntdc {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Trng0Pkrcntdc {{ pkr_c_ct: {=u16:?}, pkr_d_ct: {=u16:?} }}",
            self.pkr_c_ct(),
            self.pkr_d_ct()
        )
    }
}
#[doc = "TRNG0 Statistical Check Poker Count F and E Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Pkrcntfe(pub u32);
impl Trng0Pkrcntfe {
    #[doc = "Poker Eh Count."]
    #[must_use]
    #[inline(always)]
    pub const fn pkr_e_ct(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Poker Eh Count."]
    #[inline(always)]
    pub const fn set_pkr_e_ct(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
    #[doc = "Poker Fh Count."]
    #[must_use]
    #[inline(always)]
    pub const fn pkr_f_ct(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0xffff;
        val as u16
    }
    #[doc = "Poker Fh Count."]
    #[inline(always)]
    pub const fn set_pkr_f_ct(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
    }
}
impl Default for Trng0Pkrcntfe {
    #[inline(always)]
    fn default() -> Trng0Pkrcntfe {
        Trng0Pkrcntfe(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Pkrcntfe {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Pkrcntfe")
            .field("pkr_e_ct", &self.pkr_e_ct())
            .field("pkr_f_ct", &self.pkr_f_ct())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Pkrcntfe {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Trng0Pkrcntfe {{ pkr_e_ct: {=u16:?}, pkr_f_ct: {=u16:?} }}",
            self.pkr_e_ct(),
            self.pkr_f_ct()
        )
    }
}
#[doc = "TRNG0 Poker Maximum Limit Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Pkrmax(pub u32);
impl Trng0Pkrmax {
    #[doc = "Poker Maximum Limit."]
    #[must_use]
    #[inline(always)]
    pub const fn pkr_max(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x00ff_ffff;
        val as u32
    }
    #[doc = "Poker Maximum Limit."]
    #[inline(always)]
    pub const fn set_pkr_max(&mut self, val: u32) {
        self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
    }
}
impl Default for Trng0Pkrmax {
    #[inline(always)]
    fn default() -> Trng0Pkrmax {
        Trng0Pkrmax(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Pkrmax {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Pkrmax")
            .field("pkr_max", &self.pkr_max())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Pkrmax {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Trng0Pkrmax {{ pkr_max: {=u32:?} }}", self.pkr_max())
    }
}
#[doc = "TRNG0 Poker Range Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Pkrrng(pub u32);
impl Trng0Pkrrng {
    #[doc = "Poker Range."]
    #[must_use]
    #[inline(always)]
    pub const fn pkr_rng(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Poker Range."]
    #[inline(always)]
    pub const fn set_pkr_rng(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
}
impl Default for Trng0Pkrrng {
    #[inline(always)]
    fn default() -> Trng0Pkrrng {
        Trng0Pkrrng(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Pkrrng {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Pkrrng")
            .field("pkr_rng", &self.pkr_rng())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Pkrrng {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Trng0Pkrrng {{ pkr_rng: {=u16:?} }}", self.pkr_rng())
    }
}
#[doc = "TRNG0 Poker Square Calculation Result Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Pkrsq(pub u32);
impl Trng0Pkrsq {
    #[doc = "Poker Square Calculation Result."]
    #[must_use]
    #[inline(always)]
    pub const fn pkr_sq(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x00ff_ffff;
        val as u32
    }
    #[doc = "Poker Square Calculation Result."]
    #[inline(always)]
    pub const fn set_pkr_sq(&mut self, val: u32) {
        self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
    }
}
impl Default for Trng0Pkrsq {
    #[inline(always)]
    fn default() -> Trng0Pkrsq {
        Trng0Pkrsq(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Pkrsq {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Pkrsq")
            .field("pkr_sq", &self.pkr_sq())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Pkrsq {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Trng0Pkrsq {{ pkr_sq: {=u32:?} }}", self.pkr_sq())
    }
}
#[doc = "TRNG0 Sparse Bit Limit Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Sblim(pub u32);
impl Trng0Sblim {
    #[doc = "Sparse Bit Limit."]
    #[must_use]
    #[inline(always)]
    pub const fn sb_lim(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x03ff;
        val as u16
    }
    #[doc = "Sparse Bit Limit."]
    #[inline(always)]
    pub const fn set_sb_lim(&mut self, val: u16) {
        self.0 = (self.0 & !(0x03ff << 0usize)) | (((val as u32) & 0x03ff) << 0usize);
    }
}
impl Default for Trng0Sblim {
    #[inline(always)]
    fn default() -> Trng0Sblim {
        Trng0Sblim(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Sblim {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Sblim")
            .field("sb_lim", &self.sb_lim())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Sblim {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Trng0Sblim {{ sb_lim: {=u16:?} }}", self.sb_lim())
    }
}
#[doc = "TRNG0 Statistical Check Monobit Count Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Scmc(pub u32);
impl Trng0Scmc {
    #[doc = "Monobit Count."]
    #[must_use]
    #[inline(always)]
    pub const fn mono_ct(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Monobit Count."]
    #[inline(always)]
    pub const fn set_mono_ct(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
}
impl Default for Trng0Scmc {
    #[inline(always)]
    fn default() -> Trng0Scmc {
        Trng0Scmc(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Scmc {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Scmc")
            .field("mono_ct", &self.mono_ct())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Scmc {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Trng0Scmc {{ mono_ct: {=u16:?} }}", self.mono_ct())
    }
}
#[doc = "TRNG0 Statistical Check Miscellaneous Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Scmisc(pub u32);
impl Trng0Scmisc {
    #[doc = "LONG RUN MAX LIMIT."]
    #[must_use]
    #[inline(always)]
    pub const fn lrun_max(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "LONG RUN MAX LIMIT."]
    #[inline(always)]
    pub const fn set_lrun_max(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "RETRY COUNT."]
    #[must_use]
    #[inline(always)]
    pub const fn rty_ct(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x0f;
        val as u8
    }
    #[doc = "RETRY COUNT."]
    #[inline(always)]
    pub const fn set_rty_ct(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 16usize)) | (((val as u32) & 0x0f) << 16usize);
    }
}
impl Default for Trng0Scmisc {
    #[inline(always)]
    fn default() -> Trng0Scmisc {
        Trng0Scmisc(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Scmisc {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Scmisc")
            .field("lrun_max", &self.lrun_max())
            .field("rty_ct", &self.rty_ct())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Scmisc {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Trng0Scmisc {{ lrun_max: {=u8:?}, rty_ct: {=u8:?} }}",
            self.lrun_max(),
            self.rty_ct()
        )
    }
}
#[doc = "TRNG0 Statistical Check Monobit Limit Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Scml(pub u32);
impl Trng0Scml {
    #[doc = "Monobit Maximum Limit."]
    #[must_use]
    #[inline(always)]
    pub const fn mono_max(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Monobit Maximum Limit."]
    #[inline(always)]
    pub const fn set_mono_max(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
    #[doc = "Monobit Range."]
    #[must_use]
    #[inline(always)]
    pub const fn mono_rng(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0xffff;
        val as u16
    }
    #[doc = "Monobit Range."]
    #[inline(always)]
    pub const fn set_mono_rng(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
    }
}
impl Default for Trng0Scml {
    #[inline(always)]
    fn default() -> Trng0Scml {
        Trng0Scml(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Scml {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Scml")
            .field("mono_max", &self.mono_max())
            .field("mono_rng", &self.mono_rng())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Scml {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Trng0Scml {{ mono_max: {=u16:?}, mono_rng: {=u16:?} }}",
            self.mono_max(),
            self.mono_rng()
        )
    }
}
#[doc = "TRNG0 Statistical Check Run Length 1 Count Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Scr1c(pub u32);
impl Trng0Scr1c {
    #[doc = "Runs of Zero, Length 1 Count."]
    #[must_use]
    #[inline(always)]
    pub const fn r1_0_ct(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x7fff;
        val as u16
    }
    #[doc = "Runs of Zero, Length 1 Count."]
    #[inline(always)]
    pub const fn set_r1_0_ct(&mut self, val: u16) {
        self.0 = (self.0 & !(0x7fff << 0usize)) | (((val as u32) & 0x7fff) << 0usize);
    }
    #[doc = "Runs of One, Length 1 Count."]
    #[must_use]
    #[inline(always)]
    pub const fn r1_1_ct(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0x7fff;
        val as u16
    }
    #[doc = "Runs of One, Length 1 Count."]
    #[inline(always)]
    pub const fn set_r1_1_ct(&mut self, val: u16) {
        self.0 = (self.0 & !(0x7fff << 16usize)) | (((val as u32) & 0x7fff) << 16usize);
    }
}
impl Default for Trng0Scr1c {
    #[inline(always)]
    fn default() -> Trng0Scr1c {
        Trng0Scr1c(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Scr1c {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Scr1c")
            .field("r1_0_ct", &self.r1_0_ct())
            .field("r1_1_ct", &self.r1_1_ct())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Scr1c {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Trng0Scr1c {{ r1_0_ct: {=u16:?}, r1_1_ct: {=u16:?} }}",
            self.r1_0_ct(),
            self.r1_1_ct()
        )
    }
}
#[doc = "TRNG0 Statistical Check Run Length 1 Limit Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Scr1l(pub u32);
impl Trng0Scr1l {
    #[doc = "Run Length 1 Maximum Limit."]
    #[must_use]
    #[inline(always)]
    pub const fn run1_max(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x7fff;
        val as u16
    }
    #[doc = "Run Length 1 Maximum Limit."]
    #[inline(always)]
    pub const fn set_run1_max(&mut self, val: u16) {
        self.0 = (self.0 & !(0x7fff << 0usize)) | (((val as u32) & 0x7fff) << 0usize);
    }
    #[doc = "Run Length 1 Range."]
    #[must_use]
    #[inline(always)]
    pub const fn run1_rng(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0x7fff;
        val as u16
    }
    #[doc = "Run Length 1 Range."]
    #[inline(always)]
    pub const fn set_run1_rng(&mut self, val: u16) {
        self.0 = (self.0 & !(0x7fff << 16usize)) | (((val as u32) & 0x7fff) << 16usize);
    }
}
impl Default for Trng0Scr1l {
    #[inline(always)]
    fn default() -> Trng0Scr1l {
        Trng0Scr1l(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Scr1l {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Scr1l")
            .field("run1_max", &self.run1_max())
            .field("run1_rng", &self.run1_rng())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Scr1l {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Trng0Scr1l {{ run1_max: {=u16:?}, run1_rng: {=u16:?} }}",
            self.run1_max(),
            self.run1_rng()
        )
    }
}
#[doc = "TRNG0 Statistical Check Run Length 2 Count Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Scr2c(pub u32);
impl Trng0Scr2c {
    #[doc = "Runs of Zero, Length 2 Count."]
    #[must_use]
    #[inline(always)]
    pub const fn r2_0_ct(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x3fff;
        val as u16
    }
    #[doc = "Runs of Zero, Length 2 Count."]
    #[inline(always)]
    pub const fn set_r2_0_ct(&mut self, val: u16) {
        self.0 = (self.0 & !(0x3fff << 0usize)) | (((val as u32) & 0x3fff) << 0usize);
    }
    #[doc = "Runs of One, Length 2 Count."]
    #[must_use]
    #[inline(always)]
    pub const fn r2_1_ct(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0x3fff;
        val as u16
    }
    #[doc = "Runs of One, Length 2 Count."]
    #[inline(always)]
    pub const fn set_r2_1_ct(&mut self, val: u16) {
        self.0 = (self.0 & !(0x3fff << 16usize)) | (((val as u32) & 0x3fff) << 16usize);
    }
}
impl Default for Trng0Scr2c {
    #[inline(always)]
    fn default() -> Trng0Scr2c {
        Trng0Scr2c(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Scr2c {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Scr2c")
            .field("r2_0_ct", &self.r2_0_ct())
            .field("r2_1_ct", &self.r2_1_ct())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Scr2c {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Trng0Scr2c {{ r2_0_ct: {=u16:?}, r2_1_ct: {=u16:?} }}",
            self.r2_0_ct(),
            self.r2_1_ct()
        )
    }
}
#[doc = "TRNG0 Statistical Check Run Length 2 Limit Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Scr2l(pub u32);
impl Trng0Scr2l {
    #[doc = "Run Length 2 Maximum Limit."]
    #[must_use]
    #[inline(always)]
    pub const fn run2_max(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x3fff;
        val as u16
    }
    #[doc = "Run Length 2 Maximum Limit."]
    #[inline(always)]
    pub const fn set_run2_max(&mut self, val: u16) {
        self.0 = (self.0 & !(0x3fff << 0usize)) | (((val as u32) & 0x3fff) << 0usize);
    }
    #[doc = "Run Length 2 Range."]
    #[must_use]
    #[inline(always)]
    pub const fn run2_rng(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0x3fff;
        val as u16
    }
    #[doc = "Run Length 2 Range."]
    #[inline(always)]
    pub const fn set_run2_rng(&mut self, val: u16) {
        self.0 = (self.0 & !(0x3fff << 16usize)) | (((val as u32) & 0x3fff) << 16usize);
    }
}
impl Default for Trng0Scr2l {
    #[inline(always)]
    fn default() -> Trng0Scr2l {
        Trng0Scr2l(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Scr2l {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Scr2l")
            .field("run2_max", &self.run2_max())
            .field("run2_rng", &self.run2_rng())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Scr2l {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Trng0Scr2l {{ run2_max: {=u16:?}, run2_rng: {=u16:?} }}",
            self.run2_max(),
            self.run2_rng()
        )
    }
}
#[doc = "TRNG0 Statistical Check Run Length 3 Count Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Scr3c(pub u32);
impl Trng0Scr3c {
    #[doc = "Runs of Zeroes, Length 3 Count."]
    #[must_use]
    #[inline(always)]
    pub const fn r3_0_ct(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x1fff;
        val as u16
    }
    #[doc = "Runs of Zeroes, Length 3 Count."]
    #[inline(always)]
    pub const fn set_r3_0_ct(&mut self, val: u16) {
        self.0 = (self.0 & !(0x1fff << 0usize)) | (((val as u32) & 0x1fff) << 0usize);
    }
    #[doc = "Runs of Ones, Length 3 Count."]
    #[must_use]
    #[inline(always)]
    pub const fn r3_1_ct(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0x1fff;
        val as u16
    }
    #[doc = "Runs of Ones, Length 3 Count."]
    #[inline(always)]
    pub const fn set_r3_1_ct(&mut self, val: u16) {
        self.0 = (self.0 & !(0x1fff << 16usize)) | (((val as u32) & 0x1fff) << 16usize);
    }
}
impl Default for Trng0Scr3c {
    #[inline(always)]
    fn default() -> Trng0Scr3c {
        Trng0Scr3c(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Scr3c {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Scr3c")
            .field("r3_0_ct", &self.r3_0_ct())
            .field("r3_1_ct", &self.r3_1_ct())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Scr3c {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Trng0Scr3c {{ r3_0_ct: {=u16:?}, r3_1_ct: {=u16:?} }}",
            self.r3_0_ct(),
            self.r3_1_ct()
        )
    }
}
#[doc = "TRNG0 Statistical Check Run Length 3 Limit Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Scr3l(pub u32);
impl Trng0Scr3l {
    #[doc = "Run Length 3 Maximum Limit."]
    #[must_use]
    #[inline(always)]
    pub const fn run3_max(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x1fff;
        val as u16
    }
    #[doc = "Run Length 3 Maximum Limit."]
    #[inline(always)]
    pub const fn set_run3_max(&mut self, val: u16) {
        self.0 = (self.0 & !(0x1fff << 0usize)) | (((val as u32) & 0x1fff) << 0usize);
    }
    #[doc = "Run Length 3 Range."]
    #[must_use]
    #[inline(always)]
    pub const fn run3_rng(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0x1fff;
        val as u16
    }
    #[doc = "Run Length 3 Range."]
    #[inline(always)]
    pub const fn set_run3_rng(&mut self, val: u16) {
        self.0 = (self.0 & !(0x1fff << 16usize)) | (((val as u32) & 0x1fff) << 16usize);
    }
}
impl Default for Trng0Scr3l {
    #[inline(always)]
    fn default() -> Trng0Scr3l {
        Trng0Scr3l(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Scr3l {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Scr3l")
            .field("run3_max", &self.run3_max())
            .field("run3_rng", &self.run3_rng())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Scr3l {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Trng0Scr3l {{ run3_max: {=u16:?}, run3_rng: {=u16:?} }}",
            self.run3_max(),
            self.run3_rng()
        )
    }
}
#[doc = "TRNG0 Statistical Check Run Length 4 Count Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Scr4c(pub u32);
impl Trng0Scr4c {
    #[doc = "Runs of Zero, Length 4 Count."]
    #[must_use]
    #[inline(always)]
    pub const fn r4_0_ct(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x0fff;
        val as u16
    }
    #[doc = "Runs of Zero, Length 4 Count."]
    #[inline(always)]
    pub const fn set_r4_0_ct(&mut self, val: u16) {
        self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
    }
    #[doc = "Runs of One, Length 4 Count."]
    #[must_use]
    #[inline(always)]
    pub const fn r4_1_ct(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0x0fff;
        val as u16
    }
    #[doc = "Runs of One, Length 4 Count."]
    #[inline(always)]
    pub const fn set_r4_1_ct(&mut self, val: u16) {
        self.0 = (self.0 & !(0x0fff << 16usize)) | (((val as u32) & 0x0fff) << 16usize);
    }
}
impl Default for Trng0Scr4c {
    #[inline(always)]
    fn default() -> Trng0Scr4c {
        Trng0Scr4c(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Scr4c {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Scr4c")
            .field("r4_0_ct", &self.r4_0_ct())
            .field("r4_1_ct", &self.r4_1_ct())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Scr4c {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Trng0Scr4c {{ r4_0_ct: {=u16:?}, r4_1_ct: {=u16:?} }}",
            self.r4_0_ct(),
            self.r4_1_ct()
        )
    }
}
#[doc = "TRNG0 Statistical Check Run Length 4 Limit Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Scr4l(pub u32);
impl Trng0Scr4l {
    #[doc = "Run Length 4 Maximum Limit."]
    #[must_use]
    #[inline(always)]
    pub const fn run4_max(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x0fff;
        val as u16
    }
    #[doc = "Run Length 4 Maximum Limit."]
    #[inline(always)]
    pub const fn set_run4_max(&mut self, val: u16) {
        self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
    }
    #[doc = "Run Length 4 Range."]
    #[must_use]
    #[inline(always)]
    pub const fn run4_rng(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0x0fff;
        val as u16
    }
    #[doc = "Run Length 4 Range."]
    #[inline(always)]
    pub const fn set_run4_rng(&mut self, val: u16) {
        self.0 = (self.0 & !(0x0fff << 16usize)) | (((val as u32) & 0x0fff) << 16usize);
    }
}
impl Default for Trng0Scr4l {
    #[inline(always)]
    fn default() -> Trng0Scr4l {
        Trng0Scr4l(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Scr4l {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Scr4l")
            .field("run4_max", &self.run4_max())
            .field("run4_rng", &self.run4_rng())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Scr4l {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Trng0Scr4l {{ run4_max: {=u16:?}, run4_rng: {=u16:?} }}",
            self.run4_max(),
            self.run4_rng()
        )
    }
}
#[doc = "TRNG0 Statistical Check Run Length 5 Count Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Scr5c(pub u32);
impl Trng0Scr5c {
    #[doc = "Runs of Zero, Length 5 Count."]
    #[must_use]
    #[inline(always)]
    pub const fn r5_0_ct(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x07ff;
        val as u16
    }
    #[doc = "Runs of Zero, Length 5 Count."]
    #[inline(always)]
    pub const fn set_r5_0_ct(&mut self, val: u16) {
        self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
    }
    #[doc = "Runs of One, Length 5 Count."]
    #[must_use]
    #[inline(always)]
    pub const fn r5_1_ct(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0x07ff;
        val as u16
    }
    #[doc = "Runs of One, Length 5 Count."]
    #[inline(always)]
    pub const fn set_r5_1_ct(&mut self, val: u16) {
        self.0 = (self.0 & !(0x07ff << 16usize)) | (((val as u32) & 0x07ff) << 16usize);
    }
}
impl Default for Trng0Scr5c {
    #[inline(always)]
    fn default() -> Trng0Scr5c {
        Trng0Scr5c(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Scr5c {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Scr5c")
            .field("r5_0_ct", &self.r5_0_ct())
            .field("r5_1_ct", &self.r5_1_ct())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Scr5c {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Trng0Scr5c {{ r5_0_ct: {=u16:?}, r5_1_ct: {=u16:?} }}",
            self.r5_0_ct(),
            self.r5_1_ct()
        )
    }
}
#[doc = "TRNG0 Statistical Check Run Length 5 Limit Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Scr5l(pub u32);
impl Trng0Scr5l {
    #[doc = "Run Length 5 Maximum Limit."]
    #[must_use]
    #[inline(always)]
    pub const fn run5_max(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x07ff;
        val as u16
    }
    #[doc = "Run Length 5 Maximum Limit."]
    #[inline(always)]
    pub const fn set_run5_max(&mut self, val: u16) {
        self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
    }
    #[doc = "Run Length 5 Range."]
    #[must_use]
    #[inline(always)]
    pub const fn run5_rng(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0x07ff;
        val as u16
    }
    #[doc = "Run Length 5 Range."]
    #[inline(always)]
    pub const fn set_run5_rng(&mut self, val: u16) {
        self.0 = (self.0 & !(0x07ff << 16usize)) | (((val as u32) & 0x07ff) << 16usize);
    }
}
impl Default for Trng0Scr5l {
    #[inline(always)]
    fn default() -> Trng0Scr5l {
        Trng0Scr5l(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Scr5l {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Scr5l")
            .field("run5_max", &self.run5_max())
            .field("run5_rng", &self.run5_rng())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Scr5l {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Trng0Scr5l {{ run5_max: {=u16:?}, run5_rng: {=u16:?} }}",
            self.run5_max(),
            self.run5_rng()
        )
    }
}
#[doc = "TRNG0 Statistical Check Run Length 6+ Count Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Scr6pc(pub u32);
impl Trng0Scr6pc {
    #[doc = "Runs of Zero, Length 6+ Count."]
    #[must_use]
    #[inline(always)]
    pub const fn r6p_0_ct(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x07ff;
        val as u16
    }
    #[doc = "Runs of Zero, Length 6+ Count."]
    #[inline(always)]
    pub const fn set_r6p_0_ct(&mut self, val: u16) {
        self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
    }
    #[doc = "Runs of One, Length 6+ Count."]
    #[must_use]
    #[inline(always)]
    pub const fn r6p_1_ct(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0x07ff;
        val as u16
    }
    #[doc = "Runs of One, Length 6+ Count."]
    #[inline(always)]
    pub const fn set_r6p_1_ct(&mut self, val: u16) {
        self.0 = (self.0 & !(0x07ff << 16usize)) | (((val as u32) & 0x07ff) << 16usize);
    }
}
impl Default for Trng0Scr6pc {
    #[inline(always)]
    fn default() -> Trng0Scr6pc {
        Trng0Scr6pc(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Scr6pc {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Scr6pc")
            .field("r6p_0_ct", &self.r6p_0_ct())
            .field("r6p_1_ct", &self.r6p_1_ct())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Scr6pc {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Trng0Scr6pc {{ r6p_0_ct: {=u16:?}, r6p_1_ct: {=u16:?} }}",
            self.r6p_0_ct(),
            self.r6p_1_ct()
        )
    }
}
#[doc = "TRNG0 Statistical Check Run Length 6+ Limit Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Scr6pl(pub u32);
impl Trng0Scr6pl {
    #[doc = "Run Length 6+ Maximum Limit."]
    #[must_use]
    #[inline(always)]
    pub const fn run6p_max(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x07ff;
        val as u16
    }
    #[doc = "Run Length 6+ Maximum Limit."]
    #[inline(always)]
    pub const fn set_run6p_max(&mut self, val: u16) {
        self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
    }
    #[doc = "Run Length 6+ Range."]
    #[must_use]
    #[inline(always)]
    pub const fn run6p_rng(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0x07ff;
        val as u16
    }
    #[doc = "Run Length 6+ Range."]
    #[inline(always)]
    pub const fn set_run6p_rng(&mut self, val: u16) {
        self.0 = (self.0 & !(0x07ff << 16usize)) | (((val as u32) & 0x07ff) << 16usize);
    }
}
impl Default for Trng0Scr6pl {
    #[inline(always)]
    fn default() -> Trng0Scr6pl {
        Trng0Scr6pl(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Scr6pl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Scr6pl")
            .field("run6p_max", &self.run6p_max())
            .field("run6p_rng", &self.run6p_rng())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Scr6pl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Trng0Scr6pl {{ run6p_max: {=u16:?}, run6p_rng: {=u16:?} }}",
            self.run6p_max(),
            self.run6p_rng()
        )
    }
}
#[doc = "TRNG0 Seed Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Sdctl(pub u32);
impl Trng0Sdctl {
    #[doc = "Sample Size."]
    #[must_use]
    #[inline(always)]
    pub const fn samp_size(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Sample Size."]
    #[inline(always)]
    pub const fn set_samp_size(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
    #[doc = "Entropy Delay."]
    #[must_use]
    #[inline(always)]
    pub const fn ent_dly(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0xffff;
        val as u16
    }
    #[doc = "Entropy Delay."]
    #[inline(always)]
    pub const fn set_ent_dly(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
    }
}
impl Default for Trng0Sdctl {
    #[inline(always)]
    fn default() -> Trng0Sdctl {
        Trng0Sdctl(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Sdctl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Sdctl")
            .field("samp_size", &self.samp_size())
            .field("ent_dly", &self.ent_dly())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Sdctl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Trng0Sdctl {{ samp_size: {=u16:?}, ent_dly: {=u16:?} }}",
            self.samp_size(),
            self.ent_dly()
        )
    }
}
#[doc = "TRNG0 Security Configuration Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0SecCfg(pub u32);
impl Trng0SecCfg {
    #[doc = "Reserved. DRNG specific, not applicable to this version."]
    #[must_use]
    #[inline(always)]
    pub const fn sh0(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Reserved. DRNG specific, not applicable to this version."]
    #[inline(always)]
    pub const fn set_sh0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "If set the TRNG registers cannot be programmed."]
    #[must_use]
    #[inline(always)]
    pub const fn no_prgm(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "If set the TRNG registers cannot be programmed."]
    #[inline(always)]
    pub const fn set_no_prgm(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Reserved. DRNG-specific, not applicable to this version."]
    #[must_use]
    #[inline(always)]
    pub const fn sk_val(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Reserved. DRNG-specific, not applicable to this version."]
    #[inline(always)]
    pub const fn set_sk_val(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
}
impl Default for Trng0SecCfg {
    #[inline(always)]
    fn default() -> Trng0SecCfg {
        Trng0SecCfg(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0SecCfg {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0SecCfg")
            .field("sh0", &self.sh0())
            .field("no_prgm", &self.no_prgm())
            .field("sk_val", &self.sk_val())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0SecCfg {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Trng0SecCfg {{ sh0: {=bool:?}, no_prgm: {=bool:?}, sk_val: {=bool:?} }}",
            self.sh0(),
            self.no_prgm(),
            self.sk_val()
        )
    }
}
#[doc = "TRNG0 Status Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Status(pub u32);
impl Trng0Status {
    #[doc = "Test Fail, 1-Bit Run, Sampling 0s. If TF1BR0=1, the 1-Bit Run, Sampling 0s Test has failed."]
    #[must_use]
    #[inline(always)]
    pub const fn tf1br0(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Test Fail, 1-Bit Run, Sampling 0s. If TF1BR0=1, the 1-Bit Run, Sampling 0s Test has failed."]
    #[inline(always)]
    pub const fn set_tf1br0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Test Fail, 1-Bit Run, Sampling 1s. If TF1BR1=1, the 1-Bit Run, Sampling 1s Test has failed."]
    #[must_use]
    #[inline(always)]
    pub const fn tf1br1(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Test Fail, 1-Bit Run, Sampling 1s. If TF1BR1=1, the 1-Bit Run, Sampling 1s Test has failed."]
    #[inline(always)]
    pub const fn set_tf1br1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Test Fail, 2-Bit Run, Sampling 0s. If TF2BR0=1, the 2-Bit Run, Sampling 0s Test has failed."]
    #[must_use]
    #[inline(always)]
    pub const fn tf2br0(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Test Fail, 2-Bit Run, Sampling 0s. If TF2BR0=1, the 2-Bit Run, Sampling 0s Test has failed."]
    #[inline(always)]
    pub const fn set_tf2br0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Test Fail, 2-Bit Run, Sampling 1s. If TF2BR1=1, the 2-Bit Run, Sampling 1s Test has failed."]
    #[must_use]
    #[inline(always)]
    pub const fn tf2br1(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Test Fail, 2-Bit Run, Sampling 1s. If TF2BR1=1, the 2-Bit Run, Sampling 1s Test has failed."]
    #[inline(always)]
    pub const fn set_tf2br1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Test Fail, 3-Bit Run, Sampling 0s. If TF3BR0=1, the 3-Bit Run, Sampling 0s Test has failed."]
    #[must_use]
    #[inline(always)]
    pub const fn tf3br0(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Test Fail, 3-Bit Run, Sampling 0s. If TF3BR0=1, the 3-Bit Run, Sampling 0s Test has failed."]
    #[inline(always)]
    pub const fn set_tf3br0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Test Fail, 3-Bit Run, Sampling 1s. If TF3BR1=1, the 3-Bit Run, Sampling 1s Test has failed."]
    #[must_use]
    #[inline(always)]
    pub const fn tf3br1(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Test Fail, 3-Bit Run, Sampling 1s. If TF3BR1=1, the 3-Bit Run, Sampling 1s Test has failed."]
    #[inline(always)]
    pub const fn set_tf3br1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Test Fail, 4-Bit Run, Sampling 0s. If TF4BR0=1, the 4-Bit Run, Sampling 0s Test has failed."]
    #[must_use]
    #[inline(always)]
    pub const fn tf4br0(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Test Fail, 4-Bit Run, Sampling 0s. If TF4BR0=1, the 4-Bit Run, Sampling 0s Test has failed."]
    #[inline(always)]
    pub const fn set_tf4br0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Test Fail, 4-Bit Run, Sampling 1s. If TF4BR1=1, the 4-Bit Run, Sampling 1s Test has failed."]
    #[must_use]
    #[inline(always)]
    pub const fn tf4br1(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Test Fail, 4-Bit Run, Sampling 1s. If TF4BR1=1, the 4-Bit Run, Sampling 1s Test has failed."]
    #[inline(always)]
    pub const fn set_tf4br1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "Test Fail, 5-Bit Run, Sampling 0s. If TF5BR0=1, the 5-Bit Run, Sampling 0s Test has failed."]
    #[must_use]
    #[inline(always)]
    pub const fn tf5br0(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Test Fail, 5-Bit Run, Sampling 0s. If TF5BR0=1, the 5-Bit Run, Sampling 0s Test has failed."]
    #[inline(always)]
    pub const fn set_tf5br0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Test Fail, 5-Bit Run, Sampling 1s. If TF5BR1=1, the 5-Bit Run, Sampling 1s Test has failed."]
    #[must_use]
    #[inline(always)]
    pub const fn tf5br1(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Test Fail, 5-Bit Run, Sampling 1s. If TF5BR1=1, the 5-Bit Run, Sampling 1s Test has failed."]
    #[inline(always)]
    pub const fn set_tf5br1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Test Fail, 6 Plus Bit Run, Sampling 0s."]
    #[must_use]
    #[inline(always)]
    pub const fn tf6pbr0(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Test Fail, 6 Plus Bit Run, Sampling 0s."]
    #[inline(always)]
    pub const fn set_tf6pbr0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Test Fail, 6 Plus Bit Run, Sampling 1s."]
    #[must_use]
    #[inline(always)]
    pub const fn tf6pbr1(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "Test Fail, 6 Plus Bit Run, Sampling 1s."]
    #[inline(always)]
    pub const fn set_tf6pbr1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "Test Fail, Sparse Bit. If TFSB=1, the Sparse Bit Test has failed."]
    #[must_use]
    #[inline(always)]
    pub const fn tfsb(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Test Fail, Sparse Bit. If TFSB=1, the Sparse Bit Test has failed."]
    #[inline(always)]
    pub const fn set_tfsb(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Test Fail, Long Run. If TFLR=1, the Long Run Test has failed."]
    #[must_use]
    #[inline(always)]
    pub const fn tflr(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Test Fail, Long Run. If TFLR=1, the Long Run Test has failed."]
    #[inline(always)]
    pub const fn set_tflr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Test Fail, Poker. If TFP=1, the Poker Test has failed."]
    #[must_use]
    #[inline(always)]
    pub const fn tfp(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Test Fail, Poker. If TFP=1, the Poker Test has failed."]
    #[inline(always)]
    pub const fn set_tfp(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Test Fail, Mono Bit. If TFMB=1, the Mono Bit Test has failed."]
    #[must_use]
    #[inline(always)]
    pub const fn tfmb(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Test Fail, Mono Bit. If TFMB=1, the Mono Bit Test has failed."]
    #[inline(always)]
    pub const fn set_tfmb(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "RETRY COUNT."]
    #[must_use]
    #[inline(always)]
    pub const fn retry_ct(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x0f;
        val as u8
    }
    #[doc = "RETRY COUNT."]
    #[inline(always)]
    pub const fn set_retry_ct(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 16usize)) | (((val as u32) & 0x0f) << 16usize);
    }
}
impl Default for Trng0Status {
    #[inline(always)]
    fn default() -> Trng0Status {
        Trng0Status(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Status {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Status")
            .field("tf1br0", &self.tf1br0())
            .field("tf1br1", &self.tf1br1())
            .field("tf2br0", &self.tf2br0())
            .field("tf2br1", &self.tf2br1())
            .field("tf3br0", &self.tf3br0())
            .field("tf3br1", &self.tf3br1())
            .field("tf4br0", &self.tf4br0())
            .field("tf4br1", &self.tf4br1())
            .field("tf5br0", &self.tf5br0())
            .field("tf5br1", &self.tf5br1())
            .field("tf6pbr0", &self.tf6pbr0())
            .field("tf6pbr1", &self.tf6pbr1())
            .field("tfsb", &self.tfsb())
            .field("tflr", &self.tflr())
            .field("tfp", &self.tfp())
            .field("tfmb", &self.tfmb())
            .field("retry_ct", &self.retry_ct())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Status {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Trng0Status {{ tf1br0: {=bool:?}, tf1br1: {=bool:?}, tf2br0: {=bool:?}, tf2br1: {=bool:?}, tf3br0: {=bool:?}, tf3br1: {=bool:?}, tf4br0: {=bool:?}, tf4br1: {=bool:?}, tf5br0: {=bool:?}, tf5br1: {=bool:?}, tf6pbr0: {=bool:?}, tf6pbr1: {=bool:?}, tfsb: {=bool:?}, tflr: {=bool:?}, tfp: {=bool:?}, tfmb: {=bool:?}, retry_ct: {=u8:?} }}",
            self.tf1br0(),
            self.tf1br1(),
            self.tf2br0(),
            self.tf2br1(),
            self.tf3br0(),
            self.tf3br1(),
            self.tf4br0(),
            self.tf4br1(),
            self.tf5br0(),
            self.tf5br1(),
            self.tf6pbr0(),
            self.tf6pbr1(),
            self.tfsb(),
            self.tflr(),
            self.tfp(),
            self.tfmb(),
            self.retry_ct()
        )
    }
}
#[doc = "TRNG0 Total Samples Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Totsam(pub u32);
impl Trng0Totsam {
    #[doc = "Total Samples."]
    #[must_use]
    #[inline(always)]
    pub const fn tot_sam(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x000f_ffff;
        val as u32
    }
    #[doc = "Total Samples."]
    #[inline(always)]
    pub const fn set_tot_sam(&mut self, val: u32) {
        self.0 = (self.0 & !(0x000f_ffff << 0usize)) | (((val as u32) & 0x000f_ffff) << 0usize);
    }
}
impl Default for Trng0Totsam {
    #[inline(always)]
    fn default() -> Trng0Totsam {
        Trng0Totsam(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Totsam {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Totsam")
            .field("tot_sam", &self.tot_sam())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Totsam {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Trng0Totsam {{ tot_sam: {=u32:?} }}", self.tot_sam())
    }
}
#[doc = "TRNG0 Version ID Register (MS)."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Vid1(pub u32);
impl Trng0Vid1 {
    #[doc = "Shows the Freescale IP's Minor revision of the TRNG."]
    #[must_use]
    #[inline(always)]
    pub const fn trng0_min_rev(&self) -> super::vals::Trng0MinRev {
        let val = (self.0 >> 0usize) & 0xff;
        super::vals::Trng0MinRev::from_bits(val as u8)
    }
    #[doc = "Shows the Freescale IP's Minor revision of the TRNG."]
    #[inline(always)]
    pub const fn set_trng0_min_rev(&mut self, val: super::vals::Trng0MinRev) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val.to_bits() as u32) & 0xff) << 0usize);
    }
    #[doc = "Shows the Freescale IP's Major revision of the TRNG."]
    #[must_use]
    #[inline(always)]
    pub const fn trng0_maj_rev(&self) -> super::vals::Trng0MajRev {
        let val = (self.0 >> 8usize) & 0xff;
        super::vals::Trng0MajRev::from_bits(val as u8)
    }
    #[doc = "Shows the Freescale IP's Major revision of the TRNG."]
    #[inline(always)]
    pub const fn set_trng0_maj_rev(&mut self, val: super::vals::Trng0MajRev) {
        self.0 = (self.0 & !(0xff << 8usize)) | (((val.to_bits() as u32) & 0xff) << 8usize);
    }
    #[doc = "Shows the Freescale IP ID."]
    #[must_use]
    #[inline(always)]
    pub const fn trng0_ip_id(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0xffff;
        val as u16
    }
    #[doc = "Shows the Freescale IP ID."]
    #[inline(always)]
    pub const fn set_trng0_ip_id(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
    }
}
impl Default for Trng0Vid1 {
    #[inline(always)]
    fn default() -> Trng0Vid1 {
        Trng0Vid1(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Vid1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Vid1")
            .field("trng0_min_rev", &self.trng0_min_rev())
            .field("trng0_maj_rev", &self.trng0_maj_rev())
            .field("trng0_ip_id", &self.trng0_ip_id())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Vid1 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Trng0Vid1 {{ trng0_min_rev: {:?}, trng0_maj_rev: {:?}, trng0_ip_id: {=u16:?} }}",
            self.trng0_min_rev(),
            self.trng0_maj_rev(),
            self.trng0_ip_id()
        )
    }
}
#[doc = "TRNG0 Version ID Register (LS)."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng0Vid2(pub u32);
impl Trng0Vid2 {
    #[doc = "Shows the Freescale IP's Configuaration options for the TRNG."]
    #[must_use]
    #[inline(always)]
    pub const fn trng0_config_opt(&self) -> super::vals::Trng0ConfigOpt {
        let val = (self.0 >> 0usize) & 0xff;
        super::vals::Trng0ConfigOpt::from_bits(val as u8)
    }
    #[doc = "Shows the Freescale IP's Configuaration options for the TRNG."]
    #[inline(always)]
    pub const fn set_trng0_config_opt(&mut self, val: super::vals::Trng0ConfigOpt) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val.to_bits() as u32) & 0xff) << 0usize);
    }
    #[doc = "Shows the Freescale IP's ECO revision of the TRNG."]
    #[must_use]
    #[inline(always)]
    pub const fn trng0_eco_rev(&self) -> super::vals::Trng0EcoRev {
        let val = (self.0 >> 8usize) & 0xff;
        super::vals::Trng0EcoRev::from_bits(val as u8)
    }
    #[doc = "Shows the Freescale IP's ECO revision of the TRNG."]
    #[inline(always)]
    pub const fn set_trng0_eco_rev(&mut self, val: super::vals::Trng0EcoRev) {
        self.0 = (self.0 & !(0xff << 8usize)) | (((val.to_bits() as u32) & 0xff) << 8usize);
    }
    #[doc = "Shows the Freescale integration options for the TRNG."]
    #[must_use]
    #[inline(always)]
    pub const fn trng0_intg_opt(&self) -> super::vals::Trng0IntgOpt {
        let val = (self.0 >> 16usize) & 0xff;
        super::vals::Trng0IntgOpt::from_bits(val as u8)
    }
    #[doc = "Shows the Freescale integration options for the TRNG."]
    #[inline(always)]
    pub const fn set_trng0_intg_opt(&mut self, val: super::vals::Trng0IntgOpt) {
        self.0 = (self.0 & !(0xff << 16usize)) | (((val.to_bits() as u32) & 0xff) << 16usize);
    }
    #[doc = "Shows the Freescale compile options for the TRNG."]
    #[must_use]
    #[inline(always)]
    pub const fn trng0_era(&self) -> super::vals::Trng0Era {
        let val = (self.0 >> 24usize) & 0xff;
        super::vals::Trng0Era::from_bits(val as u8)
    }
    #[doc = "Shows the Freescale compile options for the TRNG."]
    #[inline(always)]
    pub const fn set_trng0_era(&mut self, val: super::vals::Trng0Era) {
        self.0 = (self.0 & !(0xff << 24usize)) | (((val.to_bits() as u32) & 0xff) << 24usize);
    }
}
impl Default for Trng0Vid2 {
    #[inline(always)]
    fn default() -> Trng0Vid2 {
        Trng0Vid2(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trng0Vid2 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trng0Vid2")
            .field("trng0_config_opt", &self.trng0_config_opt())
            .field("trng0_eco_rev", &self.trng0_eco_rev())
            .field("trng0_intg_opt", &self.trng0_intg_opt())
            .field("trng0_era", &self.trng0_era())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trng0Vid2 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Trng0Vid2 {{ trng0_config_opt: {:?}, trng0_eco_rev: {:?}, trng0_intg_opt: {:?}, trng0_era: {:?} }}",
            self.trng0_config_opt(),
            self.trng0_eco_rev(),
            self.trng0_intg_opt(),
            self.trng0_era()
        )
    }
}
