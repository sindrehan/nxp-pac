#[doc = "Control/Error Status Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cesr(pub u32);
impl Cesr {
    #[doc = "Valid."]
    #[must_use]
    #[inline(always)]
    pub const fn vld(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Valid."]
    #[inline(always)]
    pub const fn set_vld(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Number Of Region Descriptors."]
    #[must_use]
    #[inline(always)]
    pub const fn nrgd(&self) -> super::vals::Nrgd {
        let val = (self.0 >> 8usize) & 0x0f;
        super::vals::Nrgd::from_bits(val as u8)
    }
    #[doc = "Number Of Region Descriptors."]
    #[inline(always)]
    pub const fn set_nrgd(&mut self, val: super::vals::Nrgd) {
        self.0 = (self.0 & !(0x0f << 8usize)) | (((val.to_bits() as u32) & 0x0f) << 8usize);
    }
    #[doc = "Number Of Slave Ports."]
    #[must_use]
    #[inline(always)]
    pub const fn nsp(&self) -> u8 {
        let val = (self.0 >> 12usize) & 0x0f;
        val as u8
    }
    #[doc = "Number Of Slave Ports."]
    #[inline(always)]
    pub const fn set_nsp(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 12usize)) | (((val as u32) & 0x0f) << 12usize);
    }
    #[doc = "Hardware Revision Level."]
    #[must_use]
    #[inline(always)]
    pub const fn hrl(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x0f;
        val as u8
    }
    #[doc = "Hardware Revision Level."]
    #[inline(always)]
    pub const fn set_hrl(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 16usize)) | (((val as u32) & 0x0f) << 16usize);
    }
    #[doc = "Slave Port n Error."]
    #[must_use]
    #[inline(always)]
    pub const fn sperr(&self) -> super::vals::Sperr {
        let val = (self.0 >> 27usize) & 0x1f;
        super::vals::Sperr::from_bits(val as u8)
    }
    #[doc = "Slave Port n Error."]
    #[inline(always)]
    pub const fn set_sperr(&mut self, val: super::vals::Sperr) {
        self.0 = (self.0 & !(0x1f << 27usize)) | (((val.to_bits() as u32) & 0x1f) << 27usize);
    }
}
impl Default for Cesr {
    #[inline(always)]
    fn default() -> Cesr {
        Cesr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Cesr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Cesr")
            .field("vld", &self.vld())
            .field("nrgd", &self.nrgd())
            .field("nsp", &self.nsp())
            .field("hrl", &self.hrl())
            .field("sperr", &self.sperr())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Cesr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Cesr {{ vld: {=bool:?}, nrgd: {:?}, nsp: {=u8:?}, hrl: {=u8:?}, sperr: {:?} }}",
            self.vld(),
            self.nrgd(),
            self.nsp(),
            self.hrl(),
            self.sperr()
        )
    }
}
#[doc = "Error Address Register, slave port n."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ear(pub u32);
impl Ear {
    #[doc = "Error Address."]
    #[must_use]
    #[inline(always)]
    pub const fn eaddr(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Error Address."]
    #[inline(always)]
    pub const fn set_eaddr(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ear {
    #[inline(always)]
    fn default() -> Ear {
        Ear(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ear {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ear").field("eaddr", &self.eaddr()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ear {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ear {{ eaddr: {=u32:?} }}", self.eaddr())
    }
}
#[doc = "Error Detail Register, slave port n."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Edr(pub u32);
impl Edr {
    #[doc = "Error Read/Write."]
    #[must_use]
    #[inline(always)]
    pub const fn erw(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Error Read/Write."]
    #[inline(always)]
    pub const fn set_erw(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Error Attributes."]
    #[must_use]
    #[inline(always)]
    pub const fn eattr(&self) -> super::vals::Eattr {
        let val = (self.0 >> 1usize) & 0x07;
        super::vals::Eattr::from_bits(val as u8)
    }
    #[doc = "Error Attributes."]
    #[inline(always)]
    pub const fn set_eattr(&mut self, val: super::vals::Eattr) {
        self.0 = (self.0 & !(0x07 << 1usize)) | (((val.to_bits() as u32) & 0x07) << 1usize);
    }
    #[doc = "Error Master Number."]
    #[must_use]
    #[inline(always)]
    pub const fn emn(&self) -> u8 {
        let val = (self.0 >> 4usize) & 0x0f;
        val as u8
    }
    #[doc = "Error Master Number."]
    #[inline(always)]
    pub const fn set_emn(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
    }
    #[doc = "Error Process Identification."]
    #[must_use]
    #[inline(always)]
    pub const fn epid(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0xff;
        val as u8
    }
    #[doc = "Error Process Identification."]
    #[inline(always)]
    pub const fn set_epid(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
    }
    #[doc = "Error Access Control Detail."]
    #[must_use]
    #[inline(always)]
    pub const fn eacd(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0xffff;
        val as u16
    }
    #[doc = "Error Access Control Detail."]
    #[inline(always)]
    pub const fn set_eacd(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
    }
}
impl Default for Edr {
    #[inline(always)]
    fn default() -> Edr {
        Edr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Edr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Edr")
            .field("erw", &self.erw())
            .field("eattr", &self.eattr())
            .field("emn", &self.emn())
            .field("epid", &self.epid())
            .field("eacd", &self.eacd())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Edr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Edr {{ erw: {=bool:?}, eattr: {:?}, emn: {=u8:?}, epid: {=u8:?}, eacd: {=u16:?} }}",
            self.erw(),
            self.eattr(),
            self.emn(),
            self.epid(),
            self.eacd()
        )
    }
}
#[doc = "Region Descriptor n, Word 0."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct RgdWord0(pub u32);
impl RgdWord0 {
    #[doc = "Start Address."]
    #[must_use]
    #[inline(always)]
    pub const fn srtaddr(&self) -> u32 {
        let val = (self.0 >> 5usize) & 0x07ff_ffff;
        val as u32
    }
    #[doc = "Start Address."]
    #[inline(always)]
    pub const fn set_srtaddr(&mut self, val: u32) {
        self.0 = (self.0 & !(0x07ff_ffff << 5usize)) | (((val as u32) & 0x07ff_ffff) << 5usize);
    }
}
impl Default for RgdWord0 {
    #[inline(always)]
    fn default() -> RgdWord0 {
        RgdWord0(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for RgdWord0 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RgdWord0")
            .field("srtaddr", &self.srtaddr())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for RgdWord0 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "RgdWord0 {{ srtaddr: {=u32:?} }}", self.srtaddr())
    }
}
#[doc = "Region Descriptor n, Word 1."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct RgdWord1(pub u32);
impl RgdWord1 {
    #[doc = "End Address."]
    #[must_use]
    #[inline(always)]
    pub const fn endaddr(&self) -> u32 {
        let val = (self.0 >> 5usize) & 0x07ff_ffff;
        val as u32
    }
    #[doc = "End Address."]
    #[inline(always)]
    pub const fn set_endaddr(&mut self, val: u32) {
        self.0 = (self.0 & !(0x07ff_ffff << 5usize)) | (((val as u32) & 0x07ff_ffff) << 5usize);
    }
}
impl Default for RgdWord1 {
    #[inline(always)]
    fn default() -> RgdWord1 {
        RgdWord1(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for RgdWord1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RgdWord1")
            .field("endaddr", &self.endaddr())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for RgdWord1 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "RgdWord1 {{ endaddr: {=u32:?} }}", self.endaddr())
    }
}
#[doc = "Region Descriptor n, Word 2."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct RgdWord2(pub u32);
impl RgdWord2 {
    #[doc = "Bus Master 0 User Mode Access Control."]
    #[must_use]
    #[inline(always)]
    pub const fn m0um(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x07;
        val as u8
    }
    #[doc = "Bus Master 0 User Mode Access Control."]
    #[inline(always)]
    pub const fn set_m0um(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
    }
    #[doc = "Bus Master 0 Supervisor Mode Access Control."]
    #[must_use]
    #[inline(always)]
    pub const fn m0sm(&self) -> u8 {
        let val = (self.0 >> 3usize) & 0x03;
        val as u8
    }
    #[doc = "Bus Master 0 Supervisor Mode Access Control."]
    #[inline(always)]
    pub const fn set_m0sm(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val as u32) & 0x03) << 3usize);
    }
    #[doc = "Bus Master 0 Process Identifier enable."]
    #[must_use]
    #[inline(always)]
    pub const fn m0pe(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Bus Master 0 Process Identifier enable."]
    #[inline(always)]
    pub const fn set_m0pe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Bus Master 1 User Mode Access Control."]
    #[must_use]
    #[inline(always)]
    pub const fn m1um(&self) -> u8 {
        let val = (self.0 >> 6usize) & 0x07;
        val as u8
    }
    #[doc = "Bus Master 1 User Mode Access Control."]
    #[inline(always)]
    pub const fn set_m1um(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 6usize)) | (((val as u32) & 0x07) << 6usize);
    }
    #[doc = "Bus Master 1 Supervisor Mode Access Control."]
    #[must_use]
    #[inline(always)]
    pub const fn m1sm(&self) -> u8 {
        let val = (self.0 >> 9usize) & 0x03;
        val as u8
    }
    #[doc = "Bus Master 1 Supervisor Mode Access Control."]
    #[inline(always)]
    pub const fn set_m1sm(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 9usize)) | (((val as u32) & 0x03) << 9usize);
    }
    #[doc = "Bus Master 1 Process Identifier enable."]
    #[must_use]
    #[inline(always)]
    pub const fn m1pe(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "Bus Master 1 Process Identifier enable."]
    #[inline(always)]
    pub const fn set_m1pe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "Bus Master 2 User Mode Access control."]
    #[must_use]
    #[inline(always)]
    pub const fn m2um(&self) -> u8 {
        let val = (self.0 >> 12usize) & 0x07;
        val as u8
    }
    #[doc = "Bus Master 2 User Mode Access control."]
    #[inline(always)]
    pub const fn set_m2um(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
    }
    #[doc = "Bus Master 2 Supervisor Mode Access Control."]
    #[must_use]
    #[inline(always)]
    pub const fn m2sm(&self) -> u8 {
        let val = (self.0 >> 15usize) & 0x03;
        val as u8
    }
    #[doc = "Bus Master 2 Supervisor Mode Access Control."]
    #[inline(always)]
    pub const fn set_m2sm(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 15usize)) | (((val as u32) & 0x03) << 15usize);
    }
    #[doc = "Bus Master 2 Process Identifier Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn m2pe(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Bus Master 2 Process Identifier Enable."]
    #[inline(always)]
    pub const fn set_m2pe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Bus Master 3 User Mode Access Control."]
    #[must_use]
    #[inline(always)]
    pub const fn m3um(&self) -> super::vals::RgdWord2M3um {
        let val = (self.0 >> 18usize) & 0x07;
        super::vals::RgdWord2M3um::from_bits(val as u8)
    }
    #[doc = "Bus Master 3 User Mode Access Control."]
    #[inline(always)]
    pub const fn set_m3um(&mut self, val: super::vals::RgdWord2M3um) {
        self.0 = (self.0 & !(0x07 << 18usize)) | (((val.to_bits() as u32) & 0x07) << 18usize);
    }
    #[doc = "Bus Master 3 Supervisor Mode Access Control."]
    #[must_use]
    #[inline(always)]
    pub const fn m3sm(&self) -> super::vals::RgdWord2M3sm {
        let val = (self.0 >> 21usize) & 0x03;
        super::vals::RgdWord2M3sm::from_bits(val as u8)
    }
    #[doc = "Bus Master 3 Supervisor Mode Access Control."]
    #[inline(always)]
    pub const fn set_m3sm(&mut self, val: super::vals::RgdWord2M3sm) {
        self.0 = (self.0 & !(0x03 << 21usize)) | (((val.to_bits() as u32) & 0x03) << 21usize);
    }
    #[doc = "Bus Master 3 Process Identifier Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn m3pe(&self) -> bool {
        let val = (self.0 >> 23usize) & 0x01;
        val != 0
    }
    #[doc = "Bus Master 3 Process Identifier Enable."]
    #[inline(always)]
    pub const fn set_m3pe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
    }
    #[doc = "Bus Master 4 Write Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn m4we(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Bus Master 4 Write Enable."]
    #[inline(always)]
    pub const fn set_m4we(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "Bus Master 4 Read Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn m4re(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Bus Master 4 Read Enable."]
    #[inline(always)]
    pub const fn set_m4re(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "Bus Master 5 Write Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn m5we(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Bus Master 5 Write Enable."]
    #[inline(always)]
    pub const fn set_m5we(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "Bus Master 5 Read Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn m5re(&self) -> bool {
        let val = (self.0 >> 27usize) & 0x01;
        val != 0
    }
    #[doc = "Bus Master 5 Read Enable."]
    #[inline(always)]
    pub const fn set_m5re(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
    }
    #[doc = "Bus Master 6 Write Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn m6we(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "Bus Master 6 Write Enable."]
    #[inline(always)]
    pub const fn set_m6we(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
    #[doc = "Bus Master 6 Read Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn m6re(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Bus Master 6 Read Enable."]
    #[inline(always)]
    pub const fn set_m6re(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Bus Master 7 Write Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn m7we(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Bus Master 7 Write Enable."]
    #[inline(always)]
    pub const fn set_m7we(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "Bus Master 7 Read Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn m7re(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Bus Master 7 Read Enable."]
    #[inline(always)]
    pub const fn set_m7re(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for RgdWord2 {
    #[inline(always)]
    fn default() -> RgdWord2 {
        RgdWord2(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for RgdWord2 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RgdWord2")
            .field("m0um", &self.m0um())
            .field("m0sm", &self.m0sm())
            .field("m0pe", &self.m0pe())
            .field("m1um", &self.m1um())
            .field("m1sm", &self.m1sm())
            .field("m1pe", &self.m1pe())
            .field("m2um", &self.m2um())
            .field("m2sm", &self.m2sm())
            .field("m2pe", &self.m2pe())
            .field("m3um", &self.m3um())
            .field("m3sm", &self.m3sm())
            .field("m3pe", &self.m3pe())
            .field("m4we", &self.m4we())
            .field("m4re", &self.m4re())
            .field("m5we", &self.m5we())
            .field("m5re", &self.m5re())
            .field("m6we", &self.m6we())
            .field("m6re", &self.m6re())
            .field("m7we", &self.m7we())
            .field("m7re", &self.m7re())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for RgdWord2 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "RgdWord2 {{ m0um: {=u8:?}, m0sm: {=u8:?}, m0pe: {=bool:?}, m1um: {=u8:?}, m1sm: {=u8:?}, m1pe: {=bool:?}, m2um: {=u8:?}, m2sm: {=u8:?}, m2pe: {=bool:?}, m3um: {:?}, m3sm: {:?}, m3pe: {=bool:?}, m4we: {=bool:?}, m4re: {=bool:?}, m5we: {=bool:?}, m5re: {=bool:?}, m6we: {=bool:?}, m6re: {=bool:?}, m7we: {=bool:?}, m7re: {=bool:?} }}",
            self.m0um(),
            self.m0sm(),
            self.m0pe(),
            self.m1um(),
            self.m1sm(),
            self.m1pe(),
            self.m2um(),
            self.m2sm(),
            self.m2pe(),
            self.m3um(),
            self.m3sm(),
            self.m3pe(),
            self.m4we(),
            self.m4re(),
            self.m5we(),
            self.m5re(),
            self.m6we(),
            self.m6re(),
            self.m7we(),
            self.m7re()
        )
    }
}
#[doc = "Region Descriptor n, Word 3."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct RgdWord3(pub u32);
impl RgdWord3 {
    #[doc = "Valid."]
    #[must_use]
    #[inline(always)]
    pub const fn vld(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Valid."]
    #[inline(always)]
    pub const fn set_vld(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Process Identifier Mask."]
    #[must_use]
    #[inline(always)]
    pub const fn pidmask(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0xff;
        val as u8
    }
    #[doc = "Process Identifier Mask."]
    #[inline(always)]
    pub const fn set_pidmask(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
    }
    #[doc = "Process Identifier."]
    #[must_use]
    #[inline(always)]
    pub const fn pid(&self) -> u8 {
        let val = (self.0 >> 24usize) & 0xff;
        val as u8
    }
    #[doc = "Process Identifier."]
    #[inline(always)]
    pub const fn set_pid(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
    }
}
impl Default for RgdWord3 {
    #[inline(always)]
    fn default() -> RgdWord3 {
        RgdWord3(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for RgdWord3 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RgdWord3")
            .field("vld", &self.vld())
            .field("pidmask", &self.pidmask())
            .field("pid", &self.pid())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for RgdWord3 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "RgdWord3 {{ vld: {=bool:?}, pidmask: {=u8:?}, pid: {=u8:?} }}",
            self.vld(),
            self.pidmask(),
            self.pid()
        )
    }
}
#[doc = "Region Descriptor Alternate Access Control n."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rgdaac(pub u32);
impl Rgdaac {
    #[doc = "Bus Master 0 User Mode Access Control."]
    #[must_use]
    #[inline(always)]
    pub const fn m0um(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x07;
        val as u8
    }
    #[doc = "Bus Master 0 User Mode Access Control."]
    #[inline(always)]
    pub const fn set_m0um(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
    }
    #[doc = "Bus Master 0 Supervisor Mode Access Control."]
    #[must_use]
    #[inline(always)]
    pub const fn m0sm(&self) -> u8 {
        let val = (self.0 >> 3usize) & 0x03;
        val as u8
    }
    #[doc = "Bus Master 0 Supervisor Mode Access Control."]
    #[inline(always)]
    pub const fn set_m0sm(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val as u32) & 0x03) << 3usize);
    }
    #[doc = "Bus Master 0 Process Identifier Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn m0pe(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Bus Master 0 Process Identifier Enable."]
    #[inline(always)]
    pub const fn set_m0pe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Bus Master 1 User Mode Access Control."]
    #[must_use]
    #[inline(always)]
    pub const fn m1um(&self) -> u8 {
        let val = (self.0 >> 6usize) & 0x07;
        val as u8
    }
    #[doc = "Bus Master 1 User Mode Access Control."]
    #[inline(always)]
    pub const fn set_m1um(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 6usize)) | (((val as u32) & 0x07) << 6usize);
    }
    #[doc = "Bus Master 1 Supervisor Mode Access Control."]
    #[must_use]
    #[inline(always)]
    pub const fn m1sm(&self) -> u8 {
        let val = (self.0 >> 9usize) & 0x03;
        val as u8
    }
    #[doc = "Bus Master 1 Supervisor Mode Access Control."]
    #[inline(always)]
    pub const fn set_m1sm(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 9usize)) | (((val as u32) & 0x03) << 9usize);
    }
    #[doc = "Bus Master 1 Process Identifier Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn m1pe(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "Bus Master 1 Process Identifier Enable."]
    #[inline(always)]
    pub const fn set_m1pe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "Bus Master 2 User Mode Access Control."]
    #[must_use]
    #[inline(always)]
    pub const fn m2um(&self) -> u8 {
        let val = (self.0 >> 12usize) & 0x07;
        val as u8
    }
    #[doc = "Bus Master 2 User Mode Access Control."]
    #[inline(always)]
    pub const fn set_m2um(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
    }
    #[doc = "Bus Master 2 Supervisor Mode Access Control."]
    #[must_use]
    #[inline(always)]
    pub const fn m2sm(&self) -> u8 {
        let val = (self.0 >> 15usize) & 0x03;
        val as u8
    }
    #[doc = "Bus Master 2 Supervisor Mode Access Control."]
    #[inline(always)]
    pub const fn set_m2sm(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 15usize)) | (((val as u32) & 0x03) << 15usize);
    }
    #[doc = "Bus Master 2 Process Identifier Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn m2pe(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Bus Master 2 Process Identifier Enable."]
    #[inline(always)]
    pub const fn set_m2pe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Bus Master 3 User Mode Access Control."]
    #[must_use]
    #[inline(always)]
    pub const fn m3um(&self) -> super::vals::RgdaacM3um {
        let val = (self.0 >> 18usize) & 0x07;
        super::vals::RgdaacM3um::from_bits(val as u8)
    }
    #[doc = "Bus Master 3 User Mode Access Control."]
    #[inline(always)]
    pub const fn set_m3um(&mut self, val: super::vals::RgdaacM3um) {
        self.0 = (self.0 & !(0x07 << 18usize)) | (((val.to_bits() as u32) & 0x07) << 18usize);
    }
    #[doc = "Bus Master 3 Supervisor Mode Access Control."]
    #[must_use]
    #[inline(always)]
    pub const fn m3sm(&self) -> super::vals::RgdaacM3sm {
        let val = (self.0 >> 21usize) & 0x03;
        super::vals::RgdaacM3sm::from_bits(val as u8)
    }
    #[doc = "Bus Master 3 Supervisor Mode Access Control."]
    #[inline(always)]
    pub const fn set_m3sm(&mut self, val: super::vals::RgdaacM3sm) {
        self.0 = (self.0 & !(0x03 << 21usize)) | (((val.to_bits() as u32) & 0x03) << 21usize);
    }
    #[doc = "Bus Master 3 Process Identifier Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn m3pe(&self) -> bool {
        let val = (self.0 >> 23usize) & 0x01;
        val != 0
    }
    #[doc = "Bus Master 3 Process Identifier Enable."]
    #[inline(always)]
    pub const fn set_m3pe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
    }
    #[doc = "Bus Master 4 Write Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn m4we(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Bus Master 4 Write Enable."]
    #[inline(always)]
    pub const fn set_m4we(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "Bus Master 4 Read Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn m4re(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Bus Master 4 Read Enable."]
    #[inline(always)]
    pub const fn set_m4re(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "Bus Master 5 Write Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn m5we(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Bus Master 5 Write Enable."]
    #[inline(always)]
    pub const fn set_m5we(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "Bus Master 5 Read Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn m5re(&self) -> bool {
        let val = (self.0 >> 27usize) & 0x01;
        val != 0
    }
    #[doc = "Bus Master 5 Read Enable."]
    #[inline(always)]
    pub const fn set_m5re(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
    }
    #[doc = "Bus Master 6 Write Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn m6we(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "Bus Master 6 Write Enable."]
    #[inline(always)]
    pub const fn set_m6we(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
    #[doc = "Bus Master 6 Read Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn m6re(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Bus Master 6 Read Enable."]
    #[inline(always)]
    pub const fn set_m6re(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Bus Master 7 Write Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn m7we(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Bus Master 7 Write Enable."]
    #[inline(always)]
    pub const fn set_m7we(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "Bus Master 7 Read Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn m7re(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Bus Master 7 Read Enable."]
    #[inline(always)]
    pub const fn set_m7re(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Rgdaac {
    #[inline(always)]
    fn default() -> Rgdaac {
        Rgdaac(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Rgdaac {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Rgdaac")
            .field("m0um", &self.m0um())
            .field("m0sm", &self.m0sm())
            .field("m0pe", &self.m0pe())
            .field("m1um", &self.m1um())
            .field("m1sm", &self.m1sm())
            .field("m1pe", &self.m1pe())
            .field("m2um", &self.m2um())
            .field("m2sm", &self.m2sm())
            .field("m2pe", &self.m2pe())
            .field("m3um", &self.m3um())
            .field("m3sm", &self.m3sm())
            .field("m3pe", &self.m3pe())
            .field("m4we", &self.m4we())
            .field("m4re", &self.m4re())
            .field("m5we", &self.m5we())
            .field("m5re", &self.m5re())
            .field("m6we", &self.m6we())
            .field("m6re", &self.m6re())
            .field("m7we", &self.m7we())
            .field("m7re", &self.m7re())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Rgdaac {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Rgdaac {{ m0um: {=u8:?}, m0sm: {=u8:?}, m0pe: {=bool:?}, m1um: {=u8:?}, m1sm: {=u8:?}, m1pe: {=bool:?}, m2um: {=u8:?}, m2sm: {=u8:?}, m2pe: {=bool:?}, m3um: {:?}, m3sm: {:?}, m3pe: {=bool:?}, m4we: {=bool:?}, m4re: {=bool:?}, m5we: {=bool:?}, m5re: {=bool:?}, m6we: {=bool:?}, m6re: {=bool:?}, m7we: {=bool:?}, m7re: {=bool:?} }}",
            self.m0um(),
            self.m0sm(),
            self.m0pe(),
            self.m1um(),
            self.m1sm(),
            self.m1pe(),
            self.m2um(),
            self.m2sm(),
            self.m2pe(),
            self.m3um(),
            self.m3sm(),
            self.m3pe(),
            self.m4we(),
            self.m4re(),
            self.m5we(),
            self.m5re(),
            self.m6we(),
            self.m6re(),
            self.m7we(),
            self.m7re()
        )
    }
}
