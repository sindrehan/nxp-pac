#[doc = "Low Power Timer Compare Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cmr(pub u32);
impl Cmr {
    #[doc = "Compare Value."]
    #[must_use]
    #[inline(always)]
    pub const fn compare(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Compare Value."]
    #[inline(always)]
    pub const fn set_compare(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
}
impl Default for Cmr {
    #[inline(always)]
    fn default() -> Cmr {
        Cmr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Cmr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Cmr")
            .field("compare", &self.compare())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Cmr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Cmr {{ compare: {=u16:?} }}", self.compare())
    }
}
#[doc = "Low Power Timer Counter Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cnr(pub u32);
impl Cnr {
    #[doc = "Counter Value."]
    #[must_use]
    #[inline(always)]
    pub const fn counter(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Counter Value."]
    #[inline(always)]
    pub const fn set_counter(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
}
impl Default for Cnr {
    #[inline(always)]
    fn default() -> Cnr {
        Cnr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Cnr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Cnr")
            .field("counter", &self.counter())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Cnr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Cnr {{ counter: {=u16:?} }}", self.counter())
    }
}
#[doc = "Low Power Timer Control Status Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Csr(pub u32);
impl Csr {
    #[doc = "Timer Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn ten(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Timer Enable."]
    #[inline(always)]
    pub const fn set_ten(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Timer Mode Select."]
    #[must_use]
    #[inline(always)]
    pub const fn tms(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Timer Mode Select."]
    #[inline(always)]
    pub const fn set_tms(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Timer Free-Running Counter."]
    #[must_use]
    #[inline(always)]
    pub const fn tfc(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Timer Free-Running Counter."]
    #[inline(always)]
    pub const fn set_tfc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Timer Pin Polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn tpp(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Timer Pin Polarity."]
    #[inline(always)]
    pub const fn set_tpp(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Timer Pin Select."]
    #[must_use]
    #[inline(always)]
    pub const fn tps(&self) -> super::vals::Tps {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Tps::from_bits(val as u8)
    }
    #[doc = "Timer Pin Select."]
    #[inline(always)]
    pub const fn set_tps(&mut self, val: super::vals::Tps) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Timer Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn tie(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Timer Interrupt Enable."]
    #[inline(always)]
    pub const fn set_tie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Timer Compare Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn tcf(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Timer Compare Flag."]
    #[inline(always)]
    pub const fn set_tcf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
}
impl Default for Csr {
    #[inline(always)]
    fn default() -> Csr {
        Csr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Csr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Csr")
            .field("ten", &self.ten())
            .field("tms", &self.tms())
            .field("tfc", &self.tfc())
            .field("tpp", &self.tpp())
            .field("tps", &self.tps())
            .field("tie", &self.tie())
            .field("tcf", &self.tcf())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Csr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Csr {{ ten: {=bool:?}, tms: {=bool:?}, tfc: {=bool:?}, tpp: {=bool:?}, tps: {:?}, tie: {=bool:?}, tcf: {=bool:?} }}",
            self.ten(),
            self.tms(),
            self.tfc(),
            self.tpp(),
            self.tps(),
            self.tie(),
            self.tcf()
        )
    }
}
#[doc = "Low Power Timer Prescale Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Psr(pub u32);
impl Psr {
    #[doc = "Prescaler Clock Select."]
    #[must_use]
    #[inline(always)]
    pub const fn pcs(&self) -> super::vals::Pcs {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::Pcs::from_bits(val as u8)
    }
    #[doc = "Prescaler Clock Select."]
    #[inline(always)]
    pub const fn set_pcs(&mut self, val: super::vals::Pcs) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
    #[doc = "Prescaler Bypass."]
    #[must_use]
    #[inline(always)]
    pub const fn pbyp(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Prescaler Bypass."]
    #[inline(always)]
    pub const fn set_pbyp(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Prescale Value."]
    #[must_use]
    #[inline(always)]
    pub const fn prescale(&self) -> super::vals::Prescale {
        let val = (self.0 >> 3usize) & 0x0f;
        super::vals::Prescale::from_bits(val as u8)
    }
    #[doc = "Prescale Value."]
    #[inline(always)]
    pub const fn set_prescale(&mut self, val: super::vals::Prescale) {
        self.0 = (self.0 & !(0x0f << 3usize)) | (((val.to_bits() as u32) & 0x0f) << 3usize);
    }
}
impl Default for Psr {
    #[inline(always)]
    fn default() -> Psr {
        Psr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Psr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Psr")
            .field("pcs", &self.pcs())
            .field("pbyp", &self.pbyp())
            .field("prescale", &self.prescale())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Psr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Psr {{ pcs: {:?}, pbyp: {=bool:?}, prescale: {:?} }}",
            self.pcs(),
            self.pbyp(),
            self.prescale()
        )
    }
}
