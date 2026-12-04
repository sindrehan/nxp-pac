#[doc = "High Voltage Detect Status And Control 1 register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Hvdsc1(pub u8);
impl Hvdsc1 {
    #[doc = "High-Voltage Detect Voltage Select."]
    #[must_use]
    #[inline(always)]
    pub const fn hvdv(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "High-Voltage Detect Voltage Select."]
    #[inline(always)]
    pub const fn set_hvdv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "High-Voltage Detect Reset Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn hvdre(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "High-Voltage Detect Reset Enable."]
    #[inline(always)]
    pub const fn set_hvdre(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u8) & 0x01) << 4usize);
    }
    #[doc = "High-Voltage Detect Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn hvdie(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "High-Voltage Detect Interrupt Enable."]
    #[inline(always)]
    pub const fn set_hvdie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "High-Voltage Detect Acknowledge."]
    #[must_use]
    #[inline(always)]
    pub const fn hvdack(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "High-Voltage Detect Acknowledge."]
    #[inline(always)]
    pub const fn set_hvdack(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
    #[doc = "High-Voltage Detect Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn hvdf(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "High-Voltage Detect Flag."]
    #[inline(always)]
    pub const fn set_hvdf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for Hvdsc1 {
    #[inline(always)]
    fn default() -> Hvdsc1 {
        Hvdsc1(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Hvdsc1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Hvdsc1")
            .field("hvdv", &self.hvdv())
            .field("hvdre", &self.hvdre())
            .field("hvdie", &self.hvdie())
            .field("hvdack", &self.hvdack())
            .field("hvdf", &self.hvdf())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Hvdsc1 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Hvdsc1 {{ hvdv: {=bool:?}, hvdre: {=bool:?}, hvdie: {=bool:?}, hvdack: {=bool:?}, hvdf: {=bool:?} }}",
            self.hvdv(),
            self.hvdre(),
            self.hvdie(),
            self.hvdack(),
            self.hvdf()
        )
    }
}
#[doc = "Low Voltage Detect Status And Control 1 register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Lvdsc1(pub u8);
impl Lvdsc1 {
    #[doc = "Low-Voltage Detect Voltage Select."]
    #[must_use]
    #[inline(always)]
    pub const fn lvdv(&self) -> super::vals::Lvdv {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::Lvdv::from_bits(val as u8)
    }
    #[doc = "Low-Voltage Detect Voltage Select."]
    #[inline(always)]
    pub const fn set_lvdv(&mut self, val: super::vals::Lvdv) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u8) & 0x03) << 0usize);
    }
    #[doc = "Low-Voltage Detect Reset Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn lvdre(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Low-Voltage Detect Reset Enable."]
    #[inline(always)]
    pub const fn set_lvdre(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u8) & 0x01) << 4usize);
    }
    #[doc = "Low-Voltage Detect Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn lvdie(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Low-Voltage Detect Interrupt Enable."]
    #[inline(always)]
    pub const fn set_lvdie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "Low-Voltage Detect Acknowledge."]
    #[must_use]
    #[inline(always)]
    pub const fn lvdack(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Low-Voltage Detect Acknowledge."]
    #[inline(always)]
    pub const fn set_lvdack(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
    #[doc = "Low-Voltage Detect Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn lvdf(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Low-Voltage Detect Flag."]
    #[inline(always)]
    pub const fn set_lvdf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for Lvdsc1 {
    #[inline(always)]
    fn default() -> Lvdsc1 {
        Lvdsc1(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Lvdsc1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Lvdsc1")
            .field("lvdv", &self.lvdv())
            .field("lvdre", &self.lvdre())
            .field("lvdie", &self.lvdie())
            .field("lvdack", &self.lvdack())
            .field("lvdf", &self.lvdf())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Lvdsc1 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Lvdsc1 {{ lvdv: {:?}, lvdre: {=bool:?}, lvdie: {=bool:?}, lvdack: {=bool:?}, lvdf: {=bool:?} }}",
            self.lvdv(),
            self.lvdre(),
            self.lvdie(),
            self.lvdack(),
            self.lvdf()
        )
    }
}
#[doc = "Low Voltage Detect Status And Control 2 register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Lvdsc2(pub u8);
impl Lvdsc2 {
    #[doc = "Low-Voltage Warning Voltage Select."]
    #[must_use]
    #[inline(always)]
    pub const fn lvwv(&self) -> super::vals::Lvwv {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::Lvwv::from_bits(val as u8)
    }
    #[doc = "Low-Voltage Warning Voltage Select."]
    #[inline(always)]
    pub const fn set_lvwv(&mut self, val: super::vals::Lvwv) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u8) & 0x03) << 0usize);
    }
    #[doc = "Low-Voltage Warning Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn lvwie(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Low-Voltage Warning Interrupt Enable."]
    #[inline(always)]
    pub const fn set_lvwie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "Low-Voltage Warning Acknowledge."]
    #[must_use]
    #[inline(always)]
    pub const fn lvwack(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Low-Voltage Warning Acknowledge."]
    #[inline(always)]
    pub const fn set_lvwack(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
    #[doc = "Low-Voltage Warning Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn lvwf(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Low-Voltage Warning Flag."]
    #[inline(always)]
    pub const fn set_lvwf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for Lvdsc2 {
    #[inline(always)]
    fn default() -> Lvdsc2 {
        Lvdsc2(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Lvdsc2 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Lvdsc2")
            .field("lvwv", &self.lvwv())
            .field("lvwie", &self.lvwie())
            .field("lvwack", &self.lvwack())
            .field("lvwf", &self.lvwf())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Lvdsc2 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Lvdsc2 {{ lvwv: {:?}, lvwie: {=bool:?}, lvwack: {=bool:?}, lvwf: {=bool:?} }}",
            self.lvwv(),
            self.lvwie(),
            self.lvwack(),
            self.lvwf()
        )
    }
}
#[doc = "Regulator Status And Control register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Regsc(pub u8);
impl Regsc {
    #[doc = "Bandgap Buffer Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn bgbe(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Bandgap Buffer Enable."]
    #[inline(always)]
    pub const fn set_bgbe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "Regulator In Run Regulation Status."]
    #[must_use]
    #[inline(always)]
    pub const fn regons(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Regulator In Run Regulation Status."]
    #[inline(always)]
    pub const fn set_regons(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u8) & 0x01) << 2usize);
    }
    #[doc = "Acknowledge Isolation."]
    #[must_use]
    #[inline(always)]
    pub const fn ackiso(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Acknowledge Isolation."]
    #[inline(always)]
    pub const fn set_ackiso(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u8) & 0x01) << 3usize);
    }
    #[doc = "Bandgap Enable In VLPx Operation."]
    #[must_use]
    #[inline(always)]
    pub const fn bgen(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Bandgap Enable In VLPx Operation."]
    #[inline(always)]
    pub const fn set_bgen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u8) & 0x01) << 4usize);
    }
    #[doc = "High Power Source Bias in VLPS Operation."]
    #[must_use]
    #[inline(always)]
    pub const fn hpsb(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "High Power Source Bias in VLPS Operation."]
    #[inline(always)]
    pub const fn set_hpsb(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "VLPx Option."]
    #[must_use]
    #[inline(always)]
    pub const fn vlpo(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "VLPx Option."]
    #[inline(always)]
    pub const fn set_vlpo(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
}
impl Default for Regsc {
    #[inline(always)]
    fn default() -> Regsc {
        Regsc(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Regsc {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Regsc")
            .field("bgbe", &self.bgbe())
            .field("regons", &self.regons())
            .field("ackiso", &self.ackiso())
            .field("bgen", &self.bgen())
            .field("hpsb", &self.hpsb())
            .field("vlpo", &self.vlpo())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Regsc {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Regsc {{ bgbe: {=bool:?}, regons: {=bool:?}, ackiso: {=bool:?}, bgen: {=bool:?}, hpsb: {=bool:?}, vlpo: {=bool:?} }}",
            self.bgbe(),
            self.regons(),
            self.ackiso(),
            self.bgen(),
            self.hpsb(),
            self.vlpo()
        )
    }
}
