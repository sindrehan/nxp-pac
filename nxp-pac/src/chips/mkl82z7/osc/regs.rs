#[doc = "OSC Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cr(pub u8);
impl Cr {
    #[doc = "Oscillator 16 pF Capacitor Load Configure."]
    #[must_use]
    #[inline(always)]
    pub const fn sc16p(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Oscillator 16 pF Capacitor Load Configure."]
    #[inline(always)]
    pub const fn set_sc16p(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "Oscillator 8 pF Capacitor Load Configure."]
    #[must_use]
    #[inline(always)]
    pub const fn sc8p(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Oscillator 8 pF Capacitor Load Configure."]
    #[inline(always)]
    pub const fn set_sc8p(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u8) & 0x01) << 1usize);
    }
    #[doc = "Oscillator 4 pF Capacitor Load Configure."]
    #[must_use]
    #[inline(always)]
    pub const fn sc4p(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Oscillator 4 pF Capacitor Load Configure."]
    #[inline(always)]
    pub const fn set_sc4p(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u8) & 0x01) << 2usize);
    }
    #[doc = "Oscillator 2 pF Capacitor Load Configure."]
    #[must_use]
    #[inline(always)]
    pub const fn sc2p(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Oscillator 2 pF Capacitor Load Configure."]
    #[inline(always)]
    pub const fn set_sc2p(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u8) & 0x01) << 3usize);
    }
    #[doc = "External Reference Stop Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn erefsten(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "External Reference Stop Enable."]
    #[inline(always)]
    pub const fn set_erefsten(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "External Reference Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn erclken(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "External Reference Enable."]
    #[inline(always)]
    pub const fn set_erclken(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for Cr {
    #[inline(always)]
    fn default() -> Cr {
        Cr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Cr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Cr")
            .field("sc16p", &self.sc16p())
            .field("sc8p", &self.sc8p())
            .field("sc4p", &self.sc4p())
            .field("sc2p", &self.sc2p())
            .field("erefsten", &self.erefsten())
            .field("erclken", &self.erclken())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Cr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Cr {{ sc16p: {=bool:?}, sc8p: {=bool:?}, sc4p: {=bool:?}, sc2p: {=bool:?}, erefsten: {=bool:?}, erclken: {=bool:?} }}",
            self.sc16p(),
            self.sc8p(),
            self.sc4p(),
            self.sc2p(),
            self.erefsten(),
            self.erclken()
        )
    }
}
#[doc = "OSC_DIV."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Div(pub u8);
impl Div {
    #[doc = "ERCLK prescaler."]
    #[must_use]
    #[inline(always)]
    pub const fn erps(&self) -> super::vals::Erps {
        let val = (self.0 >> 6usize) & 0x03;
        super::vals::Erps::from_bits(val as u8)
    }
    #[doc = "ERCLK prescaler."]
    #[inline(always)]
    pub const fn set_erps(&mut self, val: super::vals::Erps) {
        self.0 = (self.0 & !(0x03 << 6usize)) | (((val.to_bits() as u8) & 0x03) << 6usize);
    }
}
impl Default for Div {
    #[inline(always)]
    fn default() -> Div {
        Div(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Div {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Div").field("erps", &self.erps()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Div {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Div {{ erps: {:?} }}", self.erps())
    }
}
