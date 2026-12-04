#[doc = "DAC Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct C0(pub u8);
impl C0 {
    #[doc = "DAC Buffer Read Pointer Bottom Flag Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn dacbbien(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "DAC Buffer Read Pointer Bottom Flag Interrupt Enable."]
    #[inline(always)]
    pub const fn set_dacbbien(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "DAC Buffer Read Pointer Top Flag Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn dacbtien(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "DAC Buffer Read Pointer Top Flag Interrupt Enable."]
    #[inline(always)]
    pub const fn set_dacbtien(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u8) & 0x01) << 1usize);
    }
    #[doc = "DAC Buffer Watermark Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn dacbwien(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "DAC Buffer Watermark Interrupt Enable."]
    #[inline(always)]
    pub const fn set_dacbwien(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u8) & 0x01) << 2usize);
    }
    #[doc = "DAC Low Power Control."]
    #[must_use]
    #[inline(always)]
    pub const fn lpen(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "DAC Low Power Control."]
    #[inline(always)]
    pub const fn set_lpen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u8) & 0x01) << 3usize);
    }
    #[doc = "DAC Software Trigger."]
    #[must_use]
    #[inline(always)]
    pub const fn dacswtrg(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "DAC Software Trigger."]
    #[inline(always)]
    pub const fn set_dacswtrg(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u8) & 0x01) << 4usize);
    }
    #[doc = "DAC Trigger Select."]
    #[must_use]
    #[inline(always)]
    pub const fn dactrgsel(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "DAC Trigger Select."]
    #[inline(always)]
    pub const fn set_dactrgsel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "DAC Reference Select."]
    #[must_use]
    #[inline(always)]
    pub const fn dacrfs(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "DAC Reference Select."]
    #[inline(always)]
    pub const fn set_dacrfs(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
    #[doc = "DAC Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn dacen(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "DAC Enable."]
    #[inline(always)]
    pub const fn set_dacen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for C0 {
    #[inline(always)]
    fn default() -> C0 {
        C0(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for C0 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("C0")
            .field("dacbbien", &self.dacbbien())
            .field("dacbtien", &self.dacbtien())
            .field("dacbwien", &self.dacbwien())
            .field("lpen", &self.lpen())
            .field("dacswtrg", &self.dacswtrg())
            .field("dactrgsel", &self.dactrgsel())
            .field("dacrfs", &self.dacrfs())
            .field("dacen", &self.dacen())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for C0 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "C0 {{ dacbbien: {=bool:?}, dacbtien: {=bool:?}, dacbwien: {=bool:?}, lpen: {=bool:?}, dacswtrg: {=bool:?}, dactrgsel: {=bool:?}, dacrfs: {=bool:?}, dacen: {=bool:?} }}",
            self.dacbbien(),
            self.dacbtien(),
            self.dacbwien(),
            self.lpen(),
            self.dacswtrg(),
            self.dactrgsel(),
            self.dacrfs(),
            self.dacen()
        )
    }
}
#[doc = "DAC Control Register 1."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct C1(pub u8);
impl C1 {
    #[doc = "DAC Buffer Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn dacbfen(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "DAC Buffer Enable."]
    #[inline(always)]
    pub const fn set_dacbfen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "DAC Buffer Work Mode Select."]
    #[must_use]
    #[inline(always)]
    pub const fn dacbfmd(&self) -> super::vals::Dacbfmd {
        let val = (self.0 >> 1usize) & 0x03;
        super::vals::Dacbfmd::from_bits(val as u8)
    }
    #[doc = "DAC Buffer Work Mode Select."]
    #[inline(always)]
    pub const fn set_dacbfmd(&mut self, val: super::vals::Dacbfmd) {
        self.0 = (self.0 & !(0x03 << 1usize)) | (((val.to_bits() as u8) & 0x03) << 1usize);
    }
    #[doc = "DAC Buffer Watermark Select."]
    #[must_use]
    #[inline(always)]
    pub const fn dacbfwm(&self) -> super::vals::Dacbfwm {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Dacbfwm::from_bits(val as u8)
    }
    #[doc = "DAC Buffer Watermark Select."]
    #[inline(always)]
    pub const fn set_dacbfwm(&mut self, val: super::vals::Dacbfwm) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u8) & 0x03) << 3usize);
    }
    #[doc = "DMA Enable Select."]
    #[must_use]
    #[inline(always)]
    pub const fn dmaen(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "DMA Enable Select."]
    #[inline(always)]
    pub const fn set_dmaen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for C1 {
    #[inline(always)]
    fn default() -> C1 {
        C1(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for C1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("C1")
            .field("dacbfen", &self.dacbfen())
            .field("dacbfmd", &self.dacbfmd())
            .field("dacbfwm", &self.dacbfwm())
            .field("dmaen", &self.dmaen())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for C1 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "C1 {{ dacbfen: {=bool:?}, dacbfmd: {:?}, dacbfwm: {:?}, dmaen: {=bool:?} }}",
            self.dacbfen(),
            self.dacbfmd(),
            self.dacbfwm(),
            self.dmaen()
        )
    }
}
#[doc = "DAC Control Register 2."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct C2(pub u8);
impl C2 {
    #[doc = "DAC Buffer Upper Limit."]
    #[must_use]
    #[inline(always)]
    pub const fn dacbfup(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "DAC Buffer Upper Limit."]
    #[inline(always)]
    pub const fn set_dacbfup(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u8) & 0x0f) << 0usize);
    }
    #[doc = "DAC Buffer Read Pointer."]
    #[must_use]
    #[inline(always)]
    pub const fn dacbfrp(&self) -> u8 {
        let val = (self.0 >> 4usize) & 0x0f;
        val as u8
    }
    #[doc = "DAC Buffer Read Pointer."]
    #[inline(always)]
    pub const fn set_dacbfrp(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u8) & 0x0f) << 4usize);
    }
}
impl Default for C2 {
    #[inline(always)]
    fn default() -> C2 {
        C2(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for C2 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("C2")
            .field("dacbfup", &self.dacbfup())
            .field("dacbfrp", &self.dacbfrp())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for C2 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "C2 {{ dacbfup: {=u8:?}, dacbfrp: {=u8:?} }}",
            self.dacbfup(),
            self.dacbfrp()
        )
    }
}
#[doc = "DAC Data High Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dath(pub u8);
impl Dath {
    #[doc = "DATA1."]
    #[must_use]
    #[inline(always)]
    pub const fn data1(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "DATA1."]
    #[inline(always)]
    pub const fn set_data1(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u8) & 0x0f) << 0usize);
    }
}
impl Default for Dath {
    #[inline(always)]
    fn default() -> Dath {
        Dath(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Dath {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Dath")
            .field("data1", &self.data1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dath {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Dath {{ data1: {=u8:?} }}", self.data1())
    }
}
#[doc = "DAC Data Low Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Datl(pub u8);
impl Datl {
    #[doc = "DATA0."]
    #[must_use]
    #[inline(always)]
    pub const fn data0(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "DATA0."]
    #[inline(always)]
    pub const fn set_data0(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u8) & 0xff) << 0usize);
    }
}
impl Default for Datl {
    #[inline(always)]
    fn default() -> Datl {
        Datl(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Datl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Datl")
            .field("data0", &self.data0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Datl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Datl {{ data0: {=u8:?} }}", self.data0())
    }
}
#[doc = "DAC Status Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sr(pub u8);
impl Sr {
    #[doc = "DAC Buffer Read Pointer Bottom Position Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn dacbfrpbf(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "DAC Buffer Read Pointer Bottom Position Flag."]
    #[inline(always)]
    pub const fn set_dacbfrpbf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "DAC Buffer Read Pointer Top Position Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn dacbfrptf(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "DAC Buffer Read Pointer Top Position Flag."]
    #[inline(always)]
    pub const fn set_dacbfrptf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u8) & 0x01) << 1usize);
    }
    #[doc = "DAC Buffer Watermark Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn dacbfwmf(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "DAC Buffer Watermark Flag."]
    #[inline(always)]
    pub const fn set_dacbfwmf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u8) & 0x01) << 2usize);
    }
}
impl Default for Sr {
    #[inline(always)]
    fn default() -> Sr {
        Sr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Sr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sr")
            .field("dacbfrpbf", &self.dacbfrpbf())
            .field("dacbfrptf", &self.dacbfrptf())
            .field("dacbfwmf", &self.dacbfwmf())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Sr {{ dacbfrpbf: {=bool:?}, dacbfrptf: {=bool:?}, dacbfwmf: {=bool:?} }}",
            self.dacbfrpbf(),
            self.dacbfrptf(),
            self.dacbfwmf()
        )
    }
}
