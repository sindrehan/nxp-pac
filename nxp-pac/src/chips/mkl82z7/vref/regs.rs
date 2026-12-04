#[doc = "VREF Status and Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sc(pub u8);
impl Sc {
    #[doc = "Buffer Mode selection."]
    #[must_use]
    #[inline(always)]
    pub const fn mode_lv(&self) -> super::vals::ModeLv {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::ModeLv::from_bits(val as u8)
    }
    #[doc = "Buffer Mode selection."]
    #[inline(always)]
    pub const fn set_mode_lv(&mut self, val: super::vals::ModeLv) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u8) & 0x03) << 0usize);
    }
    #[doc = "Internal Voltage Reference stable."]
    #[must_use]
    #[inline(always)]
    pub const fn vrefst(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Internal Voltage Reference stable."]
    #[inline(always)]
    pub const fn set_vrefst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u8) & 0x01) << 2usize);
    }
    #[doc = "Second order curvature compensation enable."]
    #[must_use]
    #[inline(always)]
    pub const fn icompen(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Second order curvature compensation enable."]
    #[inline(always)]
    pub const fn set_icompen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "Regulator enable."]
    #[must_use]
    #[inline(always)]
    pub const fn regen(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Regulator enable."]
    #[inline(always)]
    pub const fn set_regen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
    #[doc = "Internal Voltage Reference enable."]
    #[must_use]
    #[inline(always)]
    pub const fn vrefen(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Internal Voltage Reference enable."]
    #[inline(always)]
    pub const fn set_vrefen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for Sc {
    #[inline(always)]
    fn default() -> Sc {
        Sc(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Sc {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sc")
            .field("mode_lv", &self.mode_lv())
            .field("vrefst", &self.vrefst())
            .field("icompen", &self.icompen())
            .field("regen", &self.regen())
            .field("vrefen", &self.vrefen())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sc {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Sc {{ mode_lv: {:?}, vrefst: {=bool:?}, icompen: {=bool:?}, regen: {=bool:?}, vrefen: {=bool:?} }}",
            self.mode_lv(),
            self.vrefst(),
            self.icompen(),
            self.regen(),
            self.vrefen()
        )
    }
}
#[doc = "VREF Trim Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trm(pub u8);
impl Trm {
    #[doc = "Trim bits."]
    #[must_use]
    #[inline(always)]
    pub const fn trim(&self) -> super::vals::Trim {
        let val = (self.0 >> 0usize) & 0x3f;
        super::vals::Trim::from_bits(val as u8)
    }
    #[doc = "Trim bits."]
    #[inline(always)]
    pub const fn set_trim(&mut self, val: super::vals::Trim) {
        self.0 = (self.0 & !(0x3f << 0usize)) | (((val.to_bits() as u8) & 0x3f) << 0usize);
    }
    #[doc = "Chop oscillator enable. When set, internal chopping operation is enabled and the internal analog offset will be minimized."]
    #[must_use]
    #[inline(always)]
    pub const fn chopen(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Chop oscillator enable. When set, internal chopping operation is enabled and the internal analog offset will be minimized."]
    #[inline(always)]
    pub const fn set_chopen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
}
impl Default for Trm {
    #[inline(always)]
    fn default() -> Trm {
        Trm(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Trm {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Trm")
            .field("trim", &self.trim())
            .field("chopen", &self.chopen())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Trm {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Trm {{ trim: {:?}, chopen: {=bool:?} }}",
            self.trim(),
            self.chopen()
        )
    }
}
