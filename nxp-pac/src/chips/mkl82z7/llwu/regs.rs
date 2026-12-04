#[doc = "LLWU Pin Filter 1 register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Filt(pub u8);
impl Filt {
    #[doc = "Filter Pin Select."]
    #[must_use]
    #[inline(always)]
    pub const fn filtsel(&self) -> super::vals::Filtsel {
        let val = (self.0 >> 0usize) & 0x1f;
        super::vals::Filtsel::from_bits(val as u8)
    }
    #[doc = "Filter Pin Select."]
    #[inline(always)]
    pub const fn set_filtsel(&mut self, val: super::vals::Filtsel) {
        self.0 = (self.0 & !(0x1f << 0usize)) | (((val.to_bits() as u8) & 0x1f) << 0usize);
    }
    #[doc = "Digital Filter On External Pin."]
    #[must_use]
    #[inline(always)]
    pub const fn filte(&self) -> super::vals::Filte {
        let val = (self.0 >> 5usize) & 0x03;
        super::vals::Filte::from_bits(val as u8)
    }
    #[doc = "Digital Filter On External Pin."]
    #[inline(always)]
    pub const fn set_filte(&mut self, val: super::vals::Filte) {
        self.0 = (self.0 & !(0x03 << 5usize)) | (((val.to_bits() as u8) & 0x03) << 5usize);
    }
    #[doc = "Filter Detect Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn filtf(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Filter Detect Flag."]
    #[inline(always)]
    pub const fn set_filtf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for Filt {
    #[inline(always)]
    fn default() -> Filt {
        Filt(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Filt {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Filt")
            .field("filtsel", &self.filtsel())
            .field("filte", &self.filte())
            .field("filtf", &self.filtf())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Filt {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Filt {{ filtsel: {:?}, filte: {:?}, filtf: {=bool:?} }}",
            self.filtsel(),
            self.filte(),
            self.filtf()
        )
    }
}
#[doc = "LLWU Module Enable register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Me(pub u8);
impl Me {
    #[doc = "Wakeup Module Enable For Module 0."]
    #[must_use]
    #[inline(always)]
    pub const fn wume(&self, n: usize) -> bool {
        assert!(n < 8usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Wakeup Module Enable For Module 0."]
    #[inline(always)]
    pub const fn set_wume(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u8) & 0x01) << offs);
    }
}
impl Default for Me {
    #[inline(always)]
    fn default() -> Me {
        Me(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Me {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Me")
            .field("wume[0]", &self.wume(0usize))
            .field("wume[1]", &self.wume(1usize))
            .field("wume[2]", &self.wume(2usize))
            .field("wume[3]", &self.wume(3usize))
            .field("wume[4]", &self.wume(4usize))
            .field("wume[5]", &self.wume(5usize))
            .field("wume[6]", &self.wume(6usize))
            .field("wume[7]", &self.wume(7usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Me {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Me {{ wume[0]: {=bool:?}, wume[1]: {=bool:?}, wume[2]: {=bool:?}, wume[3]: {=bool:?}, wume[4]: {=bool:?}, wume[5]: {=bool:?}, wume[6]: {=bool:?}, wume[7]: {=bool:?} }}",
            self.wume(0usize),
            self.wume(1usize),
            self.wume(2usize),
            self.wume(3usize),
            self.wume(4usize),
            self.wume(5usize),
            self.wume(6usize),
            self.wume(7usize)
        )
    }
}
#[doc = "LLWU Module Flag 5 register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mf5(pub u8);
impl Mf5 {
    #[doc = "Wakeup flag For module 0."]
    #[must_use]
    #[inline(always)]
    pub const fn mwuf(&self, n: usize) -> bool {
        assert!(n < 8usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Wakeup flag For module 0."]
    #[inline(always)]
    pub const fn set_mwuf(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u8) & 0x01) << offs);
    }
}
impl Default for Mf5 {
    #[inline(always)]
    fn default() -> Mf5 {
        Mf5(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Mf5 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Mf5")
            .field("mwuf[0]", &self.mwuf(0usize))
            .field("mwuf[1]", &self.mwuf(1usize))
            .field("mwuf[2]", &self.mwuf(2usize))
            .field("mwuf[3]", &self.mwuf(3usize))
            .field("mwuf[4]", &self.mwuf(4usize))
            .field("mwuf[5]", &self.mwuf(5usize))
            .field("mwuf[6]", &self.mwuf(6usize))
            .field("mwuf[7]", &self.mwuf(7usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Mf5 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Mf5 {{ mwuf[0]: {=bool:?}, mwuf[1]: {=bool:?}, mwuf[2]: {=bool:?}, mwuf[3]: {=bool:?}, mwuf[4]: {=bool:?}, mwuf[5]: {=bool:?}, mwuf[6]: {=bool:?}, mwuf[7]: {=bool:?} }}",
            self.mwuf(0usize),
            self.mwuf(1usize),
            self.mwuf(2usize),
            self.mwuf(3usize),
            self.mwuf(4usize),
            self.mwuf(5usize),
            self.mwuf(6usize),
            self.mwuf(7usize)
        )
    }
}
#[doc = "LLWU Pin Enable 1 register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pe(pub u8);
impl Pe {
    #[doc = "Wakeup Pin Enable For LLWU_P0."]
    #[must_use]
    #[inline(always)]
    pub const fn wupe(&self, n: usize) -> super::vals::Wupe {
        assert!(n < 4usize);
        let offs = 0usize + n * 2usize;
        let val = (self.0 >> offs) & 0x03;
        super::vals::Wupe::from_bits(val as u8)
    }
    #[doc = "Wakeup Pin Enable For LLWU_P0."]
    #[inline(always)]
    pub const fn set_wupe(&mut self, n: usize, val: super::vals::Wupe) {
        assert!(n < 4usize);
        let offs = 0usize + n * 2usize;
        self.0 = (self.0 & !(0x03 << offs)) | (((val.to_bits() as u8) & 0x03) << offs);
    }
}
impl Default for Pe {
    #[inline(always)]
    fn default() -> Pe {
        Pe(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Pe {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pe")
            .field("wupe[0]", &self.wupe(0usize))
            .field("wupe[1]", &self.wupe(1usize))
            .field("wupe[2]", &self.wupe(2usize))
            .field("wupe[3]", &self.wupe(3usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pe {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pe {{ wupe[0]: {:?}, wupe[1]: {:?}, wupe[2]: {:?}, wupe[3]: {:?} }}",
            self.wupe(0usize),
            self.wupe(1usize),
            self.wupe(2usize),
            self.wupe(3usize)
        )
    }
}
#[doc = "LLWU Pin Flag 1 register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pf(pub u8);
impl Pf {
    #[doc = "Wakeup Flag For LLWU_P0."]
    #[must_use]
    #[inline(always)]
    pub const fn wuf(&self, n: usize) -> bool {
        assert!(n < 8usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Wakeup Flag For LLWU_P0."]
    #[inline(always)]
    pub const fn set_wuf(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u8) & 0x01) << offs);
    }
}
impl Default for Pf {
    #[inline(always)]
    fn default() -> Pf {
        Pf(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Pf {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pf")
            .field("wuf[0]", &self.wuf(0usize))
            .field("wuf[1]", &self.wuf(1usize))
            .field("wuf[2]", &self.wuf(2usize))
            .field("wuf[3]", &self.wuf(3usize))
            .field("wuf[4]", &self.wuf(4usize))
            .field("wuf[5]", &self.wuf(5usize))
            .field("wuf[6]", &self.wuf(6usize))
            .field("wuf[7]", &self.wuf(7usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pf {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pf {{ wuf[0]: {=bool:?}, wuf[1]: {=bool:?}, wuf[2]: {=bool:?}, wuf[3]: {=bool:?}, wuf[4]: {=bool:?}, wuf[5]: {=bool:?}, wuf[6]: {=bool:?}, wuf[7]: {=bool:?} }}",
            self.wuf(0usize),
            self.wuf(1usize),
            self.wuf(2usize),
            self.wuf(3usize),
            self.wuf(4usize),
            self.wuf(5usize),
            self.wuf(6usize),
            self.wuf(7usize)
        )
    }
}
