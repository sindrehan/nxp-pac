#[doc = "Channel n Control Status Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ChCsr(pub u32);
impl ChCsr {
    #[doc = "Software Reset."]
    #[must_use]
    #[inline(always)]
    pub const fn rst(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Software Reset."]
    #[inline(always)]
    pub const fn set_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Logic AND."]
    #[must_use]
    #[inline(always)]
    pub const fn and(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Logic AND."]
    #[inline(always)]
    pub const fn set_and(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Channel Input Number."]
    #[must_use]
    #[inline(always)]
    pub const fn irqn(&self) -> super::vals::Irqn {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Irqn::from_bits(val as u8)
    }
    #[doc = "Channel Input Number."]
    #[inline(always)]
    pub const fn set_irqn(&mut self, val: super::vals::Irqn) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Channel Instance Number."]
    #[must_use]
    #[inline(always)]
    pub const fn chin(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0x0f;
        val as u8
    }
    #[doc = "Channel Instance Number."]
    #[inline(always)]
    pub const fn set_chin(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
    }
    #[doc = "Channel Interrupt Request Pending."]
    #[must_use]
    #[inline(always)]
    pub const fn irqp(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Channel Interrupt Request Pending."]
    #[inline(always)]
    pub const fn set_irqp(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for ChCsr {
    #[inline(always)]
    fn default() -> ChCsr {
        ChCsr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for ChCsr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("ChCsr")
            .field("rst", &self.rst())
            .field("and", &self.and())
            .field("irqn", &self.irqn())
            .field("chin", &self.chin())
            .field("irqp", &self.irqp())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for ChCsr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "ChCsr {{ rst: {=bool:?}, and: {=bool:?}, irqn: {:?}, chin: {=u8:?}, irqp: {=bool:?} }}",
            self.rst(),
            self.and(),
            self.irqn(),
            self.chin(),
            self.irqp()
        )
    }
}
#[doc = "Channel n Interrupt Enable Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ChIer310(pub u32);
impl ChIer310 {
    #[doc = "Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn inte(&self) -> super::vals::Inte {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        super::vals::Inte::from_bits(val as u32)
    }
    #[doc = "Interrupt Enable."]
    #[inline(always)]
    pub const fn set_inte(&mut self, val: super::vals::Inte) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize))
            | (((val.to_bits() as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for ChIer310 {
    #[inline(always)]
    fn default() -> ChIer310 {
        ChIer310(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for ChIer310 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("ChIer310")
            .field("inte", &self.inte())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for ChIer310 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "ChIer310 {{ inte: {:?} }}", self.inte())
    }
}
#[doc = "Channel n Interrupt Pending Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ChIpr310(pub u32);
impl ChIpr310 {
    #[doc = "Interrupt Pending."]
    #[must_use]
    #[inline(always)]
    pub const fn intp(&self) -> super::vals::Intp {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        super::vals::Intp::from_bits(val as u32)
    }
    #[doc = "Interrupt Pending."]
    #[inline(always)]
    pub const fn set_intp(&mut self, val: super::vals::Intp) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize))
            | (((val.to_bits() as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for ChIpr310 {
    #[inline(always)]
    fn default() -> ChIpr310 {
        ChIpr310(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for ChIpr310 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("ChIpr310")
            .field("intp", &self.intp())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for ChIpr310 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "ChIpr310 {{ intp: {:?} }}", self.intp())
    }
}
#[doc = "Channel n Vector Number Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ChVec(pub u32);
impl ChVec {
    #[doc = "Vector Number."]
    #[must_use]
    #[inline(always)]
    pub const fn vecn(&self) -> u16 {
        let val = (self.0 >> 2usize) & 0x0fff;
        val as u16
    }
    #[doc = "Vector Number."]
    #[inline(always)]
    pub const fn set_vecn(&mut self, val: u16) {
        self.0 = (self.0 & !(0x0fff << 2usize)) | (((val as u32) & 0x0fff) << 2usize);
    }
}
impl Default for ChVec {
    #[inline(always)]
    fn default() -> ChVec {
        ChVec(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for ChVec {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("ChVec").field("vecn", &self.vecn()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for ChVec {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "ChVec {{ vecn: {=u16:?} }}", self.vecn())
    }
}
