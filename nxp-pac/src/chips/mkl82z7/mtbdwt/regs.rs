#[doc = "MTB_DWT Comparator Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Comp(pub u32);
impl Comp {
    #[doc = "Reference value for comparison."]
    #[must_use]
    #[inline(always)]
    pub const fn comp(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Reference value for comparison."]
    #[inline(always)]
    pub const fn set_comp(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Comp {
    #[inline(always)]
    fn default() -> Comp {
        Comp(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Comp {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Comp").field("comp", &self.comp()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Comp {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Comp {{ comp: {=u32:?} }}", self.comp())
    }
}
#[doc = "Component ID Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Compid(pub u32);
impl Compid {
    #[doc = "Component ID."]
    #[must_use]
    #[inline(always)]
    pub const fn compid(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Component ID."]
    #[inline(always)]
    pub const fn set_compid(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Compid {
    #[inline(always)]
    fn default() -> Compid {
        Compid(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Compid {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Compid")
            .field("compid", &self.compid())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Compid {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Compid {{ compid: {=u32:?} }}", self.compid())
    }
}
#[doc = "MTB DWT Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctrl(pub u32);
impl Ctrl {
    #[doc = "DWT configuration controls."]
    #[must_use]
    #[inline(always)]
    pub const fn dwtcfgctrl(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x0fff_ffff;
        val as u32
    }
    #[doc = "DWT configuration controls."]
    #[inline(always)]
    pub const fn set_dwtcfgctrl(&mut self, val: u32) {
        self.0 = (self.0 & !(0x0fff_ffff << 0usize)) | (((val as u32) & 0x0fff_ffff) << 0usize);
    }
    #[doc = "Number of comparators."]
    #[must_use]
    #[inline(always)]
    pub const fn numcmp(&self) -> u8 {
        let val = (self.0 >> 28usize) & 0x0f;
        val as u8
    }
    #[doc = "Number of comparators."]
    #[inline(always)]
    pub const fn set_numcmp(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 28usize)) | (((val as u32) & 0x0f) << 28usize);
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
            .field("dwtcfgctrl", &self.dwtcfgctrl())
            .field("numcmp", &self.numcmp())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ctrl {{ dwtcfgctrl: {=u32:?}, numcmp: {=u8:?} }}",
            self.dwtcfgctrl(),
            self.numcmp()
        )
    }
}
#[doc = "Device Configuration Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Devicecfg(pub u32);
impl Devicecfg {
    #[doc = "DEVICECFG."]
    #[must_use]
    #[inline(always)]
    pub const fn devicecfg(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "DEVICECFG."]
    #[inline(always)]
    pub const fn set_devicecfg(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Devicecfg {
    #[inline(always)]
    fn default() -> Devicecfg {
        Devicecfg(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Devicecfg {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Devicecfg")
            .field("devicecfg", &self.devicecfg())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Devicecfg {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Devicecfg {{ devicecfg: {=u32:?} }}", self.devicecfg())
    }
}
#[doc = "Device Type Identifier Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Devicetypid(pub u32);
impl Devicetypid {
    #[doc = "DEVICETYPID."]
    #[must_use]
    #[inline(always)]
    pub const fn devicetypid(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "DEVICETYPID."]
    #[inline(always)]
    pub const fn set_devicetypid(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Devicetypid {
    #[inline(always)]
    fn default() -> Devicetypid {
        Devicetypid(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Devicetypid {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Devicetypid")
            .field("devicetypid", &self.devicetypid())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Devicetypid {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Devicetypid {{ devicetypid: {=u32:?} }}",
            self.devicetypid()
        )
    }
}
#[doc = "MTB_DWT Comparator Function Register 0."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fct0(pub u32);
impl Fct0 {
    #[doc = "Function."]
    #[must_use]
    #[inline(always)]
    pub const fn function(&self) -> super::vals::Fct0Function {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Fct0Function::from_bits(val as u8)
    }
    #[doc = "Function."]
    #[inline(always)]
    pub const fn set_function(&mut self, val: super::vals::Fct0Function) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Data Value Match."]
    #[must_use]
    #[inline(always)]
    pub const fn datavmatch(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Data Value Match."]
    #[inline(always)]
    pub const fn set_datavmatch(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Data Value Size."]
    #[must_use]
    #[inline(always)]
    pub const fn datavsize(&self) -> super::vals::Datavsize {
        let val = (self.0 >> 10usize) & 0x03;
        super::vals::Datavsize::from_bits(val as u8)
    }
    #[doc = "Data Value Size."]
    #[inline(always)]
    pub const fn set_datavsize(&mut self, val: super::vals::Datavsize) {
        self.0 = (self.0 & !(0x03 << 10usize)) | (((val.to_bits() as u32) & 0x03) << 10usize);
    }
    #[doc = "Data Value Address 0."]
    #[must_use]
    #[inline(always)]
    pub const fn datavaddr0(&self) -> u8 {
        let val = (self.0 >> 12usize) & 0x0f;
        val as u8
    }
    #[doc = "Data Value Address 0."]
    #[inline(always)]
    pub const fn set_datavaddr0(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 12usize)) | (((val as u32) & 0x0f) << 12usize);
    }
    #[doc = "Comparator match."]
    #[must_use]
    #[inline(always)]
    pub const fn matched(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Comparator match."]
    #[inline(always)]
    pub const fn set_matched(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
}
impl Default for Fct0 {
    #[inline(always)]
    fn default() -> Fct0 {
        Fct0(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Fct0 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fct0")
            .field("function", &self.function())
            .field("datavmatch", &self.datavmatch())
            .field("datavsize", &self.datavsize())
            .field("datavaddr0", &self.datavaddr0())
            .field("matched", &self.matched())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fct0 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Fct0 {{ function: {:?}, datavmatch: {=bool:?}, datavsize: {:?}, datavaddr0: {=u8:?}, matched: {=bool:?} }}",
            self.function(),
            self.datavmatch(),
            self.datavsize(),
            self.datavaddr0(),
            self.matched()
        )
    }
}
#[doc = "MTB_DWT Comparator Function Register 1."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fct1(pub u32);
impl Fct1 {
    #[doc = "Function."]
    #[must_use]
    #[inline(always)]
    pub const fn function(&self) -> super::vals::Fct1Function {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Fct1Function::from_bits(val as u8)
    }
    #[doc = "Function."]
    #[inline(always)]
    pub const fn set_function(&mut self, val: super::vals::Fct1Function) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Comparator match."]
    #[must_use]
    #[inline(always)]
    pub const fn matched(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Comparator match."]
    #[inline(always)]
    pub const fn set_matched(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
}
impl Default for Fct1 {
    #[inline(always)]
    fn default() -> Fct1 {
        Fct1(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Fct1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fct1")
            .field("function", &self.function())
            .field("matched", &self.matched())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fct1 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Fct1 {{ function: {:?}, matched: {=bool:?} }}",
            self.function(),
            self.matched()
        )
    }
}
#[doc = "MTB_DWT Comparator Mask Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mask(pub u32);
impl Mask {
    #[doc = "MASK."]
    #[must_use]
    #[inline(always)]
    pub const fn mask(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x1f;
        val as u8
    }
    #[doc = "MASK."]
    #[inline(always)]
    pub const fn set_mask(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
    }
}
impl Default for Mask {
    #[inline(always)]
    fn default() -> Mask {
        Mask(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Mask {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Mask").field("mask", &self.mask()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Mask {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Mask {{ mask: {=u8:?} }}", self.mask())
    }
}
#[doc = "Peripheral ID Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Periphid(pub u32);
impl Periphid {
    #[doc = "PERIPHID."]
    #[must_use]
    #[inline(always)]
    pub const fn periphid(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "PERIPHID."]
    #[inline(always)]
    pub const fn set_periphid(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Periphid {
    #[inline(always)]
    fn default() -> Periphid {
        Periphid(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Periphid {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Periphid")
            .field("periphid", &self.periphid())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Periphid {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Periphid {{ periphid: {=u32:?} }}", self.periphid())
    }
}
#[doc = "MTB_DWT Trace Buffer Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tbctrl(pub u32);
impl Tbctrl {
    #[doc = "Action based on Comparator 0 match."]
    #[must_use]
    #[inline(always)]
    pub const fn acomp0(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Action based on Comparator 0 match."]
    #[inline(always)]
    pub const fn set_acomp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Action based on Comparator 1 match."]
    #[must_use]
    #[inline(always)]
    pub const fn acomp1(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Action based on Comparator 1 match."]
    #[inline(always)]
    pub const fn set_acomp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Number of Comparators."]
    #[must_use]
    #[inline(always)]
    pub const fn numcomp(&self) -> u8 {
        let val = (self.0 >> 28usize) & 0x0f;
        val as u8
    }
    #[doc = "Number of Comparators."]
    #[inline(always)]
    pub const fn set_numcomp(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 28usize)) | (((val as u32) & 0x0f) << 28usize);
    }
}
impl Default for Tbctrl {
    #[inline(always)]
    fn default() -> Tbctrl {
        Tbctrl(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Tbctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Tbctrl")
            .field("acomp0", &self.acomp0())
            .field("acomp1", &self.acomp1())
            .field("numcomp", &self.numcomp())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Tbctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Tbctrl {{ acomp0: {=bool:?}, acomp1: {=bool:?}, numcomp: {=u8:?} }}",
            self.acomp0(),
            self.acomp1(),
            self.numcomp()
        )
    }
}
