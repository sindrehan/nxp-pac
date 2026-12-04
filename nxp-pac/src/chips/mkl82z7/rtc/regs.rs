#[doc = "RTC Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cr(pub u32);
impl Cr {
    #[doc = "Software Reset."]
    #[must_use]
    #[inline(always)]
    pub const fn swr(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Software Reset."]
    #[inline(always)]
    pub const fn set_swr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Wakeup Pin Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn wpe(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Wakeup Pin Enable."]
    #[inline(always)]
    pub const fn set_wpe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Supervisor Access."]
    #[must_use]
    #[inline(always)]
    pub const fn sup(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Access."]
    #[inline(always)]
    pub const fn set_sup(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Update Mode."]
    #[must_use]
    #[inline(always)]
    pub const fn um(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Update Mode."]
    #[inline(always)]
    pub const fn set_um(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Wakeup Pin Select."]
    #[must_use]
    #[inline(always)]
    pub const fn wps(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Wakeup Pin Select."]
    #[inline(always)]
    pub const fn set_wps(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Oscillator Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn osce(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Oscillator Enable."]
    #[inline(always)]
    pub const fn set_osce(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Clock Output."]
    #[must_use]
    #[inline(always)]
    pub const fn clko(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Clock Output."]
    #[inline(always)]
    pub const fn set_clko(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Oscillator 16pF Load Configure."]
    #[must_use]
    #[inline(always)]
    pub const fn sc16p(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Oscillator 16pF Load Configure."]
    #[inline(always)]
    pub const fn set_sc16p(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Oscillator 8pF Load Configure."]
    #[must_use]
    #[inline(always)]
    pub const fn sc8p(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "Oscillator 8pF Load Configure."]
    #[inline(always)]
    pub const fn set_sc8p(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "Oscillator 4pF Load Configure."]
    #[must_use]
    #[inline(always)]
    pub const fn sc4p(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Oscillator 4pF Load Configure."]
    #[inline(always)]
    pub const fn set_sc4p(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Oscillator 2pF Load Configure."]
    #[must_use]
    #[inline(always)]
    pub const fn sc2p(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Oscillator 2pF Load Configure."]
    #[inline(always)]
    pub const fn set_sc2p(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
}
impl Default for Cr {
    #[inline(always)]
    fn default() -> Cr {
        Cr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Cr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Cr")
            .field("swr", &self.swr())
            .field("wpe", &self.wpe())
            .field("sup", &self.sup())
            .field("um", &self.um())
            .field("wps", &self.wps())
            .field("osce", &self.osce())
            .field("clko", &self.clko())
            .field("sc16p", &self.sc16p())
            .field("sc8p", &self.sc8p())
            .field("sc4p", &self.sc4p())
            .field("sc2p", &self.sc2p())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Cr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Cr {{ swr: {=bool:?}, wpe: {=bool:?}, sup: {=bool:?}, um: {=bool:?}, wps: {=bool:?}, osce: {=bool:?}, clko: {=bool:?}, sc16p: {=bool:?}, sc8p: {=bool:?}, sc4p: {=bool:?}, sc2p: {=bool:?} }}",
            self.swr(),
            self.wpe(),
            self.sup(),
            self.um(),
            self.wps(),
            self.osce(),
            self.clko(),
            self.sc16p(),
            self.sc8p(),
            self.sc4p(),
            self.sc2p()
        )
    }
}
#[doc = "RTC Interrupt Enable Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ier(pub u32);
impl Ier {
    #[doc = "Time Invalid Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn tiie(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Time Invalid Interrupt Enable."]
    #[inline(always)]
    pub const fn set_tiie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Time Overflow Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn toie(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Time Overflow Interrupt Enable."]
    #[inline(always)]
    pub const fn set_toie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Time Alarm Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn taie(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Time Alarm Interrupt Enable."]
    #[inline(always)]
    pub const fn set_taie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Time Seconds Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn tsie(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Time Seconds Interrupt Enable."]
    #[inline(always)]
    pub const fn set_tsie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Wakeup Pin On."]
    #[must_use]
    #[inline(always)]
    pub const fn wpon(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Wakeup Pin On."]
    #[inline(always)]
    pub const fn set_wpon(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
}
impl Default for Ier {
    #[inline(always)]
    fn default() -> Ier {
        Ier(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ier {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ier")
            .field("tiie", &self.tiie())
            .field("toie", &self.toie())
            .field("taie", &self.taie())
            .field("tsie", &self.tsie())
            .field("wpon", &self.wpon())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ier {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ier {{ tiie: {=bool:?}, toie: {=bool:?}, taie: {=bool:?}, tsie: {=bool:?}, wpon: {=bool:?} }}",
            self.tiie(),
            self.toie(),
            self.taie(),
            self.tsie(),
            self.wpon()
        )
    }
}
#[doc = "RTC Lock Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Lr(pub u32);
impl Lr {
    #[doc = "Time Compensation Lock."]
    #[must_use]
    #[inline(always)]
    pub const fn tcl(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Time Compensation Lock."]
    #[inline(always)]
    pub const fn set_tcl(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Control Register Lock."]
    #[must_use]
    #[inline(always)]
    pub const fn crl(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Control Register Lock."]
    #[inline(always)]
    pub const fn set_crl(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Status Register Lock."]
    #[must_use]
    #[inline(always)]
    pub const fn srl(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Status Register Lock."]
    #[inline(always)]
    pub const fn set_srl(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Lock Register Lock."]
    #[must_use]
    #[inline(always)]
    pub const fn lrl(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Lock Register Lock."]
    #[inline(always)]
    pub const fn set_lrl(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
}
impl Default for Lr {
    #[inline(always)]
    fn default() -> Lr {
        Lr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Lr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Lr")
            .field("tcl", &self.tcl())
            .field("crl", &self.crl())
            .field("srl", &self.srl())
            .field("lrl", &self.lrl())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Lr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Lr {{ tcl: {=bool:?}, crl: {=bool:?}, srl: {=bool:?}, lrl: {=bool:?} }}",
            self.tcl(),
            self.crl(),
            self.srl(),
            self.lrl()
        )
    }
}
#[doc = "RTC Read Access Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rar(pub u32);
impl Rar {
    #[doc = "Time Seconds Register Read."]
    #[must_use]
    #[inline(always)]
    pub const fn tsrr(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Time Seconds Register Read."]
    #[inline(always)]
    pub const fn set_tsrr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Time Prescaler Register Read."]
    #[must_use]
    #[inline(always)]
    pub const fn tprr(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Time Prescaler Register Read."]
    #[inline(always)]
    pub const fn set_tprr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Time Alarm Register Read."]
    #[must_use]
    #[inline(always)]
    pub const fn tarr(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Time Alarm Register Read."]
    #[inline(always)]
    pub const fn set_tarr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Time Compensation Register Read."]
    #[must_use]
    #[inline(always)]
    pub const fn tcrr(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Time Compensation Register Read."]
    #[inline(always)]
    pub const fn set_tcrr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Control Register Read."]
    #[must_use]
    #[inline(always)]
    pub const fn crr(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Control Register Read."]
    #[inline(always)]
    pub const fn set_crr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Status Register Read."]
    #[must_use]
    #[inline(always)]
    pub const fn srr(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Status Register Read."]
    #[inline(always)]
    pub const fn set_srr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Lock Register Read."]
    #[must_use]
    #[inline(always)]
    pub const fn lrr(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Lock Register Read."]
    #[inline(always)]
    pub const fn set_lrr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Interrupt Enable Register Read."]
    #[must_use]
    #[inline(always)]
    pub const fn ierr(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Interrupt Enable Register Read."]
    #[inline(always)]
    pub const fn set_ierr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
}
impl Default for Rar {
    #[inline(always)]
    fn default() -> Rar {
        Rar(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Rar {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Rar")
            .field("tsrr", &self.tsrr())
            .field("tprr", &self.tprr())
            .field("tarr", &self.tarr())
            .field("tcrr", &self.tcrr())
            .field("crr", &self.crr())
            .field("srr", &self.srr())
            .field("lrr", &self.lrr())
            .field("ierr", &self.ierr())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Rar {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Rar {{ tsrr: {=bool:?}, tprr: {=bool:?}, tarr: {=bool:?}, tcrr: {=bool:?}, crr: {=bool:?}, srr: {=bool:?}, lrr: {=bool:?}, ierr: {=bool:?} }}",
            self.tsrr(),
            self.tprr(),
            self.tarr(),
            self.tcrr(),
            self.crr(),
            self.srr(),
            self.lrr(),
            self.ierr()
        )
    }
}
#[doc = "RTC Status Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sr(pub u32);
impl Sr {
    #[doc = "Time Invalid Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn tif(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Time Invalid Flag."]
    #[inline(always)]
    pub const fn set_tif(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Time Overflow Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn tof(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Time Overflow Flag."]
    #[inline(always)]
    pub const fn set_tof(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Time Alarm Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn taf(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Time Alarm Flag."]
    #[inline(always)]
    pub const fn set_taf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Time Counter Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn tce(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Time Counter Enable."]
    #[inline(always)]
    pub const fn set_tce(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
}
impl Default for Sr {
    #[inline(always)]
    fn default() -> Sr {
        Sr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Sr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sr")
            .field("tif", &self.tif())
            .field("tof", &self.tof())
            .field("taf", &self.taf())
            .field("tce", &self.tce())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Sr {{ tif: {=bool:?}, tof: {=bool:?}, taf: {=bool:?}, tce: {=bool:?} }}",
            self.tif(),
            self.tof(),
            self.taf(),
            self.tce()
        )
    }
}
#[doc = "RTC Time Alarm Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tar(pub u32);
impl Tar {
    #[doc = "Time Alarm Register."]
    #[must_use]
    #[inline(always)]
    pub const fn tar(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Time Alarm Register."]
    #[inline(always)]
    pub const fn set_tar(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Tar {
    #[inline(always)]
    fn default() -> Tar {
        Tar(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Tar {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Tar").field("tar", &self.tar()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Tar {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Tar {{ tar: {=u32:?} }}", self.tar())
    }
}
#[doc = "RTC Time Compensation Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tcr(pub u32);
impl Tcr {
    #[doc = "Time Compensation Register."]
    #[must_use]
    #[inline(always)]
    pub const fn tcr(&self) -> super::vals::Tcr {
        let val = (self.0 >> 0usize) & 0xff;
        super::vals::Tcr::from_bits(val as u8)
    }
    #[doc = "Time Compensation Register."]
    #[inline(always)]
    pub const fn set_tcr(&mut self, val: super::vals::Tcr) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val.to_bits() as u32) & 0xff) << 0usize);
    }
    #[doc = "Compensation Interval Register."]
    #[must_use]
    #[inline(always)]
    pub const fn cir(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0xff;
        val as u8
    }
    #[doc = "Compensation Interval Register."]
    #[inline(always)]
    pub const fn set_cir(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
    }
    #[doc = "Time Compensation Value."]
    #[must_use]
    #[inline(always)]
    pub const fn tcv(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0xff;
        val as u8
    }
    #[doc = "Time Compensation Value."]
    #[inline(always)]
    pub const fn set_tcv(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
    }
    #[doc = "Compensation Interval Counter."]
    #[must_use]
    #[inline(always)]
    pub const fn cic(&self) -> u8 {
        let val = (self.0 >> 24usize) & 0xff;
        val as u8
    }
    #[doc = "Compensation Interval Counter."]
    #[inline(always)]
    pub const fn set_cic(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
    }
}
impl Default for Tcr {
    #[inline(always)]
    fn default() -> Tcr {
        Tcr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Tcr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Tcr")
            .field("tcr", &self.tcr())
            .field("cir", &self.cir())
            .field("tcv", &self.tcv())
            .field("cic", &self.cic())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Tcr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Tcr {{ tcr: {:?}, cir: {=u8:?}, tcv: {=u8:?}, cic: {=u8:?} }}",
            self.tcr(),
            self.cir(),
            self.tcv(),
            self.cic()
        )
    }
}
#[doc = "RTC Time Prescaler Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tpr(pub u32);
impl Tpr {
    #[doc = "Time Prescaler Register."]
    #[must_use]
    #[inline(always)]
    pub const fn tpr(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Time Prescaler Register."]
    #[inline(always)]
    pub const fn set_tpr(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
}
impl Default for Tpr {
    #[inline(always)]
    fn default() -> Tpr {
        Tpr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Tpr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Tpr").field("tpr", &self.tpr()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Tpr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Tpr {{ tpr: {=u16:?} }}", self.tpr())
    }
}
#[doc = "RTC Time Seconds Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tsr(pub u32);
impl Tsr {
    #[doc = "Time Seconds Register."]
    #[must_use]
    #[inline(always)]
    pub const fn tsr(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Time Seconds Register."]
    #[inline(always)]
    pub const fn set_tsr(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Tsr {
    #[inline(always)]
    fn default() -> Tsr {
        Tsr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Tsr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Tsr").field("tsr", &self.tsr()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Tsr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Tsr {{ tsr: {=u32:?} }}", self.tsr())
    }
}
#[doc = "RTC Write Access Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct War(pub u32);
impl War {
    #[doc = "Time Seconds Register Write."]
    #[must_use]
    #[inline(always)]
    pub const fn tsrw(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Time Seconds Register Write."]
    #[inline(always)]
    pub const fn set_tsrw(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Time Prescaler Register Write."]
    #[must_use]
    #[inline(always)]
    pub const fn tprw(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Time Prescaler Register Write."]
    #[inline(always)]
    pub const fn set_tprw(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Time Alarm Register Write."]
    #[must_use]
    #[inline(always)]
    pub const fn tarw(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Time Alarm Register Write."]
    #[inline(always)]
    pub const fn set_tarw(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Time Compensation Register Write."]
    #[must_use]
    #[inline(always)]
    pub const fn tcrw(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Time Compensation Register Write."]
    #[inline(always)]
    pub const fn set_tcrw(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Control Register Write."]
    #[must_use]
    #[inline(always)]
    pub const fn crw(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Control Register Write."]
    #[inline(always)]
    pub const fn set_crw(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Status Register Write."]
    #[must_use]
    #[inline(always)]
    pub const fn srw(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Status Register Write."]
    #[inline(always)]
    pub const fn set_srw(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Lock Register Write."]
    #[must_use]
    #[inline(always)]
    pub const fn lrw(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Lock Register Write."]
    #[inline(always)]
    pub const fn set_lrw(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Interrupt Enable Register Write."]
    #[must_use]
    #[inline(always)]
    pub const fn ierw(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Interrupt Enable Register Write."]
    #[inline(always)]
    pub const fn set_ierw(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
}
impl Default for War {
    #[inline(always)]
    fn default() -> War {
        War(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for War {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("War")
            .field("tsrw", &self.tsrw())
            .field("tprw", &self.tprw())
            .field("tarw", &self.tarw())
            .field("tcrw", &self.tcrw())
            .field("crw", &self.crw())
            .field("srw", &self.srw())
            .field("lrw", &self.lrw())
            .field("ierw", &self.ierw())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for War {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "War {{ tsrw: {=bool:?}, tprw: {=bool:?}, tarw: {=bool:?}, tcrw: {=bool:?}, crw: {=bool:?}, srw: {=bool:?}, lrw: {=bool:?}, ierw: {=bool:?} }}",
            self.tsrw(),
            self.tprw(),
            self.tarw(),
            self.tcrw(),
            self.crw(),
            self.srw(),
            self.lrw(),
            self.ierw()
        )
    }
}
