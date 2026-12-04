#[doc = "Compute Operation Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cpo(pub u32);
impl Cpo {
    #[doc = "Compute Operation Request."]
    #[must_use]
    #[inline(always)]
    pub const fn cporeq(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Compute Operation Request."]
    #[inline(always)]
    pub const fn set_cporeq(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Compute Operation Acknowledge."]
    #[must_use]
    #[inline(always)]
    pub const fn cpoack(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Compute Operation Acknowledge."]
    #[inline(always)]
    pub const fn set_cpoack(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Compute Operation Wake-up on Interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn cpowoi(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Compute Operation Wake-up on Interrupt."]
    #[inline(always)]
    pub const fn set_cpowoi(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
}
impl Default for Cpo {
    #[inline(always)]
    fn default() -> Cpo {
        Cpo(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Cpo {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Cpo")
            .field("cporeq", &self.cporeq())
            .field("cpoack", &self.cpoack())
            .field("cpowoi", &self.cpowoi())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Cpo {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Cpo {{ cporeq: {=bool:?}, cpoack: {=bool:?}, cpowoi: {=bool:?} }}",
            self.cporeq(),
            self.cpoack(),
            self.cpowoi()
        )
    }
}
#[doc = "Platform Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Placr(pub u32);
impl Placr {
    #[doc = "Arbitration select."]
    #[must_use]
    #[inline(always)]
    pub const fn arb(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Arbitration select."]
    #[inline(always)]
    pub const fn set_arb(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Clear Flash Controller Cache."]
    #[must_use]
    #[inline(always)]
    pub const fn cfcc(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Clear Flash Controller Cache."]
    #[inline(always)]
    pub const fn set_cfcc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Disable Flash Controller Data Caching."]
    #[must_use]
    #[inline(always)]
    pub const fn dfcda(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "Disable Flash Controller Data Caching."]
    #[inline(always)]
    pub const fn set_dfcda(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "Disable Flash Controller Instruction Caching."]
    #[must_use]
    #[inline(always)]
    pub const fn dfcic(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Disable Flash Controller Instruction Caching."]
    #[inline(always)]
    pub const fn set_dfcic(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Disable Flash Controller Cache."]
    #[must_use]
    #[inline(always)]
    pub const fn dfcc(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Disable Flash Controller Cache."]
    #[inline(always)]
    pub const fn set_dfcc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Enable Flash Data Speculation."]
    #[must_use]
    #[inline(always)]
    pub const fn efds(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Enable Flash Data Speculation."]
    #[inline(always)]
    pub const fn set_efds(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Disable Flash Controller Speculation."]
    #[must_use]
    #[inline(always)]
    pub const fn dfcs(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Disable Flash Controller Speculation."]
    #[inline(always)]
    pub const fn set_dfcs(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "Enable Stalling Flash Controller."]
    #[must_use]
    #[inline(always)]
    pub const fn esfc(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Enable Stalling Flash Controller."]
    #[inline(always)]
    pub const fn set_esfc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
}
impl Default for Placr {
    #[inline(always)]
    fn default() -> Placr {
        Placr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Placr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Placr")
            .field("arb", &self.arb())
            .field("cfcc", &self.cfcc())
            .field("dfcda", &self.dfcda())
            .field("dfcic", &self.dfcic())
            .field("dfcc", &self.dfcc())
            .field("efds", &self.efds())
            .field("dfcs", &self.dfcs())
            .field("esfc", &self.esfc())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Placr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Placr {{ arb: {=bool:?}, cfcc: {=bool:?}, dfcda: {=bool:?}, dfcic: {=bool:?}, dfcc: {=bool:?}, efds: {=bool:?}, dfcs: {=bool:?}, esfc: {=bool:?} }}",
            self.arb(),
            self.cfcc(),
            self.dfcda(),
            self.dfcic(),
            self.dfcc(),
            self.efds(),
            self.dfcs(),
            self.esfc()
        )
    }
}
#[doc = "Crossbar Switch (AXBS) Master Configuration."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Plamc(pub u16);
impl Plamc {
    #[doc = "Each bit in the AMC field indicates whether there is a corresponding connection to the AXBS master input port."]
    #[must_use]
    #[inline(always)]
    pub const fn amc(&self) -> super::vals::Amc {
        let val = (self.0 >> 0usize) & 0xff;
        super::vals::Amc::from_bits(val as u8)
    }
    #[doc = "Each bit in the AMC field indicates whether there is a corresponding connection to the AXBS master input port."]
    #[inline(always)]
    pub const fn set_amc(&mut self, val: super::vals::Amc) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val.to_bits() as u16) & 0xff) << 0usize);
    }
}
impl Default for Plamc {
    #[inline(always)]
    fn default() -> Plamc {
        Plamc(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Plamc {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Plamc").field("amc", &self.amc()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Plamc {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Plamc {{ amc: {:?} }}", self.amc())
    }
}
#[doc = "Crossbar Switch (AXBS) Slave Configuration."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Plasc(pub u16);
impl Plasc {
    #[doc = "Each bit in the ASC field indicates whether there is a corresponding connection to the crossbar switch's slave input port."]
    #[must_use]
    #[inline(always)]
    pub const fn asc(&self) -> super::vals::Asc {
        let val = (self.0 >> 0usize) & 0xff;
        super::vals::Asc::from_bits(val as u8)
    }
    #[doc = "Each bit in the ASC field indicates whether there is a corresponding connection to the crossbar switch's slave input port."]
    #[inline(always)]
    pub const fn set_asc(&mut self, val: super::vals::Asc) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val.to_bits() as u16) & 0xff) << 0usize);
    }
}
impl Default for Plasc {
    #[inline(always)]
    fn default() -> Plasc {
        Plasc(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Plasc {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Plasc").field("asc", &self.asc()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Plasc {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Plasc {{ asc: {:?} }}", self.asc())
    }
}
