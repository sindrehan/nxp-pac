#[doc = "Port Clear Output Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pcor(pub u32);
impl Pcor {
    #[doc = "Port Clear Output"]
    #[must_use]
    #[inline(always)]
    pub const fn ptco(&self, n: usize) -> bool {
        assert!(n < 32usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Port Clear Output"]
    #[inline(always)]
    pub const fn set_ptco(&mut self, n: usize, val: bool) {
        assert!(n < 32usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Pcor {
    #[inline(always)]
    fn default() -> Pcor {
        Pcor(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Pcor {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pcor")
            .field("ptco[0]", &self.ptco(0usize))
            .field("ptco[1]", &self.ptco(1usize))
            .field("ptco[2]", &self.ptco(2usize))
            .field("ptco[3]", &self.ptco(3usize))
            .field("ptco[4]", &self.ptco(4usize))
            .field("ptco[5]", &self.ptco(5usize))
            .field("ptco[6]", &self.ptco(6usize))
            .field("ptco[7]", &self.ptco(7usize))
            .field("ptco[8]", &self.ptco(8usize))
            .field("ptco[9]", &self.ptco(9usize))
            .field("ptco[10]", &self.ptco(10usize))
            .field("ptco[11]", &self.ptco(11usize))
            .field("ptco[12]", &self.ptco(12usize))
            .field("ptco[13]", &self.ptco(13usize))
            .field("ptco[14]", &self.ptco(14usize))
            .field("ptco[15]", &self.ptco(15usize))
            .field("ptco[16]", &self.ptco(16usize))
            .field("ptco[17]", &self.ptco(17usize))
            .field("ptco[18]", &self.ptco(18usize))
            .field("ptco[19]", &self.ptco(19usize))
            .field("ptco[20]", &self.ptco(20usize))
            .field("ptco[21]", &self.ptco(21usize))
            .field("ptco[22]", &self.ptco(22usize))
            .field("ptco[23]", &self.ptco(23usize))
            .field("ptco[24]", &self.ptco(24usize))
            .field("ptco[25]", &self.ptco(25usize))
            .field("ptco[26]", &self.ptco(26usize))
            .field("ptco[27]", &self.ptco(27usize))
            .field("ptco[28]", &self.ptco(28usize))
            .field("ptco[29]", &self.ptco(29usize))
            .field("ptco[30]", &self.ptco(30usize))
            .field("ptco[31]", &self.ptco(31usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pcor {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pcor {{ ptco[0]: {=bool:?}, ptco[1]: {=bool:?}, ptco[2]: {=bool:?}, ptco[3]: {=bool:?}, ptco[4]: {=bool:?}, ptco[5]: {=bool:?}, ptco[6]: {=bool:?}, ptco[7]: {=bool:?}, ptco[8]: {=bool:?}, ptco[9]: {=bool:?}, ptco[10]: {=bool:?}, ptco[11]: {=bool:?}, ptco[12]: {=bool:?}, ptco[13]: {=bool:?}, ptco[14]: {=bool:?}, ptco[15]: {=bool:?}, ptco[16]: {=bool:?}, ptco[17]: {=bool:?}, ptco[18]: {=bool:?}, ptco[19]: {=bool:?}, ptco[20]: {=bool:?}, ptco[21]: {=bool:?}, ptco[22]: {=bool:?}, ptco[23]: {=bool:?}, ptco[24]: {=bool:?}, ptco[25]: {=bool:?}, ptco[26]: {=bool:?}, ptco[27]: {=bool:?}, ptco[28]: {=bool:?}, ptco[29]: {=bool:?}, ptco[30]: {=bool:?}, ptco[31]: {=bool:?} }}",
            self.ptco(0usize),
            self.ptco(1usize),
            self.ptco(2usize),
            self.ptco(3usize),
            self.ptco(4usize),
            self.ptco(5usize),
            self.ptco(6usize),
            self.ptco(7usize),
            self.ptco(8usize),
            self.ptco(9usize),
            self.ptco(10usize),
            self.ptco(11usize),
            self.ptco(12usize),
            self.ptco(13usize),
            self.ptco(14usize),
            self.ptco(15usize),
            self.ptco(16usize),
            self.ptco(17usize),
            self.ptco(18usize),
            self.ptco(19usize),
            self.ptco(20usize),
            self.ptco(21usize),
            self.ptco(22usize),
            self.ptco(23usize),
            self.ptco(24usize),
            self.ptco(25usize),
            self.ptco(26usize),
            self.ptco(27usize),
            self.ptco(28usize),
            self.ptco(29usize),
            self.ptco(30usize),
            self.ptco(31usize)
        )
    }
}
#[doc = "Port Data Direction Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pddr(pub u32);
impl Pddr {
    #[doc = "Port Data Direction"]
    #[must_use]
    #[inline(always)]
    pub const fn pdd(&self, n: usize) -> bool {
        assert!(n < 32usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Port Data Direction"]
    #[inline(always)]
    pub const fn set_pdd(&mut self, n: usize, val: bool) {
        assert!(n < 32usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Pddr {
    #[inline(always)]
    fn default() -> Pddr {
        Pddr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Pddr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pddr")
            .field("pdd[0]", &self.pdd(0usize))
            .field("pdd[1]", &self.pdd(1usize))
            .field("pdd[2]", &self.pdd(2usize))
            .field("pdd[3]", &self.pdd(3usize))
            .field("pdd[4]", &self.pdd(4usize))
            .field("pdd[5]", &self.pdd(5usize))
            .field("pdd[6]", &self.pdd(6usize))
            .field("pdd[7]", &self.pdd(7usize))
            .field("pdd[8]", &self.pdd(8usize))
            .field("pdd[9]", &self.pdd(9usize))
            .field("pdd[10]", &self.pdd(10usize))
            .field("pdd[11]", &self.pdd(11usize))
            .field("pdd[12]", &self.pdd(12usize))
            .field("pdd[13]", &self.pdd(13usize))
            .field("pdd[14]", &self.pdd(14usize))
            .field("pdd[15]", &self.pdd(15usize))
            .field("pdd[16]", &self.pdd(16usize))
            .field("pdd[17]", &self.pdd(17usize))
            .field("pdd[18]", &self.pdd(18usize))
            .field("pdd[19]", &self.pdd(19usize))
            .field("pdd[20]", &self.pdd(20usize))
            .field("pdd[21]", &self.pdd(21usize))
            .field("pdd[22]", &self.pdd(22usize))
            .field("pdd[23]", &self.pdd(23usize))
            .field("pdd[24]", &self.pdd(24usize))
            .field("pdd[25]", &self.pdd(25usize))
            .field("pdd[26]", &self.pdd(26usize))
            .field("pdd[27]", &self.pdd(27usize))
            .field("pdd[28]", &self.pdd(28usize))
            .field("pdd[29]", &self.pdd(29usize))
            .field("pdd[30]", &self.pdd(30usize))
            .field("pdd[31]", &self.pdd(31usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pddr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pddr {{ pdd[0]: {=bool:?}, pdd[1]: {=bool:?}, pdd[2]: {=bool:?}, pdd[3]: {=bool:?}, pdd[4]: {=bool:?}, pdd[5]: {=bool:?}, pdd[6]: {=bool:?}, pdd[7]: {=bool:?}, pdd[8]: {=bool:?}, pdd[9]: {=bool:?}, pdd[10]: {=bool:?}, pdd[11]: {=bool:?}, pdd[12]: {=bool:?}, pdd[13]: {=bool:?}, pdd[14]: {=bool:?}, pdd[15]: {=bool:?}, pdd[16]: {=bool:?}, pdd[17]: {=bool:?}, pdd[18]: {=bool:?}, pdd[19]: {=bool:?}, pdd[20]: {=bool:?}, pdd[21]: {=bool:?}, pdd[22]: {=bool:?}, pdd[23]: {=bool:?}, pdd[24]: {=bool:?}, pdd[25]: {=bool:?}, pdd[26]: {=bool:?}, pdd[27]: {=bool:?}, pdd[28]: {=bool:?}, pdd[29]: {=bool:?}, pdd[30]: {=bool:?}, pdd[31]: {=bool:?} }}",
            self.pdd(0usize),
            self.pdd(1usize),
            self.pdd(2usize),
            self.pdd(3usize),
            self.pdd(4usize),
            self.pdd(5usize),
            self.pdd(6usize),
            self.pdd(7usize),
            self.pdd(8usize),
            self.pdd(9usize),
            self.pdd(10usize),
            self.pdd(11usize),
            self.pdd(12usize),
            self.pdd(13usize),
            self.pdd(14usize),
            self.pdd(15usize),
            self.pdd(16usize),
            self.pdd(17usize),
            self.pdd(18usize),
            self.pdd(19usize),
            self.pdd(20usize),
            self.pdd(21usize),
            self.pdd(22usize),
            self.pdd(23usize),
            self.pdd(24usize),
            self.pdd(25usize),
            self.pdd(26usize),
            self.pdd(27usize),
            self.pdd(28usize),
            self.pdd(29usize),
            self.pdd(30usize),
            self.pdd(31usize)
        )
    }
}
#[doc = "Port Data Input Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pdir(pub u32);
impl Pdir {
    #[doc = "Port Data Input"]
    #[must_use]
    #[inline(always)]
    pub const fn pdi(&self, n: usize) -> bool {
        assert!(n < 32usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Port Data Input"]
    #[inline(always)]
    pub const fn set_pdi(&mut self, n: usize, val: bool) {
        assert!(n < 32usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Pdir {
    #[inline(always)]
    fn default() -> Pdir {
        Pdir(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Pdir {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pdir")
            .field("pdi[0]", &self.pdi(0usize))
            .field("pdi[1]", &self.pdi(1usize))
            .field("pdi[2]", &self.pdi(2usize))
            .field("pdi[3]", &self.pdi(3usize))
            .field("pdi[4]", &self.pdi(4usize))
            .field("pdi[5]", &self.pdi(5usize))
            .field("pdi[6]", &self.pdi(6usize))
            .field("pdi[7]", &self.pdi(7usize))
            .field("pdi[8]", &self.pdi(8usize))
            .field("pdi[9]", &self.pdi(9usize))
            .field("pdi[10]", &self.pdi(10usize))
            .field("pdi[11]", &self.pdi(11usize))
            .field("pdi[12]", &self.pdi(12usize))
            .field("pdi[13]", &self.pdi(13usize))
            .field("pdi[14]", &self.pdi(14usize))
            .field("pdi[15]", &self.pdi(15usize))
            .field("pdi[16]", &self.pdi(16usize))
            .field("pdi[17]", &self.pdi(17usize))
            .field("pdi[18]", &self.pdi(18usize))
            .field("pdi[19]", &self.pdi(19usize))
            .field("pdi[20]", &self.pdi(20usize))
            .field("pdi[21]", &self.pdi(21usize))
            .field("pdi[22]", &self.pdi(22usize))
            .field("pdi[23]", &self.pdi(23usize))
            .field("pdi[24]", &self.pdi(24usize))
            .field("pdi[25]", &self.pdi(25usize))
            .field("pdi[26]", &self.pdi(26usize))
            .field("pdi[27]", &self.pdi(27usize))
            .field("pdi[28]", &self.pdi(28usize))
            .field("pdi[29]", &self.pdi(29usize))
            .field("pdi[30]", &self.pdi(30usize))
            .field("pdi[31]", &self.pdi(31usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pdir {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pdir {{ pdi[0]: {=bool:?}, pdi[1]: {=bool:?}, pdi[2]: {=bool:?}, pdi[3]: {=bool:?}, pdi[4]: {=bool:?}, pdi[5]: {=bool:?}, pdi[6]: {=bool:?}, pdi[7]: {=bool:?}, pdi[8]: {=bool:?}, pdi[9]: {=bool:?}, pdi[10]: {=bool:?}, pdi[11]: {=bool:?}, pdi[12]: {=bool:?}, pdi[13]: {=bool:?}, pdi[14]: {=bool:?}, pdi[15]: {=bool:?}, pdi[16]: {=bool:?}, pdi[17]: {=bool:?}, pdi[18]: {=bool:?}, pdi[19]: {=bool:?}, pdi[20]: {=bool:?}, pdi[21]: {=bool:?}, pdi[22]: {=bool:?}, pdi[23]: {=bool:?}, pdi[24]: {=bool:?}, pdi[25]: {=bool:?}, pdi[26]: {=bool:?}, pdi[27]: {=bool:?}, pdi[28]: {=bool:?}, pdi[29]: {=bool:?}, pdi[30]: {=bool:?}, pdi[31]: {=bool:?} }}",
            self.pdi(0usize),
            self.pdi(1usize),
            self.pdi(2usize),
            self.pdi(3usize),
            self.pdi(4usize),
            self.pdi(5usize),
            self.pdi(6usize),
            self.pdi(7usize),
            self.pdi(8usize),
            self.pdi(9usize),
            self.pdi(10usize),
            self.pdi(11usize),
            self.pdi(12usize),
            self.pdi(13usize),
            self.pdi(14usize),
            self.pdi(15usize),
            self.pdi(16usize),
            self.pdi(17usize),
            self.pdi(18usize),
            self.pdi(19usize),
            self.pdi(20usize),
            self.pdi(21usize),
            self.pdi(22usize),
            self.pdi(23usize),
            self.pdi(24usize),
            self.pdi(25usize),
            self.pdi(26usize),
            self.pdi(27usize),
            self.pdi(28usize),
            self.pdi(29usize),
            self.pdi(30usize),
            self.pdi(31usize)
        )
    }
}
#[doc = "Port Data Output Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pdor(pub u32);
impl Pdor {
    #[doc = "Port Data Output"]
    #[must_use]
    #[inline(always)]
    pub const fn pdo(&self, n: usize) -> bool {
        assert!(n < 32usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Port Data Output"]
    #[inline(always)]
    pub const fn set_pdo(&mut self, n: usize, val: bool) {
        assert!(n < 32usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Pdor {
    #[inline(always)]
    fn default() -> Pdor {
        Pdor(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Pdor {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pdor")
            .field("pdo[0]", &self.pdo(0usize))
            .field("pdo[1]", &self.pdo(1usize))
            .field("pdo[2]", &self.pdo(2usize))
            .field("pdo[3]", &self.pdo(3usize))
            .field("pdo[4]", &self.pdo(4usize))
            .field("pdo[5]", &self.pdo(5usize))
            .field("pdo[6]", &self.pdo(6usize))
            .field("pdo[7]", &self.pdo(7usize))
            .field("pdo[8]", &self.pdo(8usize))
            .field("pdo[9]", &self.pdo(9usize))
            .field("pdo[10]", &self.pdo(10usize))
            .field("pdo[11]", &self.pdo(11usize))
            .field("pdo[12]", &self.pdo(12usize))
            .field("pdo[13]", &self.pdo(13usize))
            .field("pdo[14]", &self.pdo(14usize))
            .field("pdo[15]", &self.pdo(15usize))
            .field("pdo[16]", &self.pdo(16usize))
            .field("pdo[17]", &self.pdo(17usize))
            .field("pdo[18]", &self.pdo(18usize))
            .field("pdo[19]", &self.pdo(19usize))
            .field("pdo[20]", &self.pdo(20usize))
            .field("pdo[21]", &self.pdo(21usize))
            .field("pdo[22]", &self.pdo(22usize))
            .field("pdo[23]", &self.pdo(23usize))
            .field("pdo[24]", &self.pdo(24usize))
            .field("pdo[25]", &self.pdo(25usize))
            .field("pdo[26]", &self.pdo(26usize))
            .field("pdo[27]", &self.pdo(27usize))
            .field("pdo[28]", &self.pdo(28usize))
            .field("pdo[29]", &self.pdo(29usize))
            .field("pdo[30]", &self.pdo(30usize))
            .field("pdo[31]", &self.pdo(31usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pdor {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pdor {{ pdo[0]: {=bool:?}, pdo[1]: {=bool:?}, pdo[2]: {=bool:?}, pdo[3]: {=bool:?}, pdo[4]: {=bool:?}, pdo[5]: {=bool:?}, pdo[6]: {=bool:?}, pdo[7]: {=bool:?}, pdo[8]: {=bool:?}, pdo[9]: {=bool:?}, pdo[10]: {=bool:?}, pdo[11]: {=bool:?}, pdo[12]: {=bool:?}, pdo[13]: {=bool:?}, pdo[14]: {=bool:?}, pdo[15]: {=bool:?}, pdo[16]: {=bool:?}, pdo[17]: {=bool:?}, pdo[18]: {=bool:?}, pdo[19]: {=bool:?}, pdo[20]: {=bool:?}, pdo[21]: {=bool:?}, pdo[22]: {=bool:?}, pdo[23]: {=bool:?}, pdo[24]: {=bool:?}, pdo[25]: {=bool:?}, pdo[26]: {=bool:?}, pdo[27]: {=bool:?}, pdo[28]: {=bool:?}, pdo[29]: {=bool:?}, pdo[30]: {=bool:?}, pdo[31]: {=bool:?} }}",
            self.pdo(0usize),
            self.pdo(1usize),
            self.pdo(2usize),
            self.pdo(3usize),
            self.pdo(4usize),
            self.pdo(5usize),
            self.pdo(6usize),
            self.pdo(7usize),
            self.pdo(8usize),
            self.pdo(9usize),
            self.pdo(10usize),
            self.pdo(11usize),
            self.pdo(12usize),
            self.pdo(13usize),
            self.pdo(14usize),
            self.pdo(15usize),
            self.pdo(16usize),
            self.pdo(17usize),
            self.pdo(18usize),
            self.pdo(19usize),
            self.pdo(20usize),
            self.pdo(21usize),
            self.pdo(22usize),
            self.pdo(23usize),
            self.pdo(24usize),
            self.pdo(25usize),
            self.pdo(26usize),
            self.pdo(27usize),
            self.pdo(28usize),
            self.pdo(29usize),
            self.pdo(30usize),
            self.pdo(31usize)
        )
    }
}
#[doc = "Port Set Output Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Psor(pub u32);
impl Psor {
    #[doc = "Port Set Output"]
    #[must_use]
    #[inline(always)]
    pub const fn ptso(&self, n: usize) -> bool {
        assert!(n < 32usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Port Set Output"]
    #[inline(always)]
    pub const fn set_ptso(&mut self, n: usize, val: bool) {
        assert!(n < 32usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Psor {
    #[inline(always)]
    fn default() -> Psor {
        Psor(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Psor {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Psor")
            .field("ptso[0]", &self.ptso(0usize))
            .field("ptso[1]", &self.ptso(1usize))
            .field("ptso[2]", &self.ptso(2usize))
            .field("ptso[3]", &self.ptso(3usize))
            .field("ptso[4]", &self.ptso(4usize))
            .field("ptso[5]", &self.ptso(5usize))
            .field("ptso[6]", &self.ptso(6usize))
            .field("ptso[7]", &self.ptso(7usize))
            .field("ptso[8]", &self.ptso(8usize))
            .field("ptso[9]", &self.ptso(9usize))
            .field("ptso[10]", &self.ptso(10usize))
            .field("ptso[11]", &self.ptso(11usize))
            .field("ptso[12]", &self.ptso(12usize))
            .field("ptso[13]", &self.ptso(13usize))
            .field("ptso[14]", &self.ptso(14usize))
            .field("ptso[15]", &self.ptso(15usize))
            .field("ptso[16]", &self.ptso(16usize))
            .field("ptso[17]", &self.ptso(17usize))
            .field("ptso[18]", &self.ptso(18usize))
            .field("ptso[19]", &self.ptso(19usize))
            .field("ptso[20]", &self.ptso(20usize))
            .field("ptso[21]", &self.ptso(21usize))
            .field("ptso[22]", &self.ptso(22usize))
            .field("ptso[23]", &self.ptso(23usize))
            .field("ptso[24]", &self.ptso(24usize))
            .field("ptso[25]", &self.ptso(25usize))
            .field("ptso[26]", &self.ptso(26usize))
            .field("ptso[27]", &self.ptso(27usize))
            .field("ptso[28]", &self.ptso(28usize))
            .field("ptso[29]", &self.ptso(29usize))
            .field("ptso[30]", &self.ptso(30usize))
            .field("ptso[31]", &self.ptso(31usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Psor {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Psor {{ ptso[0]: {=bool:?}, ptso[1]: {=bool:?}, ptso[2]: {=bool:?}, ptso[3]: {=bool:?}, ptso[4]: {=bool:?}, ptso[5]: {=bool:?}, ptso[6]: {=bool:?}, ptso[7]: {=bool:?}, ptso[8]: {=bool:?}, ptso[9]: {=bool:?}, ptso[10]: {=bool:?}, ptso[11]: {=bool:?}, ptso[12]: {=bool:?}, ptso[13]: {=bool:?}, ptso[14]: {=bool:?}, ptso[15]: {=bool:?}, ptso[16]: {=bool:?}, ptso[17]: {=bool:?}, ptso[18]: {=bool:?}, ptso[19]: {=bool:?}, ptso[20]: {=bool:?}, ptso[21]: {=bool:?}, ptso[22]: {=bool:?}, ptso[23]: {=bool:?}, ptso[24]: {=bool:?}, ptso[25]: {=bool:?}, ptso[26]: {=bool:?}, ptso[27]: {=bool:?}, ptso[28]: {=bool:?}, ptso[29]: {=bool:?}, ptso[30]: {=bool:?}, ptso[31]: {=bool:?} }}",
            self.ptso(0usize),
            self.ptso(1usize),
            self.ptso(2usize),
            self.ptso(3usize),
            self.ptso(4usize),
            self.ptso(5usize),
            self.ptso(6usize),
            self.ptso(7usize),
            self.ptso(8usize),
            self.ptso(9usize),
            self.ptso(10usize),
            self.ptso(11usize),
            self.ptso(12usize),
            self.ptso(13usize),
            self.ptso(14usize),
            self.ptso(15usize),
            self.ptso(16usize),
            self.ptso(17usize),
            self.ptso(18usize),
            self.ptso(19usize),
            self.ptso(20usize),
            self.ptso(21usize),
            self.ptso(22usize),
            self.ptso(23usize),
            self.ptso(24usize),
            self.ptso(25usize),
            self.ptso(26usize),
            self.ptso(27usize),
            self.ptso(28usize),
            self.ptso(29usize),
            self.ptso(30usize),
            self.ptso(31usize)
        )
    }
}
#[doc = "Port Toggle Output Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ptor(pub u32);
impl Ptor {
    #[doc = "Port Toggle Output"]
    #[must_use]
    #[inline(always)]
    pub const fn ptto(&self, n: usize) -> bool {
        assert!(n < 32usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Port Toggle Output"]
    #[inline(always)]
    pub const fn set_ptto(&mut self, n: usize, val: bool) {
        assert!(n < 32usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Ptor {
    #[inline(always)]
    fn default() -> Ptor {
        Ptor(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ptor {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ptor")
            .field("ptto[0]", &self.ptto(0usize))
            .field("ptto[1]", &self.ptto(1usize))
            .field("ptto[2]", &self.ptto(2usize))
            .field("ptto[3]", &self.ptto(3usize))
            .field("ptto[4]", &self.ptto(4usize))
            .field("ptto[5]", &self.ptto(5usize))
            .field("ptto[6]", &self.ptto(6usize))
            .field("ptto[7]", &self.ptto(7usize))
            .field("ptto[8]", &self.ptto(8usize))
            .field("ptto[9]", &self.ptto(9usize))
            .field("ptto[10]", &self.ptto(10usize))
            .field("ptto[11]", &self.ptto(11usize))
            .field("ptto[12]", &self.ptto(12usize))
            .field("ptto[13]", &self.ptto(13usize))
            .field("ptto[14]", &self.ptto(14usize))
            .field("ptto[15]", &self.ptto(15usize))
            .field("ptto[16]", &self.ptto(16usize))
            .field("ptto[17]", &self.ptto(17usize))
            .field("ptto[18]", &self.ptto(18usize))
            .field("ptto[19]", &self.ptto(19usize))
            .field("ptto[20]", &self.ptto(20usize))
            .field("ptto[21]", &self.ptto(21usize))
            .field("ptto[22]", &self.ptto(22usize))
            .field("ptto[23]", &self.ptto(23usize))
            .field("ptto[24]", &self.ptto(24usize))
            .field("ptto[25]", &self.ptto(25usize))
            .field("ptto[26]", &self.ptto(26usize))
            .field("ptto[27]", &self.ptto(27usize))
            .field("ptto[28]", &self.ptto(28usize))
            .field("ptto[29]", &self.ptto(29usize))
            .field("ptto[30]", &self.ptto(30usize))
            .field("ptto[31]", &self.ptto(31usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ptor {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ptor {{ ptto[0]: {=bool:?}, ptto[1]: {=bool:?}, ptto[2]: {=bool:?}, ptto[3]: {=bool:?}, ptto[4]: {=bool:?}, ptto[5]: {=bool:?}, ptto[6]: {=bool:?}, ptto[7]: {=bool:?}, ptto[8]: {=bool:?}, ptto[9]: {=bool:?}, ptto[10]: {=bool:?}, ptto[11]: {=bool:?}, ptto[12]: {=bool:?}, ptto[13]: {=bool:?}, ptto[14]: {=bool:?}, ptto[15]: {=bool:?}, ptto[16]: {=bool:?}, ptto[17]: {=bool:?}, ptto[18]: {=bool:?}, ptto[19]: {=bool:?}, ptto[20]: {=bool:?}, ptto[21]: {=bool:?}, ptto[22]: {=bool:?}, ptto[23]: {=bool:?}, ptto[24]: {=bool:?}, ptto[25]: {=bool:?}, ptto[26]: {=bool:?}, ptto[27]: {=bool:?}, ptto[28]: {=bool:?}, ptto[29]: {=bool:?}, ptto[30]: {=bool:?}, ptto[31]: {=bool:?} }}",
            self.ptto(0usize),
            self.ptto(1usize),
            self.ptto(2usize),
            self.ptto(3usize),
            self.ptto(4usize),
            self.ptto(5usize),
            self.ptto(6usize),
            self.ptto(7usize),
            self.ptto(8usize),
            self.ptto(9usize),
            self.ptto(10usize),
            self.ptto(11usize),
            self.ptto(12usize),
            self.ptto(13usize),
            self.ptto(14usize),
            self.ptto(15usize),
            self.ptto(16usize),
            self.ptto(17usize),
            self.ptto(18usize),
            self.ptto(19usize),
            self.ptto(20usize),
            self.ptto(21usize),
            self.ptto(22usize),
            self.ptto(23usize),
            self.ptto(24usize),
            self.ptto(25usize),
            self.ptto(26usize),
            self.ptto(27usize),
            self.ptto(28usize),
            self.ptto(29usize),
            self.ptto(30usize),
            self.ptto(31usize)
        )
    }
}
