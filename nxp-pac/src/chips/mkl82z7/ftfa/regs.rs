#[doc = "Flash Access Segment Number Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Facsn(pub u8);
impl Facsn {
    #[doc = "Number of Segments Indicator."]
    #[must_use]
    #[inline(always)]
    pub const fn numsg(&self) -> super::vals::Numsg {
        let val = (self.0 >> 0usize) & 0xff;
        super::vals::Numsg::from_bits(val as u8)
    }
    #[doc = "Number of Segments Indicator."]
    #[inline(always)]
    pub const fn set_numsg(&mut self, val: super::vals::Numsg) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val.to_bits() as u8) & 0xff) << 0usize);
    }
}
impl Default for Facsn {
    #[inline(always)]
    fn default() -> Facsn {
        Facsn(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Facsn {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Facsn")
            .field("numsg", &self.numsg())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Facsn {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Facsn {{ numsg: {:?} }}", self.numsg())
    }
}
#[doc = "Flash Access Segment Size Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Facss(pub u8);
impl Facss {
    #[doc = "Segment Size."]
    #[must_use]
    #[inline(always)]
    pub const fn sgsize(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Segment Size."]
    #[inline(always)]
    pub const fn set_sgsize(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u8) & 0xff) << 0usize);
    }
}
impl Default for Facss {
    #[inline(always)]
    fn default() -> Facss {
        Facss(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Facss {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Facss")
            .field("sgsize", &self.sgsize())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Facss {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Facss {{ sgsize: {=u8:?} }}", self.sgsize())
    }
}
#[doc = "Flash Common Command Object Registers."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fccob(pub u8);
impl Fccob {
    #[doc = "The FCCOB register provides a command code and relevant parameters to the memory controller."]
    #[must_use]
    #[inline(always)]
    pub const fn cco_bn(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "The FCCOB register provides a command code and relevant parameters to the memory controller."]
    #[inline(always)]
    pub const fn set_cco_bn(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u8) & 0xff) << 0usize);
    }
}
impl Default for Fccob {
    #[inline(always)]
    fn default() -> Fccob {
        Fccob(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Fccob {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fccob")
            .field("cco_bn", &self.cco_bn())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fccob {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Fccob {{ cco_bn: {=u8:?} }}", self.cco_bn())
    }
}
#[doc = "Flash Configuration Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fcnfg(pub u8);
impl Fcnfg {
    #[doc = "Erase Suspend."]
    #[must_use]
    #[inline(always)]
    pub const fn erssusp(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Erase Suspend."]
    #[inline(always)]
    pub const fn set_erssusp(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u8) & 0x01) << 4usize);
    }
    #[doc = "Erase All Request."]
    #[must_use]
    #[inline(always)]
    pub const fn ersareq(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Erase All Request."]
    #[inline(always)]
    pub const fn set_ersareq(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "Read Collision Error Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn rdcollie(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Read Collision Error Interrupt Enable."]
    #[inline(always)]
    pub const fn set_rdcollie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
    #[doc = "Command Complete Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn ccie(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Command Complete Interrupt Enable."]
    #[inline(always)]
    pub const fn set_ccie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for Fcnfg {
    #[inline(always)]
    fn default() -> Fcnfg {
        Fcnfg(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Fcnfg {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fcnfg")
            .field("erssusp", &self.erssusp())
            .field("ersareq", &self.ersareq())
            .field("rdcollie", &self.rdcollie())
            .field("ccie", &self.ccie())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fcnfg {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Fcnfg {{ erssusp: {=bool:?}, ersareq: {=bool:?}, rdcollie: {=bool:?}, ccie: {=bool:?} }}",
            self.erssusp(),
            self.ersareq(),
            self.rdcollie(),
            self.ccie()
        )
    }
}
#[doc = "Flash Option Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fopt(pub u8);
impl Fopt {
    #[doc = "Nonvolatile Option."]
    #[must_use]
    #[inline(always)]
    pub const fn opt(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Nonvolatile Option."]
    #[inline(always)]
    pub const fn set_opt(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u8) & 0xff) << 0usize);
    }
}
impl Default for Fopt {
    #[inline(always)]
    fn default() -> Fopt {
        Fopt(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Fopt {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fopt").field("opt", &self.opt()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fopt {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Fopt {{ opt: {=u8:?} }}", self.opt())
    }
}
#[doc = "Program Flash Protection Registers."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fprot(pub u8);
impl Fprot {
    #[doc = "Program Flash Region Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn prot(&self) -> super::vals::Prot {
        let val = (self.0 >> 0usize) & 0xff;
        super::vals::Prot::from_bits(val as u8)
    }
    #[doc = "Program Flash Region Protect."]
    #[inline(always)]
    pub const fn set_prot(&mut self, val: super::vals::Prot) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val.to_bits() as u8) & 0xff) << 0usize);
    }
}
impl Default for Fprot {
    #[inline(always)]
    fn default() -> Fprot {
        Fprot(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Fprot {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fprot").field("prot", &self.prot()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fprot {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Fprot {{ prot: {:?} }}", self.prot())
    }
}
#[doc = "Flash Security Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fsec(pub u8);
impl Fsec {
    #[doc = "Flash Security."]
    #[must_use]
    #[inline(always)]
    pub const fn sec(&self) -> super::vals::Sec {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::Sec::from_bits(val as u8)
    }
    #[doc = "Flash Security."]
    #[inline(always)]
    pub const fn set_sec(&mut self, val: super::vals::Sec) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u8) & 0x03) << 0usize);
    }
    #[doc = "Freescale Failure Analysis Access Code."]
    #[must_use]
    #[inline(always)]
    pub const fn fslacc(&self) -> super::vals::Fslacc {
        let val = (self.0 >> 2usize) & 0x03;
        super::vals::Fslacc::from_bits(val as u8)
    }
    #[doc = "Freescale Failure Analysis Access Code."]
    #[inline(always)]
    pub const fn set_fslacc(&mut self, val: super::vals::Fslacc) {
        self.0 = (self.0 & !(0x03 << 2usize)) | (((val.to_bits() as u8) & 0x03) << 2usize);
    }
    #[doc = "Mass Erase Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn meen(&self) -> super::vals::Meen {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Meen::from_bits(val as u8)
    }
    #[doc = "Mass Erase Enable."]
    #[inline(always)]
    pub const fn set_meen(&mut self, val: super::vals::Meen) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u8) & 0x03) << 4usize);
    }
    #[doc = "Backdoor Key Security Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn keyen(&self) -> super::vals::Keyen {
        let val = (self.0 >> 6usize) & 0x03;
        super::vals::Keyen::from_bits(val as u8)
    }
    #[doc = "Backdoor Key Security Enable."]
    #[inline(always)]
    pub const fn set_keyen(&mut self, val: super::vals::Keyen) {
        self.0 = (self.0 & !(0x03 << 6usize)) | (((val.to_bits() as u8) & 0x03) << 6usize);
    }
}
impl Default for Fsec {
    #[inline(always)]
    fn default() -> Fsec {
        Fsec(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Fsec {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fsec")
            .field("sec", &self.sec())
            .field("fslacc", &self.fslacc())
            .field("meen", &self.meen())
            .field("keyen", &self.keyen())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fsec {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Fsec {{ sec: {:?}, fslacc: {:?}, meen: {:?}, keyen: {:?} }}",
            self.sec(),
            self.fslacc(),
            self.meen(),
            self.keyen()
        )
    }
}
#[doc = "Flash Status Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fstat(pub u8);
impl Fstat {
    #[doc = "Memory Controller Command Completion Status Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn mgstat0(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Memory Controller Command Completion Status Flag."]
    #[inline(always)]
    pub const fn set_mgstat0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "Flash Protection Violation Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn fpviol(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Flash Protection Violation Flag."]
    #[inline(always)]
    pub const fn set_fpviol(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u8) & 0x01) << 4usize);
    }
    #[doc = "Flash Access Error Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn accerr(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Flash Access Error Flag."]
    #[inline(always)]
    pub const fn set_accerr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "Flash Read Collision Error Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn rdcolerr(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Flash Read Collision Error Flag."]
    #[inline(always)]
    pub const fn set_rdcolerr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
    #[doc = "Command Complete Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn ccif(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Command Complete Interrupt Flag."]
    #[inline(always)]
    pub const fn set_ccif(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for Fstat {
    #[inline(always)]
    fn default() -> Fstat {
        Fstat(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Fstat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fstat")
            .field("mgstat0", &self.mgstat0())
            .field("fpviol", &self.fpviol())
            .field("accerr", &self.accerr())
            .field("rdcolerr", &self.rdcolerr())
            .field("ccif", &self.ccif())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fstat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Fstat {{ mgstat0: {=bool:?}, fpviol: {=bool:?}, accerr: {=bool:?}, rdcolerr: {=bool:?}, ccif: {=bool:?} }}",
            self.mgstat0(),
            self.fpviol(),
            self.accerr(),
            self.rdcolerr(),
            self.ccif()
        )
    }
}
#[doc = "Supervisor-only Access Registers."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sacc(pub u8);
impl Sacc {
    #[doc = "Supervisor-only access control."]
    #[must_use]
    #[inline(always)]
    pub const fn sa(&self) -> super::vals::Sa {
        let val = (self.0 >> 0usize) & 0xff;
        super::vals::Sa::from_bits(val as u8)
    }
    #[doc = "Supervisor-only access control."]
    #[inline(always)]
    pub const fn set_sa(&mut self, val: super::vals::Sa) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val.to_bits() as u8) & 0xff) << 0usize);
    }
}
impl Default for Sacc {
    #[inline(always)]
    fn default() -> Sacc {
        Sacc(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Sacc {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sacc").field("sa", &self.sa()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sacc {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Sacc {{ sa: {:?} }}", self.sa())
    }
}
#[doc = "Execute-only Access Registers."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Xacc(pub u8);
impl Xacc {
    #[doc = "Execute-only access control."]
    #[must_use]
    #[inline(always)]
    pub const fn xa(&self) -> super::vals::Xa {
        let val = (self.0 >> 0usize) & 0xff;
        super::vals::Xa::from_bits(val as u8)
    }
    #[doc = "Execute-only access control."]
    #[inline(always)]
    pub const fn set_xa(&mut self, val: super::vals::Xa) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val.to_bits() as u8) & 0xff) << 0usize);
    }
}
impl Default for Xacc {
    #[inline(always)]
    fn default() -> Xacc {
        Xacc(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Xacc {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Xacc").field("xa", &self.xa()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Xacc {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Xacc {{ xa: {:?} }}", self.xa())
    }
}
