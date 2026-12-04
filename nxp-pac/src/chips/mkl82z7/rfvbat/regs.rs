#[doc = "VBAT register file register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Reg(pub u32);
impl Reg {
    #[doc = "Low lower byte."]
    #[must_use]
    #[inline(always)]
    pub const fn ll(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Low lower byte."]
    #[inline(always)]
    pub const fn set_ll(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "Low higher byte."]
    #[must_use]
    #[inline(always)]
    pub const fn lh(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0xff;
        val as u8
    }
    #[doc = "Low higher byte."]
    #[inline(always)]
    pub const fn set_lh(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
    }
    #[doc = "High lower byte."]
    #[must_use]
    #[inline(always)]
    pub const fn hl(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0xff;
        val as u8
    }
    #[doc = "High lower byte."]
    #[inline(always)]
    pub const fn set_hl(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
    }
    #[doc = "High higher byte."]
    #[must_use]
    #[inline(always)]
    pub const fn hh(&self) -> u8 {
        let val = (self.0 >> 24usize) & 0xff;
        val as u8
    }
    #[doc = "High higher byte."]
    #[inline(always)]
    pub const fn set_hh(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
    }
}
impl Default for Reg {
    #[inline(always)]
    fn default() -> Reg {
        Reg(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Reg {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Reg")
            .field("ll", &self.ll())
            .field("lh", &self.lh())
            .field("hl", &self.hl())
            .field("hh", &self.hh())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Reg {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Reg {{ ll: {=u8:?}, lh: {=u8:?}, hl: {=u8:?}, hh: {=u8:?} }}",
            self.ll(),
            self.lh(),
            self.hl(),
            self.hh()
        )
    }
}
