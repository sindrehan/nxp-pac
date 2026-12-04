#[doc = "Authentication Status Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Authstat(pub u32);
impl Authstat {
    #[doc = "Connected to DBGEN."]
    #[must_use]
    #[inline(always)]
    pub const fn bit0(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Connected to DBGEN."]
    #[inline(always)]
    pub const fn set_bit0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "BIT2."]
    #[must_use]
    #[inline(always)]
    pub const fn bit2(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "BIT2."]
    #[inline(always)]
    pub const fn set_bit2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
}
impl Default for Authstat {
    #[inline(always)]
    fn default() -> Authstat {
        Authstat(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Authstat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Authstat")
            .field("bit0", &self.bit0())
            .field("bit2", &self.bit2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Authstat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Authstat {{ bit0: {=bool:?}, bit2: {=bool:?} }}",
            self.bit0(),
            self.bit2()
        )
    }
}
#[doc = "MTB Base Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Base(pub u32);
impl Base {
    #[doc = "BASEADDR."]
    #[must_use]
    #[inline(always)]
    pub const fn baseaddr(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "BASEADDR."]
    #[inline(always)]
    pub const fn set_baseaddr(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Base {
    #[inline(always)]
    fn default() -> Base {
        Base(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Base {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Base")
            .field("baseaddr", &self.baseaddr())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Base {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Base {{ baseaddr: {=u32:?} }}", self.baseaddr())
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
#[doc = "Device Architecture Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Devicearch(pub u32);
impl Devicearch {
    #[doc = "DEVICEARCH."]
    #[must_use]
    #[inline(always)]
    pub const fn devicearch(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "DEVICEARCH."]
    #[inline(always)]
    pub const fn set_devicearch(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Devicearch {
    #[inline(always)]
    fn default() -> Devicearch {
        Devicearch(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Devicearch {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Devicearch")
            .field("devicearch", &self.devicearch())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Devicearch {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Devicearch {{ devicearch: {=u32:?} }}",
            self.devicearch()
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
#[doc = "MTB Flow Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Flow(pub u32);
impl Flow {
    #[doc = "AUTOSTOP."]
    #[must_use]
    #[inline(always)]
    pub const fn autostop(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "AUTOSTOP."]
    #[inline(always)]
    pub const fn set_autostop(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "AUTOHALT."]
    #[must_use]
    #[inline(always)]
    pub const fn autohalt(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "AUTOHALT."]
    #[inline(always)]
    pub const fn set_autohalt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "WATERMARK\\[28:0\\]."]
    #[must_use]
    #[inline(always)]
    pub const fn watermark(&self) -> u32 {
        let val = (self.0 >> 3usize) & 0x1fff_ffff;
        val as u32
    }
    #[doc = "WATERMARK\\[28:0\\]."]
    #[inline(always)]
    pub const fn set_watermark(&mut self, val: u32) {
        self.0 = (self.0 & !(0x1fff_ffff << 3usize)) | (((val as u32) & 0x1fff_ffff) << 3usize);
    }
}
impl Default for Flow {
    #[inline(always)]
    fn default() -> Flow {
        Flow(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Flow {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Flow")
            .field("autostop", &self.autostop())
            .field("autohalt", &self.autohalt())
            .field("watermark", &self.watermark())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Flow {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Flow {{ autostop: {=bool:?}, autohalt: {=bool:?}, watermark: {=u32:?} }}",
            self.autostop(),
            self.autohalt(),
            self.watermark()
        )
    }
}
#[doc = "Lock Access Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Lockaccess(pub u32);
impl Lockaccess {
    #[doc = "Hardwired to 0x0000_0000."]
    #[must_use]
    #[inline(always)]
    pub const fn lockaccess(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Hardwired to 0x0000_0000."]
    #[inline(always)]
    pub const fn set_lockaccess(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Lockaccess {
    #[inline(always)]
    fn default() -> Lockaccess {
        Lockaccess(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Lockaccess {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Lockaccess")
            .field("lockaccess", &self.lockaccess())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Lockaccess {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Lockaccess {{ lockaccess: {=u32:?} }}",
            self.lockaccess()
        )
    }
}
#[doc = "Lock Status Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Lockstat(pub u32);
impl Lockstat {
    #[doc = "LOCKSTAT."]
    #[must_use]
    #[inline(always)]
    pub const fn lockstat(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "LOCKSTAT."]
    #[inline(always)]
    pub const fn set_lockstat(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Lockstat {
    #[inline(always)]
    fn default() -> Lockstat {
        Lockstat(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Lockstat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Lockstat")
            .field("lockstat", &self.lockstat())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Lockstat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Lockstat {{ lockstat: {=u32:?} }}", self.lockstat())
    }
}
#[doc = "MTB Master Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Master(pub u32);
impl Master {
    #[doc = "Mask."]
    #[must_use]
    #[inline(always)]
    pub const fn mask(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x1f;
        val as u8
    }
    #[doc = "Mask."]
    #[inline(always)]
    pub const fn set_mask(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
    }
    #[doc = "Trace Start Input Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn tstarten(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Trace Start Input Enable."]
    #[inline(always)]
    pub const fn set_tstarten(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Trace Stop Input Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn tstopen(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Trace Stop Input Enable."]
    #[inline(always)]
    pub const fn set_tstopen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Special Function Register Write Privilege."]
    #[must_use]
    #[inline(always)]
    pub const fn sfrwpriv(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Special Function Register Write Privilege."]
    #[inline(always)]
    pub const fn set_sfrwpriv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "RAM Privilege."]
    #[must_use]
    #[inline(always)]
    pub const fn rampriv(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "RAM Privilege."]
    #[inline(always)]
    pub const fn set_rampriv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Halt Request."]
    #[must_use]
    #[inline(always)]
    pub const fn haltreq(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Halt Request."]
    #[inline(always)]
    pub const fn set_haltreq(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Main Trace Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn en(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Main Trace Enable."]
    #[inline(always)]
    pub const fn set_en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Master {
    #[inline(always)]
    fn default() -> Master {
        Master(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Master {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Master")
            .field("mask", &self.mask())
            .field("tstarten", &self.tstarten())
            .field("tstopen", &self.tstopen())
            .field("sfrwpriv", &self.sfrwpriv())
            .field("rampriv", &self.rampriv())
            .field("haltreq", &self.haltreq())
            .field("en", &self.en())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Master {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Master {{ mask: {=u8:?}, tstarten: {=bool:?}, tstopen: {=bool:?}, sfrwpriv: {=bool:?}, rampriv: {=bool:?}, haltreq: {=bool:?}, en: {=bool:?} }}",
            self.mask(),
            self.tstarten(),
            self.tstopen(),
            self.sfrwpriv(),
            self.rampriv(),
            self.haltreq(),
            self.en()
        )
    }
}
#[doc = "Integration Mode Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Modectrl(pub u32);
impl Modectrl {
    #[doc = "MODECTRL."]
    #[must_use]
    #[inline(always)]
    pub const fn modectrl(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "MODECTRL."]
    #[inline(always)]
    pub const fn set_modectrl(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Modectrl {
    #[inline(always)]
    fn default() -> Modectrl {
        Modectrl(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Modectrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Modectrl")
            .field("modectrl", &self.modectrl())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Modectrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Modectrl {{ modectrl: {=u32:?} }}", self.modectrl())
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
#[doc = "MTB Position Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Position(pub u32);
impl Position {
    #[doc = "WRAP."]
    #[must_use]
    #[inline(always)]
    pub const fn wrap(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "WRAP."]
    #[inline(always)]
    pub const fn set_wrap(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Trace Packet Address Pointer\\[28:0\\]."]
    #[must_use]
    #[inline(always)]
    pub const fn pointer(&self) -> u32 {
        let val = (self.0 >> 3usize) & 0x1fff_ffff;
        val as u32
    }
    #[doc = "Trace Packet Address Pointer\\[28:0\\]."]
    #[inline(always)]
    pub const fn set_pointer(&mut self, val: u32) {
        self.0 = (self.0 & !(0x1fff_ffff << 3usize)) | (((val as u32) & 0x1fff_ffff) << 3usize);
    }
}
impl Default for Position {
    #[inline(always)]
    fn default() -> Position {
        Position(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Position {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Position")
            .field("wrap", &self.wrap())
            .field("pointer", &self.pointer())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Position {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Position {{ wrap: {=bool:?}, pointer: {=u32:?} }}",
            self.wrap(),
            self.pointer()
        )
    }
}
#[doc = "Claim TAG Clear Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tagclear(pub u32);
impl Tagclear {
    #[doc = "TAGCLEAR."]
    #[must_use]
    #[inline(always)]
    pub const fn tagclear(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "TAGCLEAR."]
    #[inline(always)]
    pub const fn set_tagclear(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Tagclear {
    #[inline(always)]
    fn default() -> Tagclear {
        Tagclear(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Tagclear {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Tagclear")
            .field("tagclear", &self.tagclear())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Tagclear {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Tagclear {{ tagclear: {=u32:?} }}", self.tagclear())
    }
}
#[doc = "Claim TAG Set Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tagset(pub u32);
impl Tagset {
    #[doc = "TAGSET."]
    #[must_use]
    #[inline(always)]
    pub const fn tagset(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "TAGSET."]
    #[inline(always)]
    pub const fn set_tagset(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Tagset {
    #[inline(always)]
    fn default() -> Tagset {
        Tagset(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Tagset {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Tagset")
            .field("tagset", &self.tagset())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Tagset {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Tagset {{ tagset: {=u32:?} }}", self.tagset())
    }
}
