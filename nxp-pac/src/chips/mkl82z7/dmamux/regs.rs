#[doc = "Channel Configuration register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Chcfg(pub u8);
impl Chcfg {
    #[doc = "DMA Channel Source (Slot)."]
    #[must_use]
    #[inline(always)]
    pub const fn source(&self) -> super::vals::Source {
        let val = (self.0 >> 0usize) & 0x3f;
        super::vals::Source::from_bits(val as u8)
    }
    #[doc = "DMA Channel Source (Slot)."]
    #[inline(always)]
    pub const fn set_source(&mut self, val: super::vals::Source) {
        self.0 = (self.0 & !(0x3f << 0usize)) | (((val.to_bits() as u8) & 0x3f) << 0usize);
    }
    #[doc = "DMA Channel Trigger Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn trig(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "DMA Channel Trigger Enable."]
    #[inline(always)]
    pub const fn set_trig(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
    #[doc = "DMA Channel Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn enbl(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "DMA Channel Enable."]
    #[inline(always)]
    pub const fn set_enbl(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for Chcfg {
    #[inline(always)]
    fn default() -> Chcfg {
        Chcfg(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Chcfg {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Chcfg")
            .field("source", &self.source())
            .field("trig", &self.trig())
            .field("enbl", &self.enbl())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Chcfg {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Chcfg {{ source: {:?}, trig: {=bool:?}, enbl: {=bool:?} }}",
            self.source(),
            self.trig(),
            self.enbl()
        )
    }
}
