#[doc = "MCG Auto Trim Compare Value High Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Atcvh(pub u8);
impl Atcvh {
    #[doc = "ATM Compare Value High."]
    #[must_use]
    #[inline(always)]
    pub const fn atcvh(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "ATM Compare Value High."]
    #[inline(always)]
    pub const fn set_atcvh(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u8) & 0xff) << 0usize);
    }
}
impl Default for Atcvh {
    #[inline(always)]
    fn default() -> Atcvh {
        Atcvh(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Atcvh {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Atcvh")
            .field("atcvh", &self.atcvh())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Atcvh {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Atcvh {{ atcvh: {=u8:?} }}", self.atcvh())
    }
}
#[doc = "MCG Auto Trim Compare Value Low Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Atcvl(pub u8);
impl Atcvl {
    #[doc = "ATM Compare Value Low."]
    #[must_use]
    #[inline(always)]
    pub const fn atcvl(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "ATM Compare Value Low."]
    #[inline(always)]
    pub const fn set_atcvl(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u8) & 0xff) << 0usize);
    }
}
impl Default for Atcvl {
    #[inline(always)]
    fn default() -> Atcvl {
        Atcvl(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Atcvl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Atcvl")
            .field("atcvl", &self.atcvl())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Atcvl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Atcvl {{ atcvl: {=u8:?} }}", self.atcvl())
    }
}
#[doc = "MCG Control 1 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct C1(pub u8);
impl C1 {
    #[doc = "Internal Reference Stop Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn irefsten(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Internal Reference Stop Enable."]
    #[inline(always)]
    pub const fn set_irefsten(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "Internal Reference Clock Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn irclken(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Internal Reference Clock Enable."]
    #[inline(always)]
    pub const fn set_irclken(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u8) & 0x01) << 1usize);
    }
    #[doc = "Internal Reference Select."]
    #[must_use]
    #[inline(always)]
    pub const fn irefs(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Internal Reference Select."]
    #[inline(always)]
    pub const fn set_irefs(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u8) & 0x01) << 2usize);
    }
    #[doc = "FLL External Reference Divider."]
    #[must_use]
    #[inline(always)]
    pub const fn frdiv(&self) -> super::vals::Frdiv {
        let val = (self.0 >> 3usize) & 0x07;
        super::vals::Frdiv::from_bits(val as u8)
    }
    #[doc = "FLL External Reference Divider."]
    #[inline(always)]
    pub const fn set_frdiv(&mut self, val: super::vals::Frdiv) {
        self.0 = (self.0 & !(0x07 << 3usize)) | (((val.to_bits() as u8) & 0x07) << 3usize);
    }
    #[doc = "Clock Source Select."]
    #[must_use]
    #[inline(always)]
    pub const fn clks(&self) -> super::vals::Clks {
        let val = (self.0 >> 6usize) & 0x03;
        super::vals::Clks::from_bits(val as u8)
    }
    #[doc = "Clock Source Select."]
    #[inline(always)]
    pub const fn set_clks(&mut self, val: super::vals::Clks) {
        self.0 = (self.0 & !(0x03 << 6usize)) | (((val.to_bits() as u8) & 0x03) << 6usize);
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
            .field("irefsten", &self.irefsten())
            .field("irclken", &self.irclken())
            .field("irefs", &self.irefs())
            .field("frdiv", &self.frdiv())
            .field("clks", &self.clks())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for C1 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "C1 {{ irefsten: {=bool:?}, irclken: {=bool:?}, irefs: {=bool:?}, frdiv: {:?}, clks: {:?} }}",
            self.irefsten(),
            self.irclken(),
            self.irefs(),
            self.frdiv(),
            self.clks()
        )
    }
}
#[doc = "MCG Control 2 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct C2(pub u8);
impl C2 {
    #[doc = "Internal Reference Clock Select."]
    #[must_use]
    #[inline(always)]
    pub const fn ircs(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Internal Reference Clock Select."]
    #[inline(always)]
    pub const fn set_ircs(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "Low Power Select."]
    #[must_use]
    #[inline(always)]
    pub const fn lp(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Low Power Select."]
    #[inline(always)]
    pub const fn set_lp(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u8) & 0x01) << 1usize);
    }
    #[doc = "External Reference Select."]
    #[must_use]
    #[inline(always)]
    pub const fn erefs(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "External Reference Select."]
    #[inline(always)]
    pub const fn set_erefs(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u8) & 0x01) << 2usize);
    }
    #[doc = "High Gain Oscillator Select."]
    #[must_use]
    #[inline(always)]
    pub const fn hgo(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "High Gain Oscillator Select."]
    #[inline(always)]
    pub const fn set_hgo(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u8) & 0x01) << 3usize);
    }
    #[doc = "Frequency Range Select."]
    #[must_use]
    #[inline(always)]
    pub const fn range(&self) -> super::vals::Range {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Range::from_bits(val as u8)
    }
    #[doc = "Frequency Range Select."]
    #[inline(always)]
    pub const fn set_range(&mut self, val: super::vals::Range) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u8) & 0x03) << 4usize);
    }
    #[doc = "Fast Internal Reference Clock Fine Trim."]
    #[must_use]
    #[inline(always)]
    pub const fn fcftrim(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Fast Internal Reference Clock Fine Trim."]
    #[inline(always)]
    pub const fn set_fcftrim(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
    #[doc = "Loss of Clock Reset Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn locre0(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Loss of Clock Reset Enable."]
    #[inline(always)]
    pub const fn set_locre0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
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
            .field("ircs", &self.ircs())
            .field("lp", &self.lp())
            .field("erefs", &self.erefs())
            .field("hgo", &self.hgo())
            .field("range", &self.range())
            .field("fcftrim", &self.fcftrim())
            .field("locre0", &self.locre0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for C2 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "C2 {{ ircs: {=bool:?}, lp: {=bool:?}, erefs: {=bool:?}, hgo: {=bool:?}, range: {:?}, fcftrim: {=bool:?}, locre0: {=bool:?} }}",
            self.ircs(),
            self.lp(),
            self.erefs(),
            self.hgo(),
            self.range(),
            self.fcftrim(),
            self.locre0()
        )
    }
}
#[doc = "MCG Control 3 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct C3(pub u8);
impl C3 {
    #[doc = "Slow Internal Reference Clock Trim Setting."]
    #[must_use]
    #[inline(always)]
    pub const fn sctrim(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Slow Internal Reference Clock Trim Setting."]
    #[inline(always)]
    pub const fn set_sctrim(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u8) & 0xff) << 0usize);
    }
}
impl Default for C3 {
    #[inline(always)]
    fn default() -> C3 {
        C3(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for C3 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("C3")
            .field("sctrim", &self.sctrim())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for C3 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "C3 {{ sctrim: {=u8:?} }}", self.sctrim())
    }
}
#[doc = "MCG Control 4 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct C4(pub u8);
impl C4 {
    #[doc = "Slow Internal Reference Clock Fine Trim."]
    #[must_use]
    #[inline(always)]
    pub const fn scftrim(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Slow Internal Reference Clock Fine Trim."]
    #[inline(always)]
    pub const fn set_scftrim(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "Fast Internal Reference Clock Trim Setting."]
    #[must_use]
    #[inline(always)]
    pub const fn fctrim(&self) -> u8 {
        let val = (self.0 >> 1usize) & 0x0f;
        val as u8
    }
    #[doc = "Fast Internal Reference Clock Trim Setting."]
    #[inline(always)]
    pub const fn set_fctrim(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 1usize)) | (((val as u8) & 0x0f) << 1usize);
    }
    #[doc = "DCO Range Select."]
    #[must_use]
    #[inline(always)]
    pub const fn drst_drs(&self) -> super::vals::DrstDrs {
        let val = (self.0 >> 5usize) & 0x03;
        super::vals::DrstDrs::from_bits(val as u8)
    }
    #[doc = "DCO Range Select."]
    #[inline(always)]
    pub const fn set_drst_drs(&mut self, val: super::vals::DrstDrs) {
        self.0 = (self.0 & !(0x03 << 5usize)) | (((val.to_bits() as u8) & 0x03) << 5usize);
    }
    #[doc = "DCO Maximum Frequency with 32.768 kHz Reference."]
    #[must_use]
    #[inline(always)]
    pub const fn dmx32(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "DCO Maximum Frequency with 32.768 kHz Reference."]
    #[inline(always)]
    pub const fn set_dmx32(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for C4 {
    #[inline(always)]
    fn default() -> C4 {
        C4(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for C4 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("C4")
            .field("scftrim", &self.scftrim())
            .field("fctrim", &self.fctrim())
            .field("drst_drs", &self.drst_drs())
            .field("dmx32", &self.dmx32())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for C4 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "C4 {{ scftrim: {=bool:?}, fctrim: {=u8:?}, drst_drs: {:?}, dmx32: {=bool:?} }}",
            self.scftrim(),
            self.fctrim(),
            self.drst_drs(),
            self.dmx32()
        )
    }
}
#[doc = "MCG Control 5 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct C5(pub u8);
impl C5 {
    #[doc = "PLL External Reference Divider."]
    #[must_use]
    #[inline(always)]
    pub const fn prdiv(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x07;
        val as u8
    }
    #[doc = "PLL External Reference Divider."]
    #[inline(always)]
    pub const fn set_prdiv(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u8) & 0x07) << 0usize);
    }
    #[doc = "PLL Stop Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn pllsten(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "PLL Stop Enable."]
    #[inline(always)]
    pub const fn set_pllsten(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "PLL Clock Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn pllclken(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "PLL Clock Enable."]
    #[inline(always)]
    pub const fn set_pllclken(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
}
impl Default for C5 {
    #[inline(always)]
    fn default() -> C5 {
        C5(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for C5 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("C5")
            .field("prdiv", &self.prdiv())
            .field("pllsten", &self.pllsten())
            .field("pllclken", &self.pllclken())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for C5 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "C5 {{ prdiv: {=u8:?}, pllsten: {=bool:?}, pllclken: {=bool:?} }}",
            self.prdiv(),
            self.pllsten(),
            self.pllclken()
        )
    }
}
#[doc = "MCG Control 6 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct C6(pub u8);
impl C6 {
    #[doc = "VCO Divider."]
    #[must_use]
    #[inline(always)]
    pub const fn vdiv(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x1f;
        val as u8
    }
    #[doc = "VCO Divider."]
    #[inline(always)]
    pub const fn set_vdiv(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u8) & 0x1f) << 0usize);
    }
    #[doc = "Clock Monitor Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn cme0(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Clock Monitor Enable."]
    #[inline(always)]
    pub const fn set_cme0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "PLL Select."]
    #[must_use]
    #[inline(always)]
    pub const fn plls(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "PLL Select."]
    #[inline(always)]
    pub const fn set_plls(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
    #[doc = "Loss of Lock Interrrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn lolie0(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Loss of Lock Interrrupt Enable."]
    #[inline(always)]
    pub const fn set_lolie0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for C6 {
    #[inline(always)]
    fn default() -> C6 {
        C6(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for C6 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("C6")
            .field("vdiv", &self.vdiv())
            .field("cme0", &self.cme0())
            .field("plls", &self.plls())
            .field("lolie0", &self.lolie0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for C6 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "C6 {{ vdiv: {=u8:?}, cme0: {=bool:?}, plls: {=bool:?}, lolie0: {=bool:?} }}",
            self.vdiv(),
            self.cme0(),
            self.plls(),
            self.lolie0()
        )
    }
}
#[doc = "MCG Control 7 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct C7(pub u8);
impl C7 {
    #[doc = "MCG OSC Clock Select."]
    #[must_use]
    #[inline(always)]
    pub const fn oscsel(&self) -> super::vals::Oscsel {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::Oscsel::from_bits(val as u8)
    }
    #[doc = "MCG OSC Clock Select."]
    #[inline(always)]
    pub const fn set_oscsel(&mut self, val: super::vals::Oscsel) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u8) & 0x03) << 0usize);
    }
}
impl Default for C7 {
    #[inline(always)]
    fn default() -> C7 {
        C7(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for C7 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("C7")
            .field("oscsel", &self.oscsel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for C7 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "C7 {{ oscsel: {:?} }}", self.oscsel())
    }
}
#[doc = "MCG Control 8 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct C8(pub u8);
impl C8 {
    #[doc = "RTC Loss of Clock Status."]
    #[must_use]
    #[inline(always)]
    pub const fn locs1(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "RTC Loss of Clock Status."]
    #[inline(always)]
    pub const fn set_locs1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "Clock Monitor Enable1."]
    #[must_use]
    #[inline(always)]
    pub const fn cme1(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Clock Monitor Enable1."]
    #[inline(always)]
    pub const fn set_cme1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "PLL Loss of Lock Reset Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn lolre(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "PLL Loss of Lock Reset Enable."]
    #[inline(always)]
    pub const fn set_lolre(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
    #[doc = "Loss of Clock Reset Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn locre1(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Loss of Clock Reset Enable."]
    #[inline(always)]
    pub const fn set_locre1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for C8 {
    #[inline(always)]
    fn default() -> C8 {
        C8(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for C8 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("C8")
            .field("locs1", &self.locs1())
            .field("cme1", &self.cme1())
            .field("lolre", &self.lolre())
            .field("locre1", &self.locre1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for C8 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "C8 {{ locs1: {=bool:?}, cme1: {=bool:?}, lolre: {=bool:?}, locre1: {=bool:?} }}",
            self.locs1(),
            self.cme1(),
            self.lolre(),
            self.locre1()
        )
    }
}
#[doc = "MCG Status Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct S(pub u8);
impl S {
    #[doc = "Internal Reference Clock Status."]
    #[must_use]
    #[inline(always)]
    pub const fn ircst(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Internal Reference Clock Status."]
    #[inline(always)]
    pub const fn set_ircst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "OSC Initialization."]
    #[must_use]
    #[inline(always)]
    pub const fn oscinit0(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "OSC Initialization."]
    #[inline(always)]
    pub const fn set_oscinit0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u8) & 0x01) << 1usize);
    }
    #[doc = "Clock Mode Status."]
    #[must_use]
    #[inline(always)]
    pub const fn clkst(&self) -> super::vals::Clkst {
        let val = (self.0 >> 2usize) & 0x03;
        super::vals::Clkst::from_bits(val as u8)
    }
    #[doc = "Clock Mode Status."]
    #[inline(always)]
    pub const fn set_clkst(&mut self, val: super::vals::Clkst) {
        self.0 = (self.0 & !(0x03 << 2usize)) | (((val.to_bits() as u8) & 0x03) << 2usize);
    }
    #[doc = "Internal Reference Status."]
    #[must_use]
    #[inline(always)]
    pub const fn irefst(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Internal Reference Status."]
    #[inline(always)]
    pub const fn set_irefst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u8) & 0x01) << 4usize);
    }
    #[doc = "PLL Select Status."]
    #[must_use]
    #[inline(always)]
    pub const fn pllst(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "PLL Select Status."]
    #[inline(always)]
    pub const fn set_pllst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "Lock Status."]
    #[must_use]
    #[inline(always)]
    pub const fn lock0(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Lock Status."]
    #[inline(always)]
    pub const fn set_lock0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
    #[doc = "Loss of Lock Status."]
    #[must_use]
    #[inline(always)]
    pub const fn lols0(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Loss of Lock Status."]
    #[inline(always)]
    pub const fn set_lols0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for S {
    #[inline(always)]
    fn default() -> S {
        S(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for S {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("S")
            .field("ircst", &self.ircst())
            .field("oscinit0", &self.oscinit0())
            .field("clkst", &self.clkst())
            .field("irefst", &self.irefst())
            .field("pllst", &self.pllst())
            .field("lock0", &self.lock0())
            .field("lols0", &self.lols0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for S {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "S {{ ircst: {=bool:?}, oscinit0: {=bool:?}, clkst: {:?}, irefst: {=bool:?}, pllst: {=bool:?}, lock0: {=bool:?}, lols0: {=bool:?} }}",
            self.ircst(),
            self.oscinit0(),
            self.clkst(),
            self.irefst(),
            self.pllst(),
            self.lock0(),
            self.lols0()
        )
    }
}
#[doc = "MCG Status and Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sc(pub u8);
impl Sc {
    #[doc = "OSC0 Loss of Clock Status."]
    #[must_use]
    #[inline(always)]
    pub const fn locs0(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "OSC0 Loss of Clock Status."]
    #[inline(always)]
    pub const fn set_locs0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "Fast Clock Internal Reference Divider."]
    #[must_use]
    #[inline(always)]
    pub const fn fcrdiv(&self) -> super::vals::Fcrdiv {
        let val = (self.0 >> 1usize) & 0x07;
        super::vals::Fcrdiv::from_bits(val as u8)
    }
    #[doc = "Fast Clock Internal Reference Divider."]
    #[inline(always)]
    pub const fn set_fcrdiv(&mut self, val: super::vals::Fcrdiv) {
        self.0 = (self.0 & !(0x07 << 1usize)) | (((val.to_bits() as u8) & 0x07) << 1usize);
    }
    #[doc = "FLL Filter Preserve Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn fltprsrv(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "FLL Filter Preserve Enable."]
    #[inline(always)]
    pub const fn set_fltprsrv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u8) & 0x01) << 4usize);
    }
    #[doc = "Automatic Trim Machine Fail Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn atmf(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Automatic Trim Machine Fail Flag."]
    #[inline(always)]
    pub const fn set_atmf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "Automatic Trim Machine Select."]
    #[must_use]
    #[inline(always)]
    pub const fn atms(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Automatic Trim Machine Select."]
    #[inline(always)]
    pub const fn set_atms(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
    #[doc = "Automatic Trim Machine Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn atme(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Automatic Trim Machine Enable."]
    #[inline(always)]
    pub const fn set_atme(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for Sc {
    #[inline(always)]
    fn default() -> Sc {
        Sc(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Sc {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sc")
            .field("locs0", &self.locs0())
            .field("fcrdiv", &self.fcrdiv())
            .field("fltprsrv", &self.fltprsrv())
            .field("atmf", &self.atmf())
            .field("atms", &self.atms())
            .field("atme", &self.atme())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sc {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Sc {{ locs0: {=bool:?}, fcrdiv: {:?}, fltprsrv: {=bool:?}, atmf: {=bool:?}, atms: {=bool:?}, atme: {=bool:?} }}",
            self.locs0(),
            self.fcrdiv(),
            self.fltprsrv(),
            self.atmf(),
            self.atms(),
            self.atme()
        )
    }
}
