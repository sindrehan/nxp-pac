#[doc = "TSI DATA Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Data(pub u32);
impl Data {
    #[doc = "TSI Conversion Counter Value."]
    #[must_use]
    #[inline(always)]
    pub const fn tsicnt(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "TSI Conversion Counter Value."]
    #[inline(always)]
    pub const fn set_tsicnt(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
    #[doc = "Software Trigger Start."]
    #[must_use]
    #[inline(always)]
    pub const fn swts(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "Software Trigger Start."]
    #[inline(always)]
    pub const fn set_swts(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "DMA Transfer Enabled."]
    #[must_use]
    #[inline(always)]
    pub const fn dmaen(&self) -> bool {
        let val = (self.0 >> 23usize) & 0x01;
        val != 0
    }
    #[doc = "DMA Transfer Enabled."]
    #[inline(always)]
    pub const fn set_dmaen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
    }
    #[doc = "TSICH."]
    #[must_use]
    #[inline(always)]
    pub const fn tsich(&self) -> super::vals::Tsich {
        let val = (self.0 >> 28usize) & 0x0f;
        super::vals::Tsich::from_bits(val as u8)
    }
    #[doc = "TSICH."]
    #[inline(always)]
    pub const fn set_tsich(&mut self, val: super::vals::Tsich) {
        self.0 = (self.0 & !(0x0f << 28usize)) | (((val.to_bits() as u32) & 0x0f) << 28usize);
    }
}
impl Default for Data {
    #[inline(always)]
    fn default() -> Data {
        Data(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Data {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Data")
            .field("tsicnt", &self.tsicnt())
            .field("swts", &self.swts())
            .field("dmaen", &self.dmaen())
            .field("tsich", &self.tsich())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Data {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Data {{ tsicnt: {=u16:?}, swts: {=bool:?}, dmaen: {=bool:?}, tsich: {:?} }}",
            self.tsicnt(),
            self.swts(),
            self.dmaen(),
            self.tsich()
        )
    }
}
#[doc = "TSI General Control and Status Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Gencs(pub u32);
impl Gencs {
    #[doc = "End-of-Scan DMA Transfer Request Enable Only."]
    #[must_use]
    #[inline(always)]
    pub const fn eosdmeo(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "End-of-Scan DMA Transfer Request Enable Only."]
    #[inline(always)]
    pub const fn set_eosdmeo(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "CURSW."]
    #[must_use]
    #[inline(always)]
    pub const fn cursw(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "CURSW."]
    #[inline(always)]
    pub const fn set_cursw(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "End of Scan Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn eosf(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "End of Scan Flag."]
    #[inline(always)]
    pub const fn set_eosf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Scan In Progress Status."]
    #[must_use]
    #[inline(always)]
    pub const fn scnip(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Scan In Progress Status."]
    #[inline(always)]
    pub const fn set_scnip(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Scan Trigger Mode."]
    #[must_use]
    #[inline(always)]
    pub const fn stm(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Scan Trigger Mode."]
    #[inline(always)]
    pub const fn set_stm(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "TSI STOP Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn stpe(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "TSI STOP Enable."]
    #[inline(always)]
    pub const fn set_stpe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Touch Sensing Input Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn tsiien(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Touch Sensing Input Interrupt Enable."]
    #[inline(always)]
    pub const fn set_tsiien(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Touch Sensing Input Module Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn tsien(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Touch Sensing Input Module Enable."]
    #[inline(always)]
    pub const fn set_tsien(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "NSCN."]
    #[must_use]
    #[inline(always)]
    pub const fn nscn(&self) -> super::vals::Nscn {
        let val = (self.0 >> 8usize) & 0x1f;
        super::vals::Nscn::from_bits(val as u8)
    }
    #[doc = "NSCN."]
    #[inline(always)]
    pub const fn set_nscn(&mut self, val: super::vals::Nscn) {
        self.0 = (self.0 & !(0x1f << 8usize)) | (((val.to_bits() as u32) & 0x1f) << 8usize);
    }
    #[doc = "PS."]
    #[must_use]
    #[inline(always)]
    pub const fn ps(&self) -> super::vals::Ps {
        let val = (self.0 >> 13usize) & 0x07;
        super::vals::Ps::from_bits(val as u8)
    }
    #[doc = "PS."]
    #[inline(always)]
    pub const fn set_ps(&mut self, val: super::vals::Ps) {
        self.0 = (self.0 & !(0x07 << 13usize)) | (((val.to_bits() as u32) & 0x07) << 13usize);
    }
    #[doc = "EXTCHRG."]
    #[must_use]
    #[inline(always)]
    pub const fn extchrg(&self) -> super::vals::Extchrg {
        let val = (self.0 >> 16usize) & 0x07;
        super::vals::Extchrg::from_bits(val as u8)
    }
    #[doc = "EXTCHRG."]
    #[inline(always)]
    pub const fn set_extchrg(&mut self, val: super::vals::Extchrg) {
        self.0 = (self.0 & !(0x07 << 16usize)) | (((val.to_bits() as u32) & 0x07) << 16usize);
    }
    #[doc = "DVOLT."]
    #[must_use]
    #[inline(always)]
    pub const fn dvolt(&self) -> super::vals::Dvolt {
        let val = (self.0 >> 19usize) & 0x03;
        super::vals::Dvolt::from_bits(val as u8)
    }
    #[doc = "DVOLT."]
    #[inline(always)]
    pub const fn set_dvolt(&mut self, val: super::vals::Dvolt) {
        self.0 = (self.0 & !(0x03 << 19usize)) | (((val.to_bits() as u32) & 0x03) << 19usize);
    }
    #[doc = "REFCHRG."]
    #[must_use]
    #[inline(always)]
    pub const fn refchrg(&self) -> super::vals::Refchrg {
        let val = (self.0 >> 21usize) & 0x07;
        super::vals::Refchrg::from_bits(val as u8)
    }
    #[doc = "REFCHRG."]
    #[inline(always)]
    pub const fn set_refchrg(&mut self, val: super::vals::Refchrg) {
        self.0 = (self.0 & !(0x07 << 21usize)) | (((val.to_bits() as u32) & 0x07) << 21usize);
    }
    #[doc = "TSI analog modes setup and status bits."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 24usize) & 0x0f;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "TSI analog modes setup and status bits."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x0f << 24usize)) | (((val.to_bits() as u32) & 0x0f) << 24usize);
    }
    #[doc = "End-of-scan or Out-of-Range Interrupt Selection."]
    #[must_use]
    #[inline(always)]
    pub const fn esor(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "End-of-scan or Out-of-Range Interrupt Selection."]
    #[inline(always)]
    pub const fn set_esor(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
    #[doc = "Out of Range Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn outrgf(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Out of Range Flag."]
    #[inline(always)]
    pub const fn set_outrgf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Gencs {
    #[inline(always)]
    fn default() -> Gencs {
        Gencs(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Gencs {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Gencs")
            .field("eosdmeo", &self.eosdmeo())
            .field("cursw", &self.cursw())
            .field("eosf", &self.eosf())
            .field("scnip", &self.scnip())
            .field("stm", &self.stm())
            .field("stpe", &self.stpe())
            .field("tsiien", &self.tsiien())
            .field("tsien", &self.tsien())
            .field("nscn", &self.nscn())
            .field("ps", &self.ps())
            .field("extchrg", &self.extchrg())
            .field("dvolt", &self.dvolt())
            .field("refchrg", &self.refchrg())
            .field("mode", &self.mode())
            .field("esor", &self.esor())
            .field("outrgf", &self.outrgf())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Gencs {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Gencs {{ eosdmeo: {=bool:?}, cursw: {=bool:?}, eosf: {=bool:?}, scnip: {=bool:?}, stm: {=bool:?}, stpe: {=bool:?}, tsiien: {=bool:?}, tsien: {=bool:?}, nscn: {:?}, ps: {:?}, extchrg: {:?}, dvolt: {:?}, refchrg: {:?}, mode: {:?}, esor: {=bool:?}, outrgf: {=bool:?} }}",
            self.eosdmeo(),
            self.cursw(),
            self.eosf(),
            self.scnip(),
            self.stm(),
            self.stpe(),
            self.tsiien(),
            self.tsien(),
            self.nscn(),
            self.ps(),
            self.extchrg(),
            self.dvolt(),
            self.refchrg(),
            self.mode(),
            self.esor(),
            self.outrgf()
        )
    }
}
#[doc = "TSI Threshold Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tshd(pub u32);
impl Tshd {
    #[doc = "TSI Wakeup Channel Low-threshold."]
    #[must_use]
    #[inline(always)]
    pub const fn thresl(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "TSI Wakeup Channel Low-threshold."]
    #[inline(always)]
    pub const fn set_thresl(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
    #[doc = "TSI Wakeup Channel High-threshold."]
    #[must_use]
    #[inline(always)]
    pub const fn thresh(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0xffff;
        val as u16
    }
    #[doc = "TSI Wakeup Channel High-threshold."]
    #[inline(always)]
    pub const fn set_thresh(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
    }
}
impl Default for Tshd {
    #[inline(always)]
    fn default() -> Tshd {
        Tshd(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Tshd {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Tshd")
            .field("thresl", &self.thresl())
            .field("thresh", &self.thresh())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Tshd {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Tshd {{ thresl: {=u16:?}, thresh: {=u16:?} }}",
            self.thresl(),
            self.thresh()
        )
    }
}
