#[doc = "Global Interrupt Control High Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Gichr(pub u32);
impl Gichr {
    #[doc = "Global Interrupt Write Enable"]
    #[must_use]
    #[inline(always)]
    pub const fn giwe(&self, n: usize) -> bool {
        assert!(n < 16usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Global Interrupt Write Enable"]
    #[inline(always)]
    pub const fn set_giwe(&mut self, n: usize, val: bool) {
        assert!(n < 16usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Global Interrupt Write Data."]
    #[must_use]
    #[inline(always)]
    pub const fn giwd(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0xffff;
        val as u16
    }
    #[doc = "Global Interrupt Write Data."]
    #[inline(always)]
    pub const fn set_giwd(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
    }
}
impl Default for Gichr {
    #[inline(always)]
    fn default() -> Gichr {
        Gichr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Gichr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Gichr")
            .field("giwe[0]", &self.giwe(0usize))
            .field("giwe[1]", &self.giwe(1usize))
            .field("giwe[2]", &self.giwe(2usize))
            .field("giwe[3]", &self.giwe(3usize))
            .field("giwe[4]", &self.giwe(4usize))
            .field("giwe[5]", &self.giwe(5usize))
            .field("giwe[6]", &self.giwe(6usize))
            .field("giwe[7]", &self.giwe(7usize))
            .field("giwe[8]", &self.giwe(8usize))
            .field("giwe[9]", &self.giwe(9usize))
            .field("giwe[10]", &self.giwe(10usize))
            .field("giwe[11]", &self.giwe(11usize))
            .field("giwe[12]", &self.giwe(12usize))
            .field("giwe[13]", &self.giwe(13usize))
            .field("giwe[14]", &self.giwe(14usize))
            .field("giwe[15]", &self.giwe(15usize))
            .field("giwd", &self.giwd())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Gichr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Gichr {{ giwe[0]: {=bool:?}, giwe[1]: {=bool:?}, giwe[2]: {=bool:?}, giwe[3]: {=bool:?}, giwe[4]: {=bool:?}, giwe[5]: {=bool:?}, giwe[6]: {=bool:?}, giwe[7]: {=bool:?}, giwe[8]: {=bool:?}, giwe[9]: {=bool:?}, giwe[10]: {=bool:?}, giwe[11]: {=bool:?}, giwe[12]: {=bool:?}, giwe[13]: {=bool:?}, giwe[14]: {=bool:?}, giwe[15]: {=bool:?}, giwd: {=u16:?} }}",
            self.giwe(0usize),
            self.giwe(1usize),
            self.giwe(2usize),
            self.giwe(3usize),
            self.giwe(4usize),
            self.giwe(5usize),
            self.giwe(6usize),
            self.giwe(7usize),
            self.giwe(8usize),
            self.giwe(9usize),
            self.giwe(10usize),
            self.giwe(11usize),
            self.giwe(12usize),
            self.giwe(13usize),
            self.giwe(14usize),
            self.giwe(15usize),
            self.giwd()
        )
    }
}
#[doc = "Global Interrupt Control Low Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Giclr(pub u32);
impl Giclr {
    #[doc = "Global Interrupt Write Enable"]
    #[must_use]
    #[inline(always)]
    pub const fn giwe(&self, n: usize) -> bool {
        assert!(n < 16usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Global Interrupt Write Enable"]
    #[inline(always)]
    pub const fn set_giwe(&mut self, n: usize, val: bool) {
        assert!(n < 16usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Global Interrupt Write Data."]
    #[must_use]
    #[inline(always)]
    pub const fn giwd(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0xffff;
        val as u16
    }
    #[doc = "Global Interrupt Write Data."]
    #[inline(always)]
    pub const fn set_giwd(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
    }
}
impl Default for Giclr {
    #[inline(always)]
    fn default() -> Giclr {
        Giclr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Giclr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Giclr")
            .field("giwe[0]", &self.giwe(0usize))
            .field("giwe[1]", &self.giwe(1usize))
            .field("giwe[2]", &self.giwe(2usize))
            .field("giwe[3]", &self.giwe(3usize))
            .field("giwe[4]", &self.giwe(4usize))
            .field("giwe[5]", &self.giwe(5usize))
            .field("giwe[6]", &self.giwe(6usize))
            .field("giwe[7]", &self.giwe(7usize))
            .field("giwe[8]", &self.giwe(8usize))
            .field("giwe[9]", &self.giwe(9usize))
            .field("giwe[10]", &self.giwe(10usize))
            .field("giwe[11]", &self.giwe(11usize))
            .field("giwe[12]", &self.giwe(12usize))
            .field("giwe[13]", &self.giwe(13usize))
            .field("giwe[14]", &self.giwe(14usize))
            .field("giwe[15]", &self.giwe(15usize))
            .field("giwd", &self.giwd())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Giclr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Giclr {{ giwe[0]: {=bool:?}, giwe[1]: {=bool:?}, giwe[2]: {=bool:?}, giwe[3]: {=bool:?}, giwe[4]: {=bool:?}, giwe[5]: {=bool:?}, giwe[6]: {=bool:?}, giwe[7]: {=bool:?}, giwe[8]: {=bool:?}, giwe[9]: {=bool:?}, giwe[10]: {=bool:?}, giwe[11]: {=bool:?}, giwe[12]: {=bool:?}, giwe[13]: {=bool:?}, giwe[14]: {=bool:?}, giwe[15]: {=bool:?}, giwd: {=u16:?} }}",
            self.giwe(0usize),
            self.giwe(1usize),
            self.giwe(2usize),
            self.giwe(3usize),
            self.giwe(4usize),
            self.giwe(5usize),
            self.giwe(6usize),
            self.giwe(7usize),
            self.giwe(8usize),
            self.giwe(9usize),
            self.giwe(10usize),
            self.giwe(11usize),
            self.giwe(12usize),
            self.giwe(13usize),
            self.giwe(14usize),
            self.giwe(15usize),
            self.giwd()
        )
    }
}
#[doc = "Global Pin Control High Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Gpchr(pub u32);
impl Gpchr {
    #[doc = "Global Pin Write Data."]
    #[must_use]
    #[inline(always)]
    pub const fn gpwd(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Global Pin Write Data."]
    #[inline(always)]
    pub const fn set_gpwd(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
    #[doc = "Global Pin Write Enable"]
    #[must_use]
    #[inline(always)]
    pub const fn gpwe(&self, n: usize) -> bool {
        assert!(n < 16usize);
        let offs = 16usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Global Pin Write Enable"]
    #[inline(always)]
    pub const fn set_gpwe(&mut self, n: usize, val: bool) {
        assert!(n < 16usize);
        let offs = 16usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Gpchr {
    #[inline(always)]
    fn default() -> Gpchr {
        Gpchr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Gpchr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Gpchr")
            .field("gpwd", &self.gpwd())
            .field("gpwe[0]", &self.gpwe(0usize))
            .field("gpwe[1]", &self.gpwe(1usize))
            .field("gpwe[2]", &self.gpwe(2usize))
            .field("gpwe[3]", &self.gpwe(3usize))
            .field("gpwe[4]", &self.gpwe(4usize))
            .field("gpwe[5]", &self.gpwe(5usize))
            .field("gpwe[6]", &self.gpwe(6usize))
            .field("gpwe[7]", &self.gpwe(7usize))
            .field("gpwe[8]", &self.gpwe(8usize))
            .field("gpwe[9]", &self.gpwe(9usize))
            .field("gpwe[10]", &self.gpwe(10usize))
            .field("gpwe[11]", &self.gpwe(11usize))
            .field("gpwe[12]", &self.gpwe(12usize))
            .field("gpwe[13]", &self.gpwe(13usize))
            .field("gpwe[14]", &self.gpwe(14usize))
            .field("gpwe[15]", &self.gpwe(15usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Gpchr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Gpchr {{ gpwd: {=u16:?}, gpwe[0]: {=bool:?}, gpwe[1]: {=bool:?}, gpwe[2]: {=bool:?}, gpwe[3]: {=bool:?}, gpwe[4]: {=bool:?}, gpwe[5]: {=bool:?}, gpwe[6]: {=bool:?}, gpwe[7]: {=bool:?}, gpwe[8]: {=bool:?}, gpwe[9]: {=bool:?}, gpwe[10]: {=bool:?}, gpwe[11]: {=bool:?}, gpwe[12]: {=bool:?}, gpwe[13]: {=bool:?}, gpwe[14]: {=bool:?}, gpwe[15]: {=bool:?} }}",
            self.gpwd(),
            self.gpwe(0usize),
            self.gpwe(1usize),
            self.gpwe(2usize),
            self.gpwe(3usize),
            self.gpwe(4usize),
            self.gpwe(5usize),
            self.gpwe(6usize),
            self.gpwe(7usize),
            self.gpwe(8usize),
            self.gpwe(9usize),
            self.gpwe(10usize),
            self.gpwe(11usize),
            self.gpwe(12usize),
            self.gpwe(13usize),
            self.gpwe(14usize),
            self.gpwe(15usize)
        )
    }
}
#[doc = "Global Pin Control Low Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Gpclr(pub u32);
impl Gpclr {
    #[doc = "Global Pin Write Data."]
    #[must_use]
    #[inline(always)]
    pub const fn gpwd(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Global Pin Write Data."]
    #[inline(always)]
    pub const fn set_gpwd(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
    #[doc = "Global Pin Write Enable"]
    #[must_use]
    #[inline(always)]
    pub const fn gpwe(&self, n: usize) -> bool {
        assert!(n < 16usize);
        let offs = 16usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Global Pin Write Enable"]
    #[inline(always)]
    pub const fn set_gpwe(&mut self, n: usize, val: bool) {
        assert!(n < 16usize);
        let offs = 16usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Gpclr {
    #[inline(always)]
    fn default() -> Gpclr {
        Gpclr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Gpclr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Gpclr")
            .field("gpwd", &self.gpwd())
            .field("gpwe[0]", &self.gpwe(0usize))
            .field("gpwe[1]", &self.gpwe(1usize))
            .field("gpwe[2]", &self.gpwe(2usize))
            .field("gpwe[3]", &self.gpwe(3usize))
            .field("gpwe[4]", &self.gpwe(4usize))
            .field("gpwe[5]", &self.gpwe(5usize))
            .field("gpwe[6]", &self.gpwe(6usize))
            .field("gpwe[7]", &self.gpwe(7usize))
            .field("gpwe[8]", &self.gpwe(8usize))
            .field("gpwe[9]", &self.gpwe(9usize))
            .field("gpwe[10]", &self.gpwe(10usize))
            .field("gpwe[11]", &self.gpwe(11usize))
            .field("gpwe[12]", &self.gpwe(12usize))
            .field("gpwe[13]", &self.gpwe(13usize))
            .field("gpwe[14]", &self.gpwe(14usize))
            .field("gpwe[15]", &self.gpwe(15usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Gpclr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Gpclr {{ gpwd: {=u16:?}, gpwe[0]: {=bool:?}, gpwe[1]: {=bool:?}, gpwe[2]: {=bool:?}, gpwe[3]: {=bool:?}, gpwe[4]: {=bool:?}, gpwe[5]: {=bool:?}, gpwe[6]: {=bool:?}, gpwe[7]: {=bool:?}, gpwe[8]: {=bool:?}, gpwe[9]: {=bool:?}, gpwe[10]: {=bool:?}, gpwe[11]: {=bool:?}, gpwe[12]: {=bool:?}, gpwe[13]: {=bool:?}, gpwe[14]: {=bool:?}, gpwe[15]: {=bool:?} }}",
            self.gpwd(),
            self.gpwe(0usize),
            self.gpwe(1usize),
            self.gpwe(2usize),
            self.gpwe(3usize),
            self.gpwe(4usize),
            self.gpwe(5usize),
            self.gpwe(6usize),
            self.gpwe(7usize),
            self.gpwe(8usize),
            self.gpwe(9usize),
            self.gpwe(10usize),
            self.gpwe(11usize),
            self.gpwe(12usize),
            self.gpwe(13usize),
            self.gpwe(14usize),
            self.gpwe(15usize)
        )
    }
}
#[doc = "Interrupt Status Flag Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Isfr(pub u32);
impl Isfr {
    #[doc = "Interrupt Status Flag"]
    #[must_use]
    #[inline(always)]
    pub const fn isf(&self, n: usize) -> bool {
        assert!(n < 32usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Interrupt Status Flag"]
    #[inline(always)]
    pub const fn set_isf(&mut self, n: usize, val: bool) {
        assert!(n < 32usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Isfr {
    #[inline(always)]
    fn default() -> Isfr {
        Isfr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Isfr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Isfr")
            .field("isf[0]", &self.isf(0usize))
            .field("isf[1]", &self.isf(1usize))
            .field("isf[2]", &self.isf(2usize))
            .field("isf[3]", &self.isf(3usize))
            .field("isf[4]", &self.isf(4usize))
            .field("isf[5]", &self.isf(5usize))
            .field("isf[6]", &self.isf(6usize))
            .field("isf[7]", &self.isf(7usize))
            .field("isf[8]", &self.isf(8usize))
            .field("isf[9]", &self.isf(9usize))
            .field("isf[10]", &self.isf(10usize))
            .field("isf[11]", &self.isf(11usize))
            .field("isf[12]", &self.isf(12usize))
            .field("isf[13]", &self.isf(13usize))
            .field("isf[14]", &self.isf(14usize))
            .field("isf[15]", &self.isf(15usize))
            .field("isf[16]", &self.isf(16usize))
            .field("isf[17]", &self.isf(17usize))
            .field("isf[18]", &self.isf(18usize))
            .field("isf[19]", &self.isf(19usize))
            .field("isf[20]", &self.isf(20usize))
            .field("isf[21]", &self.isf(21usize))
            .field("isf[22]", &self.isf(22usize))
            .field("isf[23]", &self.isf(23usize))
            .field("isf[24]", &self.isf(24usize))
            .field("isf[25]", &self.isf(25usize))
            .field("isf[26]", &self.isf(26usize))
            .field("isf[27]", &self.isf(27usize))
            .field("isf[28]", &self.isf(28usize))
            .field("isf[29]", &self.isf(29usize))
            .field("isf[30]", &self.isf(30usize))
            .field("isf[31]", &self.isf(31usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Isfr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Isfr {{ isf[0]: {=bool:?}, isf[1]: {=bool:?}, isf[2]: {=bool:?}, isf[3]: {=bool:?}, isf[4]: {=bool:?}, isf[5]: {=bool:?}, isf[6]: {=bool:?}, isf[7]: {=bool:?}, isf[8]: {=bool:?}, isf[9]: {=bool:?}, isf[10]: {=bool:?}, isf[11]: {=bool:?}, isf[12]: {=bool:?}, isf[13]: {=bool:?}, isf[14]: {=bool:?}, isf[15]: {=bool:?}, isf[16]: {=bool:?}, isf[17]: {=bool:?}, isf[18]: {=bool:?}, isf[19]: {=bool:?}, isf[20]: {=bool:?}, isf[21]: {=bool:?}, isf[22]: {=bool:?}, isf[23]: {=bool:?}, isf[24]: {=bool:?}, isf[25]: {=bool:?}, isf[26]: {=bool:?}, isf[27]: {=bool:?}, isf[28]: {=bool:?}, isf[29]: {=bool:?}, isf[30]: {=bool:?}, isf[31]: {=bool:?} }}",
            self.isf(0usize),
            self.isf(1usize),
            self.isf(2usize),
            self.isf(3usize),
            self.isf(4usize),
            self.isf(5usize),
            self.isf(6usize),
            self.isf(7usize),
            self.isf(8usize),
            self.isf(9usize),
            self.isf(10usize),
            self.isf(11usize),
            self.isf(12usize),
            self.isf(13usize),
            self.isf(14usize),
            self.isf(15usize),
            self.isf(16usize),
            self.isf(17usize),
            self.isf(18usize),
            self.isf(19usize),
            self.isf(20usize),
            self.isf(21usize),
            self.isf(22usize),
            self.isf(23usize),
            self.isf(24usize),
            self.isf(25usize),
            self.isf(26usize),
            self.isf(27usize),
            self.isf(28usize),
            self.isf(29usize),
            self.isf(30usize),
            self.isf(31usize)
        )
    }
}
#[doc = "Pin Control Register n."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pcr(pub u32);
impl Pcr {
    #[doc = "Pull Select."]
    #[must_use]
    #[inline(always)]
    pub const fn ps(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Pull Select."]
    #[inline(always)]
    pub const fn set_ps(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Pull Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn pe(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Pull Enable."]
    #[inline(always)]
    pub const fn set_pe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Slew Rate Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn sre(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Slew Rate Enable."]
    #[inline(always)]
    pub const fn set_sre(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Passive Filter Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn pfe(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Passive Filter Enable."]
    #[inline(always)]
    pub const fn set_pfe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Open Drain Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn ode(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Open Drain Enable."]
    #[inline(always)]
    pub const fn set_ode(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Pin Mux Control."]
    #[must_use]
    #[inline(always)]
    pub const fn mux(&self) -> super::vals::Mux {
        let val = (self.0 >> 8usize) & 0x07;
        super::vals::Mux::from_bits(val as u8)
    }
    #[doc = "Pin Mux Control."]
    #[inline(always)]
    pub const fn set_mux(&mut self, val: super::vals::Mux) {
        self.0 = (self.0 & !(0x07 << 8usize)) | (((val.to_bits() as u32) & 0x07) << 8usize);
    }
    #[doc = "Lock Register."]
    #[must_use]
    #[inline(always)]
    pub const fn lk(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Lock Register."]
    #[inline(always)]
    pub const fn set_lk(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "Interrupt Configuration."]
    #[must_use]
    #[inline(always)]
    pub const fn irqc(&self) -> super::vals::Irqc {
        let val = (self.0 >> 16usize) & 0x0f;
        super::vals::Irqc::from_bits(val as u8)
    }
    #[doc = "Interrupt Configuration."]
    #[inline(always)]
    pub const fn set_irqc(&mut self, val: super::vals::Irqc) {
        self.0 = (self.0 & !(0x0f << 16usize)) | (((val.to_bits() as u32) & 0x0f) << 16usize);
    }
    #[doc = "Interrupt Status Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn isf(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Interrupt Status Flag."]
    #[inline(always)]
    pub const fn set_isf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
}
impl Default for Pcr {
    #[inline(always)]
    fn default() -> Pcr {
        Pcr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Pcr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pcr")
            .field("ps", &self.ps())
            .field("pe", &self.pe())
            .field("sre", &self.sre())
            .field("pfe", &self.pfe())
            .field("ode", &self.ode())
            .field("mux", &self.mux())
            .field("lk", &self.lk())
            .field("irqc", &self.irqc())
            .field("isf", &self.isf())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pcr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pcr {{ ps: {=bool:?}, pe: {=bool:?}, sre: {=bool:?}, pfe: {=bool:?}, ode: {=bool:?}, mux: {:?}, lk: {=bool:?}, irqc: {:?}, isf: {=bool:?} }}",
            self.ps(),
            self.pe(),
            self.sre(),
            self.pfe(),
            self.ode(),
            self.mux(),
            self.lk(),
            self.irqc(),
            self.isf()
        )
    }
}
