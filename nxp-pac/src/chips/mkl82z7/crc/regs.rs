#[doc = "CRC_CRCH register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Crch(pub u16);
impl Crch {
    #[doc = "CRCH stores the high 16 bits of the 16/32 bit CRC."]
    #[must_use]
    #[inline(always)]
    pub const fn crch(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "CRCH stores the high 16 bits of the 16/32 bit CRC."]
    #[inline(always)]
    pub const fn set_crch(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u16) & 0xffff) << 0usize);
    }
}
impl Default for Crch {
    #[inline(always)]
    fn default() -> Crch {
        Crch(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Crch {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Crch").field("crch", &self.crch()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Crch {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Crch {{ crch: {=u16:?} }}", self.crch())
    }
}
#[doc = "CRC_CRCHL register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Crchl(pub u8);
impl Crchl {
    #[doc = "CRCHL stores the third 8 bits of the 32 bit CRC."]
    #[must_use]
    #[inline(always)]
    pub const fn crchl(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "CRCHL stores the third 8 bits of the 32 bit CRC."]
    #[inline(always)]
    pub const fn set_crchl(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u8) & 0xff) << 0usize);
    }
}
impl Default for Crchl {
    #[inline(always)]
    fn default() -> Crchl {
        Crchl(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Crchl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Crchl")
            .field("crchl", &self.crchl())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Crchl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Crchl {{ crchl: {=u8:?} }}", self.crchl())
    }
}
#[doc = "CRC_CRCHU register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Crchu(pub u8);
impl Crchu {
    #[doc = "CRCHU stores the fourth 8 bits of the 32 bit CRC."]
    #[must_use]
    #[inline(always)]
    pub const fn crchu(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "CRCHU stores the fourth 8 bits of the 32 bit CRC."]
    #[inline(always)]
    pub const fn set_crchu(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u8) & 0xff) << 0usize);
    }
}
impl Default for Crchu {
    #[inline(always)]
    fn default() -> Crchu {
        Crchu(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Crchu {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Crchu")
            .field("crchu", &self.crchu())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Crchu {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Crchu {{ crchu: {=u8:?} }}", self.crchu())
    }
}
#[doc = "CRC_CRCL register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Crcl(pub u16);
impl Crcl {
    #[doc = "CRCL stores the lower 16 bits of the 16/32 bit CRC."]
    #[must_use]
    #[inline(always)]
    pub const fn crcl(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "CRCL stores the lower 16 bits of the 16/32 bit CRC."]
    #[inline(always)]
    pub const fn set_crcl(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u16) & 0xffff) << 0usize);
    }
}
impl Default for Crcl {
    #[inline(always)]
    fn default() -> Crcl {
        Crcl(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Crcl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Crcl").field("crcl", &self.crcl()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Crcl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Crcl {{ crcl: {=u16:?} }}", self.crcl())
    }
}
#[doc = "CRC_CRCLL register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Crcll(pub u8);
impl Crcll {
    #[doc = "CRCLL stores the first 8 bits of the 32 bit CRC."]
    #[must_use]
    #[inline(always)]
    pub const fn crcll(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "CRCLL stores the first 8 bits of the 32 bit CRC."]
    #[inline(always)]
    pub const fn set_crcll(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u8) & 0xff) << 0usize);
    }
}
impl Default for Crcll {
    #[inline(always)]
    fn default() -> Crcll {
        Crcll(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Crcll {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Crcll")
            .field("crcll", &self.crcll())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Crcll {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Crcll {{ crcll: {=u8:?} }}", self.crcll())
    }
}
#[doc = "CRC_CRCLU register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Crclu(pub u8);
impl Crclu {
    #[doc = "CRCLL stores the second 8 bits of the 32 bit CRC."]
    #[must_use]
    #[inline(always)]
    pub const fn crclu(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "CRCLL stores the second 8 bits of the 32 bit CRC."]
    #[inline(always)]
    pub const fn set_crclu(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u8) & 0xff) << 0usize);
    }
}
impl Default for Crclu {
    #[inline(always)]
    fn default() -> Crclu {
        Crclu(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Crclu {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Crclu")
            .field("crclu", &self.crclu())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Crclu {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Crclu {{ crclu: {=u8:?} }}", self.crclu())
    }
}
#[doc = "CRC Control register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctrl(pub u32);
impl Ctrl {
    #[doc = "Width of CRC protocol."]
    #[must_use]
    #[inline(always)]
    pub const fn tcrc(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Width of CRC protocol."]
    #[inline(always)]
    pub const fn set_tcrc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "Write CRC Data Register As Seed."]
    #[must_use]
    #[inline(always)]
    pub const fn was(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Write CRC Data Register As Seed."]
    #[inline(always)]
    pub const fn set_was(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "Complement Read Of CRC Data Register."]
    #[must_use]
    #[inline(always)]
    pub const fn fxor(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Complement Read Of CRC Data Register."]
    #[inline(always)]
    pub const fn set_fxor(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "Type Of Transpose For Read."]
    #[must_use]
    #[inline(always)]
    pub const fn totr(&self) -> super::vals::CtrlTotr {
        let val = (self.0 >> 28usize) & 0x03;
        super::vals::CtrlTotr::from_bits(val as u8)
    }
    #[doc = "Type Of Transpose For Read."]
    #[inline(always)]
    pub const fn set_totr(&mut self, val: super::vals::CtrlTotr) {
        self.0 = (self.0 & !(0x03 << 28usize)) | (((val.to_bits() as u32) & 0x03) << 28usize);
    }
    #[doc = "Type Of Transpose For Writes."]
    #[must_use]
    #[inline(always)]
    pub const fn tot(&self) -> super::vals::CtrlTot {
        let val = (self.0 >> 30usize) & 0x03;
        super::vals::CtrlTot::from_bits(val as u8)
    }
    #[doc = "Type Of Transpose For Writes."]
    #[inline(always)]
    pub const fn set_tot(&mut self, val: super::vals::CtrlTot) {
        self.0 = (self.0 & !(0x03 << 30usize)) | (((val.to_bits() as u32) & 0x03) << 30usize);
    }
}
impl Default for Ctrl {
    #[inline(always)]
    fn default() -> Ctrl {
        Ctrl(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ctrl")
            .field("tcrc", &self.tcrc())
            .field("was", &self.was())
            .field("fxor", &self.fxor())
            .field("totr", &self.totr())
            .field("tot", &self.tot())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ctrl {{ tcrc: {=bool:?}, was: {=bool:?}, fxor: {=bool:?}, totr: {:?}, tot: {:?} }}",
            self.tcrc(),
            self.was(),
            self.fxor(),
            self.totr(),
            self.tot()
        )
    }
}
#[doc = "CRC_CTRLHU register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctrlhu(pub u8);
impl Ctrlhu {
    #[doc = "no description available."]
    #[must_use]
    #[inline(always)]
    pub const fn tcrc(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "no description available."]
    #[inline(always)]
    pub const fn set_tcrc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "no description available."]
    #[must_use]
    #[inline(always)]
    pub const fn was(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "no description available."]
    #[inline(always)]
    pub const fn set_was(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u8) & 0x01) << 1usize);
    }
    #[doc = "no description available."]
    #[must_use]
    #[inline(always)]
    pub const fn fxor(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "no description available."]
    #[inline(always)]
    pub const fn set_fxor(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u8) & 0x01) << 2usize);
    }
    #[doc = "no description available."]
    #[must_use]
    #[inline(always)]
    pub const fn totr(&self) -> super::vals::CtrlhuTotr {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::CtrlhuTotr::from_bits(val as u8)
    }
    #[doc = "no description available."]
    #[inline(always)]
    pub const fn set_totr(&mut self, val: super::vals::CtrlhuTotr) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u8) & 0x03) << 4usize);
    }
    #[doc = "no description available."]
    #[must_use]
    #[inline(always)]
    pub const fn tot(&self) -> super::vals::CtrlhuTot {
        let val = (self.0 >> 6usize) & 0x03;
        super::vals::CtrlhuTot::from_bits(val as u8)
    }
    #[doc = "no description available."]
    #[inline(always)]
    pub const fn set_tot(&mut self, val: super::vals::CtrlhuTot) {
        self.0 = (self.0 & !(0x03 << 6usize)) | (((val.to_bits() as u8) & 0x03) << 6usize);
    }
}
impl Default for Ctrlhu {
    #[inline(always)]
    fn default() -> Ctrlhu {
        Ctrlhu(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ctrlhu {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ctrlhu")
            .field("tcrc", &self.tcrc())
            .field("was", &self.was())
            .field("fxor", &self.fxor())
            .field("totr", &self.totr())
            .field("tot", &self.tot())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ctrlhu {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ctrlhu {{ tcrc: {=bool:?}, was: {=bool:?}, fxor: {=bool:?}, totr: {:?}, tot: {:?} }}",
            self.tcrc(),
            self.was(),
            self.fxor(),
            self.totr(),
            self.tot()
        )
    }
}
#[doc = "CRC Data register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Data(pub u32);
impl Data {
    #[doc = "CRC Low Lower Byte."]
    #[must_use]
    #[inline(always)]
    pub const fn ll(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "CRC Low Lower Byte."]
    #[inline(always)]
    pub const fn set_ll(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "CRC Low Upper Byte."]
    #[must_use]
    #[inline(always)]
    pub const fn lu(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0xff;
        val as u8
    }
    #[doc = "CRC Low Upper Byte."]
    #[inline(always)]
    pub const fn set_lu(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
    }
    #[doc = "CRC High Lower Byte."]
    #[must_use]
    #[inline(always)]
    pub const fn hl(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0xff;
        val as u8
    }
    #[doc = "CRC High Lower Byte."]
    #[inline(always)]
    pub const fn set_hl(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
    }
    #[doc = "CRC High Upper Byte."]
    #[must_use]
    #[inline(always)]
    pub const fn hu(&self) -> u8 {
        let val = (self.0 >> 24usize) & 0xff;
        val as u8
    }
    #[doc = "CRC High Upper Byte."]
    #[inline(always)]
    pub const fn set_hu(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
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
            .field("ll", &self.ll())
            .field("lu", &self.lu())
            .field("hl", &self.hl())
            .field("hu", &self.hu())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Data {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Data {{ ll: {=u8:?}, lu: {=u8:?}, hl: {=u8:?}, hu: {=u8:?} }}",
            self.ll(),
            self.lu(),
            self.hl(),
            self.hu()
        )
    }
}
#[doc = "CRC Polynomial register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Gpoly(pub u32);
impl Gpoly {
    #[doc = "Low Polynominal Half-word."]
    #[must_use]
    #[inline(always)]
    pub const fn low(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Low Polynominal Half-word."]
    #[inline(always)]
    pub const fn set_low(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
    #[doc = "High Polynominal Half-word."]
    #[must_use]
    #[inline(always)]
    pub const fn high(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0xffff;
        val as u16
    }
    #[doc = "High Polynominal Half-word."]
    #[inline(always)]
    pub const fn set_high(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
    }
}
impl Default for Gpoly {
    #[inline(always)]
    fn default() -> Gpoly {
        Gpoly(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Gpoly {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Gpoly")
            .field("low", &self.low())
            .field("high", &self.high())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Gpoly {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Gpoly {{ low: {=u16:?}, high: {=u16:?} }}",
            self.low(),
            self.high()
        )
    }
}
#[doc = "CRC_GPOLYH register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Gpolyh(pub u16);
impl Gpolyh {
    #[doc = "POLYH stores the high 16 bits of the 16/32 bit CRC polynomial value."]
    #[must_use]
    #[inline(always)]
    pub const fn gpolyh(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "POLYH stores the high 16 bits of the 16/32 bit CRC polynomial value."]
    #[inline(always)]
    pub const fn set_gpolyh(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u16) & 0xffff) << 0usize);
    }
}
impl Default for Gpolyh {
    #[inline(always)]
    fn default() -> Gpolyh {
        Gpolyh(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Gpolyh {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Gpolyh")
            .field("gpolyh", &self.gpolyh())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Gpolyh {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Gpolyh {{ gpolyh: {=u16:?} }}", self.gpolyh())
    }
}
#[doc = "CRC_GPOLYHL register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Gpolyhl(pub u8);
impl Gpolyhl {
    #[doc = "POLYHL stores the third 8 bits of the 32 bit CRC."]
    #[must_use]
    #[inline(always)]
    pub const fn gpolyhl(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "POLYHL stores the third 8 bits of the 32 bit CRC."]
    #[inline(always)]
    pub const fn set_gpolyhl(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u8) & 0xff) << 0usize);
    }
}
impl Default for Gpolyhl {
    #[inline(always)]
    fn default() -> Gpolyhl {
        Gpolyhl(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Gpolyhl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Gpolyhl")
            .field("gpolyhl", &self.gpolyhl())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Gpolyhl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Gpolyhl {{ gpolyhl: {=u8:?} }}", self.gpolyhl())
    }
}
#[doc = "CRC_GPOLYHU register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Gpolyhu(pub u8);
impl Gpolyhu {
    #[doc = "POLYHU stores the fourth 8 bits of the 32 bit CRC."]
    #[must_use]
    #[inline(always)]
    pub const fn gpolyhu(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "POLYHU stores the fourth 8 bits of the 32 bit CRC."]
    #[inline(always)]
    pub const fn set_gpolyhu(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u8) & 0xff) << 0usize);
    }
}
impl Default for Gpolyhu {
    #[inline(always)]
    fn default() -> Gpolyhu {
        Gpolyhu(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Gpolyhu {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Gpolyhu")
            .field("gpolyhu", &self.gpolyhu())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Gpolyhu {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Gpolyhu {{ gpolyhu: {=u8:?} }}", self.gpolyhu())
    }
}
#[doc = "CRC_GPOLYL register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Gpolyl(pub u16);
impl Gpolyl {
    #[doc = "POLYL stores the lower 16 bits of the 16/32 bit CRC polynomial value."]
    #[must_use]
    #[inline(always)]
    pub const fn gpolyl(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "POLYL stores the lower 16 bits of the 16/32 bit CRC polynomial value."]
    #[inline(always)]
    pub const fn set_gpolyl(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u16) & 0xffff) << 0usize);
    }
}
impl Default for Gpolyl {
    #[inline(always)]
    fn default() -> Gpolyl {
        Gpolyl(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Gpolyl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Gpolyl")
            .field("gpolyl", &self.gpolyl())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Gpolyl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Gpolyl {{ gpolyl: {=u16:?} }}", self.gpolyl())
    }
}
#[doc = "CRC_GPOLYLL register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Gpolyll(pub u8);
impl Gpolyll {
    #[doc = "POLYLL stores the first 8 bits of the 32 bit CRC."]
    #[must_use]
    #[inline(always)]
    pub const fn gpolyll(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "POLYLL stores the first 8 bits of the 32 bit CRC."]
    #[inline(always)]
    pub const fn set_gpolyll(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u8) & 0xff) << 0usize);
    }
}
impl Default for Gpolyll {
    #[inline(always)]
    fn default() -> Gpolyll {
        Gpolyll(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Gpolyll {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Gpolyll")
            .field("gpolyll", &self.gpolyll())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Gpolyll {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Gpolyll {{ gpolyll: {=u8:?} }}", self.gpolyll())
    }
}
#[doc = "CRC_GPOLYLU register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Gpolylu(pub u8);
impl Gpolylu {
    #[doc = "POLYLL stores the second 8 bits of the 32 bit CRC."]
    #[must_use]
    #[inline(always)]
    pub const fn gpolylu(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "POLYLL stores the second 8 bits of the 32 bit CRC."]
    #[inline(always)]
    pub const fn set_gpolylu(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u8) & 0xff) << 0usize);
    }
}
impl Default for Gpolylu {
    #[inline(always)]
    fn default() -> Gpolylu {
        Gpolylu(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Gpolylu {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Gpolylu")
            .field("gpolylu", &self.gpolylu())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Gpolylu {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Gpolylu {{ gpolylu: {=u8:?} }}", self.gpolylu())
    }
}
