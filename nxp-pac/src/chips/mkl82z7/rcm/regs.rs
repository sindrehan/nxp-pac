#[doc = "Force Mode Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fm(pub u8);
impl Fm {
    #[doc = "Force ROM Boot."]
    #[must_use]
    #[inline(always)]
    pub const fn forcerom(&self) -> super::vals::Forcerom {
        let val = (self.0 >> 1usize) & 0x03;
        super::vals::Forcerom::from_bits(val as u8)
    }
    #[doc = "Force ROM Boot."]
    #[inline(always)]
    pub const fn set_forcerom(&mut self, val: super::vals::Forcerom) {
        self.0 = (self.0 & !(0x03 << 1usize)) | (((val.to_bits() as u8) & 0x03) << 1usize);
    }
}
impl Default for Fm {
    #[inline(always)]
    fn default() -> Fm {
        Fm(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Fm {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fm")
            .field("forcerom", &self.forcerom())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fm {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Fm {{ forcerom: {:?} }}", self.forcerom())
    }
}
#[doc = "Mode Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mr(pub u8);
impl Mr {
    #[doc = "Boot ROM Configuration."]
    #[must_use]
    #[inline(always)]
    pub const fn bootrom(&self) -> super::vals::Bootrom {
        let val = (self.0 >> 1usize) & 0x03;
        super::vals::Bootrom::from_bits(val as u8)
    }
    #[doc = "Boot ROM Configuration."]
    #[inline(always)]
    pub const fn set_bootrom(&mut self, val: super::vals::Bootrom) {
        self.0 = (self.0 & !(0x03 << 1usize)) | (((val.to_bits() as u8) & 0x03) << 1usize);
    }
}
impl Default for Mr {
    #[inline(always)]
    fn default() -> Mr {
        Mr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Mr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Mr")
            .field("bootrom", &self.bootrom())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Mr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Mr {{ bootrom: {:?} }}", self.bootrom())
    }
}
#[doc = "Reset Pin Filter Control register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rpfc(pub u8);
impl Rpfc {
    #[doc = "Reset Pin Filter Select in Run and Wait Modes."]
    #[must_use]
    #[inline(always)]
    pub const fn rstfltsrw(&self) -> super::vals::Rstfltsrw {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::Rstfltsrw::from_bits(val as u8)
    }
    #[doc = "Reset Pin Filter Select in Run and Wait Modes."]
    #[inline(always)]
    pub const fn set_rstfltsrw(&mut self, val: super::vals::Rstfltsrw) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u8) & 0x03) << 0usize);
    }
    #[doc = "Reset Pin Filter Select in Stop Mode."]
    #[must_use]
    #[inline(always)]
    pub const fn rstfltss(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Reset Pin Filter Select in Stop Mode."]
    #[inline(always)]
    pub const fn set_rstfltss(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u8) & 0x01) << 2usize);
    }
}
impl Default for Rpfc {
    #[inline(always)]
    fn default() -> Rpfc {
        Rpfc(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Rpfc {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Rpfc")
            .field("rstfltsrw", &self.rstfltsrw())
            .field("rstfltss", &self.rstfltss())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Rpfc {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Rpfc {{ rstfltsrw: {:?}, rstfltss: {=bool:?} }}",
            self.rstfltsrw(),
            self.rstfltss()
        )
    }
}
#[doc = "Reset Pin Filter Width register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rpfw(pub u8);
impl Rpfw {
    #[doc = "Reset Pin Filter Bus Clock Select."]
    #[must_use]
    #[inline(always)]
    pub const fn rstfltsel(&self) -> super::vals::Rstfltsel {
        let val = (self.0 >> 0usize) & 0x1f;
        super::vals::Rstfltsel::from_bits(val as u8)
    }
    #[doc = "Reset Pin Filter Bus Clock Select."]
    #[inline(always)]
    pub const fn set_rstfltsel(&mut self, val: super::vals::Rstfltsel) {
        self.0 = (self.0 & !(0x1f << 0usize)) | (((val.to_bits() as u8) & 0x1f) << 0usize);
    }
}
impl Default for Rpfw {
    #[inline(always)]
    fn default() -> Rpfw {
        Rpfw(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Rpfw {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Rpfw")
            .field("rstfltsel", &self.rstfltsel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Rpfw {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Rpfw {{ rstfltsel: {:?} }}", self.rstfltsel())
    }
}
#[doc = "System Reset Status Register 0."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Srs0(pub u8);
impl Srs0 {
    #[doc = "Low Leakage Wakeup Reset."]
    #[must_use]
    #[inline(always)]
    pub const fn wakeup(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Low Leakage Wakeup Reset."]
    #[inline(always)]
    pub const fn set_wakeup(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "Low-Voltage Detect Reset."]
    #[must_use]
    #[inline(always)]
    pub const fn lvd(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Low-Voltage Detect Reset."]
    #[inline(always)]
    pub const fn set_lvd(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u8) & 0x01) << 1usize);
    }
    #[doc = "Loss-of-Clock Reset."]
    #[must_use]
    #[inline(always)]
    pub const fn loc(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Loss-of-Clock Reset."]
    #[inline(always)]
    pub const fn set_loc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u8) & 0x01) << 2usize);
    }
    #[doc = "Loss-of-Lock Reset."]
    #[must_use]
    #[inline(always)]
    pub const fn lol(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Loss-of-Lock Reset."]
    #[inline(always)]
    pub const fn set_lol(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u8) & 0x01) << 3usize);
    }
    #[doc = "Watchdog."]
    #[must_use]
    #[inline(always)]
    pub const fn wdog(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Watchdog."]
    #[inline(always)]
    pub const fn set_wdog(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "External Reset Pin."]
    #[must_use]
    #[inline(always)]
    pub const fn pin(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "External Reset Pin."]
    #[inline(always)]
    pub const fn set_pin(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
    #[doc = "Power-On Reset."]
    #[must_use]
    #[inline(always)]
    pub const fn por(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Power-On Reset."]
    #[inline(always)]
    pub const fn set_por(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for Srs0 {
    #[inline(always)]
    fn default() -> Srs0 {
        Srs0(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Srs0 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Srs0")
            .field("wakeup", &self.wakeup())
            .field("lvd", &self.lvd())
            .field("loc", &self.loc())
            .field("lol", &self.lol())
            .field("wdog", &self.wdog())
            .field("pin", &self.pin())
            .field("por", &self.por())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Srs0 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Srs0 {{ wakeup: {=bool:?}, lvd: {=bool:?}, loc: {=bool:?}, lol: {=bool:?}, wdog: {=bool:?}, pin: {=bool:?}, por: {=bool:?} }}",
            self.wakeup(),
            self.lvd(),
            self.loc(),
            self.lol(),
            self.wdog(),
            self.pin(),
            self.por()
        )
    }
}
#[doc = "System Reset Status Register 1."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Srs1(pub u8);
impl Srs1 {
    #[doc = "Core Lockup."]
    #[must_use]
    #[inline(always)]
    pub const fn lockup(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Core Lockup."]
    #[inline(always)]
    pub const fn set_lockup(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u8) & 0x01) << 1usize);
    }
    #[doc = "Software."]
    #[must_use]
    #[inline(always)]
    pub const fn sw(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Software."]
    #[inline(always)]
    pub const fn set_sw(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u8) & 0x01) << 2usize);
    }
    #[doc = "MDM-AP System Reset Request."]
    #[must_use]
    #[inline(always)]
    pub const fn mdm_ap(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "MDM-AP System Reset Request."]
    #[inline(always)]
    pub const fn set_mdm_ap(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u8) & 0x01) << 3usize);
    }
    #[doc = "Stop Mode Acknowledge Error Reset."]
    #[must_use]
    #[inline(always)]
    pub const fn sackerr(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Stop Mode Acknowledge Error Reset."]
    #[inline(always)]
    pub const fn set_sackerr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
}
impl Default for Srs1 {
    #[inline(always)]
    fn default() -> Srs1 {
        Srs1(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Srs1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Srs1")
            .field("lockup", &self.lockup())
            .field("sw", &self.sw())
            .field("mdm_ap", &self.mdm_ap())
            .field("sackerr", &self.sackerr())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Srs1 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Srs1 {{ lockup: {=bool:?}, sw: {=bool:?}, mdm_ap: {=bool:?}, sackerr: {=bool:?} }}",
            self.lockup(),
            self.sw(),
            self.mdm_ap(),
            self.sackerr()
        )
    }
}
#[doc = "Sticky System Reset Status Register 0."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ssrs0(pub u8);
impl Ssrs0 {
    #[doc = "Sticky Low Leakage Wakeup Reset."]
    #[must_use]
    #[inline(always)]
    pub const fn swakeup(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Sticky Low Leakage Wakeup Reset."]
    #[inline(always)]
    pub const fn set_swakeup(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "Sticky Low-Voltage Detect Reset."]
    #[must_use]
    #[inline(always)]
    pub const fn slvd(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Sticky Low-Voltage Detect Reset."]
    #[inline(always)]
    pub const fn set_slvd(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u8) & 0x01) << 1usize);
    }
    #[doc = "Sticky Loss-of-Clock Reset."]
    #[must_use]
    #[inline(always)]
    pub const fn sloc(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Sticky Loss-of-Clock Reset."]
    #[inline(always)]
    pub const fn set_sloc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u8) & 0x01) << 2usize);
    }
    #[doc = "Sticky Loss-of-Lock Reset."]
    #[must_use]
    #[inline(always)]
    pub const fn slol(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Sticky Loss-of-Lock Reset."]
    #[inline(always)]
    pub const fn set_slol(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u8) & 0x01) << 3usize);
    }
    #[doc = "Sticky Watchdog."]
    #[must_use]
    #[inline(always)]
    pub const fn swdog(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Sticky Watchdog."]
    #[inline(always)]
    pub const fn set_swdog(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "Sticky External Reset Pin."]
    #[must_use]
    #[inline(always)]
    pub const fn spin(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Sticky External Reset Pin."]
    #[inline(always)]
    pub const fn set_spin(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
    #[doc = "Sticky Power-On Reset."]
    #[must_use]
    #[inline(always)]
    pub const fn spor(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Sticky Power-On Reset."]
    #[inline(always)]
    pub const fn set_spor(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for Ssrs0 {
    #[inline(always)]
    fn default() -> Ssrs0 {
        Ssrs0(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ssrs0 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ssrs0")
            .field("swakeup", &self.swakeup())
            .field("slvd", &self.slvd())
            .field("sloc", &self.sloc())
            .field("slol", &self.slol())
            .field("swdog", &self.swdog())
            .field("spin", &self.spin())
            .field("spor", &self.spor())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ssrs0 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ssrs0 {{ swakeup: {=bool:?}, slvd: {=bool:?}, sloc: {=bool:?}, slol: {=bool:?}, swdog: {=bool:?}, spin: {=bool:?}, spor: {=bool:?} }}",
            self.swakeup(),
            self.slvd(),
            self.sloc(),
            self.slol(),
            self.swdog(),
            self.spin(),
            self.spor()
        )
    }
}
#[doc = "Sticky System Reset Status Register 1."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ssrs1(pub u8);
impl Ssrs1 {
    #[doc = "Sticky Core Lockup."]
    #[must_use]
    #[inline(always)]
    pub const fn slockup(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Sticky Core Lockup."]
    #[inline(always)]
    pub const fn set_slockup(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u8) & 0x01) << 1usize);
    }
    #[doc = "Sticky Software."]
    #[must_use]
    #[inline(always)]
    pub const fn ssw(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Sticky Software."]
    #[inline(always)]
    pub const fn set_ssw(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u8) & 0x01) << 2usize);
    }
    #[doc = "Sticky MDM-AP System Reset Request."]
    #[must_use]
    #[inline(always)]
    pub const fn smdm_ap(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Sticky MDM-AP System Reset Request."]
    #[inline(always)]
    pub const fn set_smdm_ap(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u8) & 0x01) << 3usize);
    }
    #[doc = "Sticky Stop Mode Acknowledge Error Reset."]
    #[must_use]
    #[inline(always)]
    pub const fn ssackerr(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Sticky Stop Mode Acknowledge Error Reset."]
    #[inline(always)]
    pub const fn set_ssackerr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
}
impl Default for Ssrs1 {
    #[inline(always)]
    fn default() -> Ssrs1 {
        Ssrs1(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ssrs1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ssrs1")
            .field("slockup", &self.slockup())
            .field("ssw", &self.ssw())
            .field("smdm_ap", &self.smdm_ap())
            .field("ssackerr", &self.ssackerr())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ssrs1 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ssrs1 {{ slockup: {=bool:?}, ssw: {=bool:?}, smdm_ap: {=bool:?}, ssackerr: {=bool:?} }}",
            self.slockup(),
            self.ssw(),
            self.smdm_ap(),
            self.ssackerr()
        )
    }
}
