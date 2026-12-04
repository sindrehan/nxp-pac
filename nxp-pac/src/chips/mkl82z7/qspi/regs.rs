#[doc = "Buffer Generic Configuration Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Bfgencr(pub u32);
impl Bfgencr {
    #[doc = "Points to a sequence in the Look-up-table."]
    #[must_use]
    #[inline(always)]
    pub const fn seqid(&self) -> u8 {
        let val = (self.0 >> 12usize) & 0x0f;
        val as u8
    }
    #[doc = "Points to a sequence in the Look-up-table."]
    #[inline(always)]
    pub const fn set_seqid(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 12usize)) | (((val as u32) & 0x0f) << 12usize);
    }
    #[doc = "When set, a transaction to two serial flash devices is triggered in parallel mode."]
    #[must_use]
    #[inline(always)]
    pub const fn par_en(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "When set, a transaction to two serial flash devices is triggered in parallel mode."]
    #[inline(always)]
    pub const fn set_par_en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
}
impl Default for Bfgencr {
    #[inline(always)]
    fn default() -> Bfgencr {
        Bfgencr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Bfgencr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Bfgencr")
            .field("seqid", &self.seqid())
            .field("par_en", &self.par_en())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Bfgencr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Bfgencr {{ seqid: {=u8:?}, par_en: {=bool:?} }}",
            self.seqid(),
            self.par_en()
        )
    }
}
#[doc = "Buffer0 Configuration Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Buf0cr(pub u32);
impl Buf0cr {
    #[doc = "Master ID."]
    #[must_use]
    #[inline(always)]
    pub const fn mstrid(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Master ID."]
    #[inline(always)]
    pub const fn set_mstrid(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
    #[doc = "AHB data transfer size."]
    #[must_use]
    #[inline(always)]
    pub const fn adatsz(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0x7f;
        val as u8
    }
    #[doc = "AHB data transfer size."]
    #[inline(always)]
    pub const fn set_adatsz(&mut self, val: u8) {
        self.0 = (self.0 & !(0x7f << 8usize)) | (((val as u32) & 0x7f) << 8usize);
    }
    #[doc = "High Priority Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn hp_en(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "High Priority Enable."]
    #[inline(always)]
    pub const fn set_hp_en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Buf0cr {
    #[inline(always)]
    fn default() -> Buf0cr {
        Buf0cr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Buf0cr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Buf0cr")
            .field("mstrid", &self.mstrid())
            .field("adatsz", &self.adatsz())
            .field("hp_en", &self.hp_en())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Buf0cr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Buf0cr {{ mstrid: {=u8:?}, adatsz: {=u8:?}, hp_en: {=bool:?} }}",
            self.mstrid(),
            self.adatsz(),
            self.hp_en()
        )
    }
}
#[doc = "Buffer0 Top Index Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Buf0ind(pub u32);
impl Buf0ind {
    #[doc = "Top index of buffer 0."]
    #[must_use]
    #[inline(always)]
    pub const fn tpindx0(&self) -> u32 {
        let val = (self.0 >> 3usize) & 0x1fff_ffff;
        val as u32
    }
    #[doc = "Top index of buffer 0."]
    #[inline(always)]
    pub const fn set_tpindx0(&mut self, val: u32) {
        self.0 = (self.0 & !(0x1fff_ffff << 3usize)) | (((val as u32) & 0x1fff_ffff) << 3usize);
    }
}
impl Default for Buf0ind {
    #[inline(always)]
    fn default() -> Buf0ind {
        Buf0ind(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Buf0ind {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Buf0ind")
            .field("tpindx0", &self.tpindx0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Buf0ind {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Buf0ind {{ tpindx0: {=u32:?} }}", self.tpindx0())
    }
}
#[doc = "Buffer1 Configuration Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Buf1cr(pub u32);
impl Buf1cr {
    #[doc = "Master ID."]
    #[must_use]
    #[inline(always)]
    pub const fn mstrid(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Master ID."]
    #[inline(always)]
    pub const fn set_mstrid(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
    #[doc = "AHB data transfer size."]
    #[must_use]
    #[inline(always)]
    pub const fn adatsz(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0x7f;
        val as u8
    }
    #[doc = "AHB data transfer size."]
    #[inline(always)]
    pub const fn set_adatsz(&mut self, val: u8) {
        self.0 = (self.0 & !(0x7f << 8usize)) | (((val as u32) & 0x7f) << 8usize);
    }
}
impl Default for Buf1cr {
    #[inline(always)]
    fn default() -> Buf1cr {
        Buf1cr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Buf1cr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Buf1cr")
            .field("mstrid", &self.mstrid())
            .field("adatsz", &self.adatsz())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Buf1cr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Buf1cr {{ mstrid: {=u8:?}, adatsz: {=u8:?} }}",
            self.mstrid(),
            self.adatsz()
        )
    }
}
#[doc = "Buffer1 Top Index Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Buf1ind(pub u32);
impl Buf1ind {
    #[doc = "Top index of buffer 1."]
    #[must_use]
    #[inline(always)]
    pub const fn tpindx1(&self) -> u32 {
        let val = (self.0 >> 3usize) & 0x1fff_ffff;
        val as u32
    }
    #[doc = "Top index of buffer 1."]
    #[inline(always)]
    pub const fn set_tpindx1(&mut self, val: u32) {
        self.0 = (self.0 & !(0x1fff_ffff << 3usize)) | (((val as u32) & 0x1fff_ffff) << 3usize);
    }
}
impl Default for Buf1ind {
    #[inline(always)]
    fn default() -> Buf1ind {
        Buf1ind(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Buf1ind {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Buf1ind")
            .field("tpindx1", &self.tpindx1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Buf1ind {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Buf1ind {{ tpindx1: {=u32:?} }}", self.tpindx1())
    }
}
#[doc = "Buffer2 Configuration Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Buf2cr(pub u32);
impl Buf2cr {
    #[doc = "Master ID."]
    #[must_use]
    #[inline(always)]
    pub const fn mstrid(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Master ID."]
    #[inline(always)]
    pub const fn set_mstrid(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
    #[doc = "AHB data transfer size."]
    #[must_use]
    #[inline(always)]
    pub const fn adatsz(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0x7f;
        val as u8
    }
    #[doc = "AHB data transfer size."]
    #[inline(always)]
    pub const fn set_adatsz(&mut self, val: u8) {
        self.0 = (self.0 & !(0x7f << 8usize)) | (((val as u32) & 0x7f) << 8usize);
    }
}
impl Default for Buf2cr {
    #[inline(always)]
    fn default() -> Buf2cr {
        Buf2cr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Buf2cr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Buf2cr")
            .field("mstrid", &self.mstrid())
            .field("adatsz", &self.adatsz())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Buf2cr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Buf2cr {{ mstrid: {=u8:?}, adatsz: {=u8:?} }}",
            self.mstrid(),
            self.adatsz()
        )
    }
}
#[doc = "Buffer2 Top Index Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Buf2ind(pub u32);
impl Buf2ind {
    #[doc = "Top index of buffer 2."]
    #[must_use]
    #[inline(always)]
    pub const fn tpindx2(&self) -> u32 {
        let val = (self.0 >> 3usize) & 0x1fff_ffff;
        val as u32
    }
    #[doc = "Top index of buffer 2."]
    #[inline(always)]
    pub const fn set_tpindx2(&mut self, val: u32) {
        self.0 = (self.0 & !(0x1fff_ffff << 3usize)) | (((val as u32) & 0x1fff_ffff) << 3usize);
    }
}
impl Default for Buf2ind {
    #[inline(always)]
    fn default() -> Buf2ind {
        Buf2ind(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Buf2ind {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Buf2ind")
            .field("tpindx2", &self.tpindx2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Buf2ind {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Buf2ind {{ tpindx2: {=u32:?} }}", self.tpindx2())
    }
}
#[doc = "Buffer3 Configuration Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Buf3cr(pub u32);
impl Buf3cr {
    #[doc = "Master ID."]
    #[must_use]
    #[inline(always)]
    pub const fn mstrid(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Master ID."]
    #[inline(always)]
    pub const fn set_mstrid(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
    #[doc = "AHB data transfer size."]
    #[must_use]
    #[inline(always)]
    pub const fn adatsz(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0x7f;
        val as u8
    }
    #[doc = "AHB data transfer size."]
    #[inline(always)]
    pub const fn set_adatsz(&mut self, val: u8) {
        self.0 = (self.0 & !(0x7f << 8usize)) | (((val as u32) & 0x7f) << 8usize);
    }
    #[doc = "All master enable."]
    #[must_use]
    #[inline(always)]
    pub const fn allmst(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "All master enable."]
    #[inline(always)]
    pub const fn set_allmst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Buf3cr {
    #[inline(always)]
    fn default() -> Buf3cr {
        Buf3cr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Buf3cr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Buf3cr")
            .field("mstrid", &self.mstrid())
            .field("adatsz", &self.adatsz())
            .field("allmst", &self.allmst())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Buf3cr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Buf3cr {{ mstrid: {=u8:?}, adatsz: {=u8:?}, allmst: {=bool:?} }}",
            self.mstrid(),
            self.adatsz(),
            self.allmst()
        )
    }
}
#[doc = "Data Learn Pattern Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dlpr(pub u32);
impl Dlpr {
    #[doc = "Data Learning Pattern Value: This value is used for data learning in DDR and DQS mode."]
    #[must_use]
    #[inline(always)]
    pub const fn dlpv(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Data Learning Pattern Value: This value is used for data learning in DDR and DQS mode."]
    #[inline(always)]
    pub const fn set_dlpv(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Dlpr {
    #[inline(always)]
    fn default() -> Dlpr {
        Dlpr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Dlpr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Dlpr").field("dlpv", &self.dlpv()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dlpr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Dlpr {{ dlpv: {=u32:?} }}", self.dlpv())
    }
}
#[doc = "Flash Configuration Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Flshcr(pub u32);
impl Flshcr {
    #[doc = "Serial flash CS setup time in terms of serial flash clock cycles."]
    #[must_use]
    #[inline(always)]
    pub const fn tcss(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Serial flash CS setup time in terms of serial flash clock cycles."]
    #[inline(always)]
    pub const fn set_tcss(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
    #[doc = "Serial flash CS hold time in terms of serial flash clock cycles."]
    #[must_use]
    #[inline(always)]
    pub const fn tcsh(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0x0f;
        val as u8
    }
    #[doc = "Serial flash CS hold time in terms of serial flash clock cycles."]
    #[inline(always)]
    pub const fn set_tcsh(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
    }
    #[doc = "Serial flash data in hold time."]
    #[must_use]
    #[inline(always)]
    pub const fn tdh(&self) -> super::vals::Tdh {
        let val = (self.0 >> 16usize) & 0x03;
        super::vals::Tdh::from_bits(val as u8)
    }
    #[doc = "Serial flash data in hold time."]
    #[inline(always)]
    pub const fn set_tdh(&mut self, val: super::vals::Tdh) {
        self.0 = (self.0 & !(0x03 << 16usize)) | (((val.to_bits() as u32) & 0x03) << 16usize);
    }
}
impl Default for Flshcr {
    #[inline(always)]
    fn default() -> Flshcr {
        Flshcr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Flshcr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Flshcr")
            .field("tcss", &self.tcss())
            .field("tcsh", &self.tcsh())
            .field("tdh", &self.tdh())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Flshcr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Flshcr {{ tcss: {=u8:?}, tcsh: {=u8:?}, tdh: {:?} }}",
            self.tcss(),
            self.tcsh(),
            self.tdh()
        )
    }
}
#[doc = "Flag Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fr(pub u32);
impl Fr {
    #[doc = "IP Command Transaction Finished Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn tff(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "IP Command Transaction Finished Flag."]
    #[inline(always)]
    pub const fn set_tff(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "IP Command Trigger during AHB Grant Error Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn ipgef(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "IP Command Trigger during AHB Grant Error Flag."]
    #[inline(always)]
    pub const fn set_ipgef(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "IP Command Trigger could not be executed Error Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn ipief(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "IP Command Trigger could not be executed Error Flag."]
    #[inline(always)]
    pub const fn set_ipief(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "IP Command Trigger during AHB Access Error Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn ipaef(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "IP Command Trigger during AHB Access Error Flag."]
    #[inline(always)]
    pub const fn set_ipaef(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "IP Command Usage Error Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn iuef(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "IP Command Usage Error Flag."]
    #[inline(always)]
    pub const fn set_iuef(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "AHB Buffer Overflow Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn abof(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "AHB Buffer Overflow Flag."]
    #[inline(always)]
    pub const fn set_abof(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "AHB Illegal Burst Size Error Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn aibsef(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "AHB Illegal Burst Size Error Flag."]
    #[inline(always)]
    pub const fn set_aibsef(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "AHB Illegal transaction error flag."]
    #[must_use]
    #[inline(always)]
    pub const fn aitef(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "AHB Illegal transaction error flag."]
    #[inline(always)]
    pub const fn set_aitef(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "AHB Sequence Error Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn absef(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "AHB Sequence Error Flag."]
    #[inline(always)]
    pub const fn set_absef(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "RX Buffer Drain Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn rbdf(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "RX Buffer Drain Flag."]
    #[inline(always)]
    pub const fn set_rbdf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "RX Buffer Overflow Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn rbof(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "RX Buffer Overflow Flag."]
    #[inline(always)]
    pub const fn set_rbof(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Illegal Instruction Error Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn illine(&self) -> bool {
        let val = (self.0 >> 23usize) & 0x01;
        val != 0
    }
    #[doc = "Illegal Instruction Error Flag."]
    #[inline(always)]
    pub const fn set_illine(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
    }
    #[doc = "TX Buffer Underrun Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn tbuf(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "TX Buffer Underrun Flag."]
    #[inline(always)]
    pub const fn set_tbuf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "TX Buffer Fill Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn tbff(&self) -> bool {
        let val = (self.0 >> 27usize) & 0x01;
        val != 0
    }
    #[doc = "TX Buffer Fill Flag."]
    #[inline(always)]
    pub const fn set_tbff(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
    }
    #[doc = "Data Learning Pattern Failure Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn dlpff(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Data Learning Pattern Failure Flag."]
    #[inline(always)]
    pub const fn set_dlpff(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Fr {
    #[inline(always)]
    fn default() -> Fr {
        Fr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Fr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fr")
            .field("tff", &self.tff())
            .field("ipgef", &self.ipgef())
            .field("ipief", &self.ipief())
            .field("ipaef", &self.ipaef())
            .field("iuef", &self.iuef())
            .field("abof", &self.abof())
            .field("aibsef", &self.aibsef())
            .field("aitef", &self.aitef())
            .field("absef", &self.absef())
            .field("rbdf", &self.rbdf())
            .field("rbof", &self.rbof())
            .field("illine", &self.illine())
            .field("tbuf", &self.tbuf())
            .field("tbff", &self.tbff())
            .field("dlpff", &self.dlpff())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Fr {{ tff: {=bool:?}, ipgef: {=bool:?}, ipief: {=bool:?}, ipaef: {=bool:?}, iuef: {=bool:?}, abof: {=bool:?}, aibsef: {=bool:?}, aitef: {=bool:?}, absef: {=bool:?}, rbdf: {=bool:?}, rbof: {=bool:?}, illine: {=bool:?}, tbuf: {=bool:?}, tbff: {=bool:?}, dlpff: {=bool:?} }}",
            self.tff(),
            self.ipgef(),
            self.ipief(),
            self.ipaef(),
            self.iuef(),
            self.abof(),
            self.aibsef(),
            self.aitef(),
            self.absef(),
            self.rbdf(),
            self.rbof(),
            self.illine(),
            self.tbuf(),
            self.tbff(),
            self.dlpff()
        )
    }
}
#[doc = "IP Configuration Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ipcr(pub u32);
impl Ipcr {
    #[doc = "IP data transfer size. Defines the data transfer size in bytes of the IP command."]
    #[must_use]
    #[inline(always)]
    pub const fn idatsz(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "IP data transfer size. Defines the data transfer size in bytes of the IP command."]
    #[inline(always)]
    pub const fn set_idatsz(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
    #[doc = "When set, a transaction to two serial flash devices is triggered in parallel mode."]
    #[must_use]
    #[inline(always)]
    pub const fn par_en(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "When set, a transaction to two serial flash devices is triggered in parallel mode."]
    #[inline(always)]
    pub const fn set_par_en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Points to a sequence in the Look-up table."]
    #[must_use]
    #[inline(always)]
    pub const fn seqid(&self) -> u8 {
        let val = (self.0 >> 24usize) & 0x0f;
        val as u8
    }
    #[doc = "Points to a sequence in the Look-up table."]
    #[inline(always)]
    pub const fn set_seqid(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 24usize)) | (((val as u32) & 0x0f) << 24usize);
    }
}
impl Default for Ipcr {
    #[inline(always)]
    fn default() -> Ipcr {
        Ipcr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ipcr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ipcr")
            .field("idatsz", &self.idatsz())
            .field("par_en", &self.par_en())
            .field("seqid", &self.seqid())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ipcr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ipcr {{ idatsz: {=u16:?}, par_en: {=bool:?}, seqid: {=u8:?} }}",
            self.idatsz(),
            self.par_en(),
            self.seqid()
        )
    }
}
#[doc = "LUT Lock Configuration Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Lckcr(pub u32);
impl Lckcr {
    #[doc = "Locks the LUT when the following condition is met: This register is written just after the LUTKEYLUT Key Register The LUT key register was written with 0x5AF05AF0 key."]
    #[must_use]
    #[inline(always)]
    pub const fn lock(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Locks the LUT when the following condition is met: This register is written just after the LUTKEYLUT Key Register The LUT key register was written with 0x5AF05AF0 key."]
    #[inline(always)]
    pub const fn set_lock(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Unlocks the LUT when the following two conditions are met: 1."]
    #[must_use]
    #[inline(always)]
    pub const fn unlock(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Unlocks the LUT when the following two conditions are met: 1."]
    #[inline(always)]
    pub const fn set_unlock(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
}
impl Default for Lckcr {
    #[inline(always)]
    fn default() -> Lckcr {
        Lckcr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Lckcr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Lckcr")
            .field("lock", &self.lock())
            .field("unlock", &self.unlock())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Lckcr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Lckcr {{ lock: {=bool:?}, unlock: {=bool:?} }}",
            self.lock(),
            self.unlock()
        )
    }
}
#[doc = "Look-up Table register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Lut(pub u32);
impl Lut {
    #[doc = "Operand for INSTR0."]
    #[must_use]
    #[inline(always)]
    pub const fn oprnd0(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Operand for INSTR0."]
    #[inline(always)]
    pub const fn set_oprnd0(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "Pad information for INSTR0."]
    #[must_use]
    #[inline(always)]
    pub const fn pad0(&self) -> super::vals::Pad0 {
        let val = (self.0 >> 8usize) & 0x03;
        super::vals::Pad0::from_bits(val as u8)
    }
    #[doc = "Pad information for INSTR0."]
    #[inline(always)]
    pub const fn set_pad0(&mut self, val: super::vals::Pad0) {
        self.0 = (self.0 & !(0x03 << 8usize)) | (((val.to_bits() as u32) & 0x03) << 8usize);
    }
    #[doc = "Instruction 0."]
    #[must_use]
    #[inline(always)]
    pub const fn instr0(&self) -> u8 {
        let val = (self.0 >> 10usize) & 0x3f;
        val as u8
    }
    #[doc = "Instruction 0."]
    #[inline(always)]
    pub const fn set_instr0(&mut self, val: u8) {
        self.0 = (self.0 & !(0x3f << 10usize)) | (((val as u32) & 0x3f) << 10usize);
    }
    #[doc = "Operand for INSTR1."]
    #[must_use]
    #[inline(always)]
    pub const fn oprnd1(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0xff;
        val as u8
    }
    #[doc = "Operand for INSTR1."]
    #[inline(always)]
    pub const fn set_oprnd1(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
    }
    #[doc = "Pad information for INSTR1."]
    #[must_use]
    #[inline(always)]
    pub const fn pad1(&self) -> super::vals::Pad1 {
        let val = (self.0 >> 24usize) & 0x03;
        super::vals::Pad1::from_bits(val as u8)
    }
    #[doc = "Pad information for INSTR1."]
    #[inline(always)]
    pub const fn set_pad1(&mut self, val: super::vals::Pad1) {
        self.0 = (self.0 & !(0x03 << 24usize)) | (((val.to_bits() as u32) & 0x03) << 24usize);
    }
    #[doc = "Instruction 1."]
    #[must_use]
    #[inline(always)]
    pub const fn instr1(&self) -> u8 {
        let val = (self.0 >> 26usize) & 0x3f;
        val as u8
    }
    #[doc = "Instruction 1."]
    #[inline(always)]
    pub const fn set_instr1(&mut self, val: u8) {
        self.0 = (self.0 & !(0x3f << 26usize)) | (((val as u32) & 0x3f) << 26usize);
    }
}
impl Default for Lut {
    #[inline(always)]
    fn default() -> Lut {
        Lut(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Lut {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Lut")
            .field("oprnd0", &self.oprnd0())
            .field("pad0", &self.pad0())
            .field("instr0", &self.instr0())
            .field("oprnd1", &self.oprnd1())
            .field("pad1", &self.pad1())
            .field("instr1", &self.instr1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Lut {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Lut {{ oprnd0: {=u8:?}, pad0: {:?}, instr0: {=u8:?}, oprnd1: {=u8:?}, pad1: {:?}, instr1: {=u8:?} }}",
            self.oprnd0(),
            self.pad0(),
            self.instr0(),
            self.oprnd1(),
            self.pad1(),
            self.instr1()
        )
    }
}
#[doc = "LUT Key Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Lutkey(pub u32);
impl Lutkey {
    #[doc = "The key to lock or unlock the LUT. The KEY is 0x5AF05AF0. The read value is always 0x5AF05AF0."]
    #[must_use]
    #[inline(always)]
    pub const fn key(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "The key to lock or unlock the LUT. The KEY is 0x5AF05AF0. The read value is always 0x5AF05AF0."]
    #[inline(always)]
    pub const fn set_key(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Lutkey {
    #[inline(always)]
    fn default() -> Lutkey {
        Lutkey(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Lutkey {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Lutkey").field("key", &self.key()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Lutkey {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Lutkey {{ key: {=u32:?} }}", self.key())
    }
}
#[doc = "Module Configuration Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mcr(pub u32);
impl Mcr {
    #[doc = "Software reset for serial flash domain."]
    #[must_use]
    #[inline(always)]
    pub const fn swrstsd(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Software reset for serial flash domain."]
    #[inline(always)]
    pub const fn set_swrstsd(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Software reset for AHB domain."]
    #[must_use]
    #[inline(always)]
    pub const fn swrsthd(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Software reset for AHB domain."]
    #[inline(always)]
    pub const fn set_swrsthd(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Defines the endianness of the QuadSPI module. For more details refer to Byte Ordering Endianess."]
    #[must_use]
    #[inline(always)]
    pub const fn end_cfg(&self) -> u8 {
        let val = (self.0 >> 2usize) & 0x03;
        val as u8
    }
    #[doc = "Defines the endianness of the QuadSPI module. For more details refer to Byte Ordering Endianess."]
    #[inline(always)]
    pub const fn set_end_cfg(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 2usize)) | (((val as u32) & 0x03) << 2usize);
    }
    #[doc = "DQS Latency Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn dqs_lat_en(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "DQS Latency Enable."]
    #[inline(always)]
    pub const fn set_dqs_lat_en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "DQS enable."]
    #[must_use]
    #[inline(always)]
    pub const fn dqs_en(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "DQS enable."]
    #[inline(always)]
    pub const fn set_dqs_en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "DDR mode enable."]
    #[must_use]
    #[inline(always)]
    pub const fn ddr_en(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "DDR mode enable."]
    #[inline(always)]
    pub const fn set_ddr_en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "Clear RX FIFO. Invalidates the RX Buffer. This is a self-clearing field."]
    #[must_use]
    #[inline(always)]
    pub const fn clr_rxf(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Clear RX FIFO. Invalidates the RX Buffer. This is a self-clearing field."]
    #[inline(always)]
    pub const fn set_clr_rxf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Clear TX FIFO/Buffer. Invalidates the TX Buffer content. This is a self-clearing field."]
    #[must_use]
    #[inline(always)]
    pub const fn clr_txf(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "Clear TX FIFO/Buffer. Invalidates the TX Buffer content. This is a self-clearing field."]
    #[inline(always)]
    pub const fn set_clr_txf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "Module Disable."]
    #[must_use]
    #[inline(always)]
    pub const fn mdis(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Module Disable."]
    #[inline(always)]
    pub const fn set_mdis(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Serial Clock Configuration."]
    #[must_use]
    #[inline(always)]
    pub const fn sclkcfg(&self) -> u8 {
        let val = (self.0 >> 24usize) & 0xff;
        val as u8
    }
    #[doc = "Serial Clock Configuration."]
    #[inline(always)]
    pub const fn set_sclkcfg(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
    }
}
impl Default for Mcr {
    #[inline(always)]
    fn default() -> Mcr {
        Mcr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Mcr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Mcr")
            .field("swrstsd", &self.swrstsd())
            .field("swrsthd", &self.swrsthd())
            .field("end_cfg", &self.end_cfg())
            .field("dqs_lat_en", &self.dqs_lat_en())
            .field("dqs_en", &self.dqs_en())
            .field("ddr_en", &self.ddr_en())
            .field("clr_rxf", &self.clr_rxf())
            .field("clr_txf", &self.clr_txf())
            .field("mdis", &self.mdis())
            .field("sclkcfg", &self.sclkcfg())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Mcr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Mcr {{ swrstsd: {=bool:?}, swrsthd: {=bool:?}, end_cfg: {=u8:?}, dqs_lat_en: {=bool:?}, dqs_en: {=bool:?}, ddr_en: {=bool:?}, clr_rxf: {=bool:?}, clr_txf: {=bool:?}, mdis: {=bool:?}, sclkcfg: {=u8:?} }}",
            self.swrstsd(),
            self.swrsthd(),
            self.end_cfg(),
            self.dqs_lat_en(),
            self.dqs_en(),
            self.ddr_en(),
            self.clr_rxf(),
            self.clr_txf(),
            self.mdis(),
            self.sclkcfg()
        )
    }
}
#[doc = "RX Buffer Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rbct(pub u32);
impl Rbct {
    #[doc = "RX Buffer Watermark."]
    #[must_use]
    #[inline(always)]
    pub const fn wmrk(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "RX Buffer Watermark."]
    #[inline(always)]
    pub const fn set_wmrk(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
    #[doc = "RX Buffer Readout. This field specifies the access scheme for the RX Buffer readout."]
    #[must_use]
    #[inline(always)]
    pub const fn rxbrd(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "RX Buffer Readout. This field specifies the access scheme for the RX Buffer readout."]
    #[inline(always)]
    pub const fn set_rxbrd(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
}
impl Default for Rbct {
    #[inline(always)]
    fn default() -> Rbct {
        Rbct(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Rbct {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Rbct")
            .field("wmrk", &self.wmrk())
            .field("rxbrd", &self.rxbrd())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Rbct {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Rbct {{ wmrk: {=u8:?}, rxbrd: {=bool:?} }}",
            self.wmrk(),
            self.rxbrd()
        )
    }
}
#[doc = "RX Buffer Data Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rbdr(pub u32);
impl Rbdr {
    #[doc = "RX Data."]
    #[must_use]
    #[inline(always)]
    pub const fn rxdata(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "RX Data."]
    #[inline(always)]
    pub const fn set_rxdata(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Rbdr {
    #[inline(always)]
    fn default() -> Rbdr {
        Rbdr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Rbdr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Rbdr")
            .field("rxdata", &self.rxdata())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Rbdr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Rbdr {{ rxdata: {=u32:?} }}", self.rxdata())
    }
}
#[doc = "RX Buffer Status Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rbsr(pub u32);
impl Rbsr {
    #[doc = "RX Buffer Fill Level."]
    #[must_use]
    #[inline(always)]
    pub const fn rdbfl(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0x1f;
        val as u8
    }
    #[doc = "RX Buffer Fill Level."]
    #[inline(always)]
    pub const fn set_rdbfl(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 8usize)) | (((val as u32) & 0x1f) << 8usize);
    }
    #[doc = "Read Counter."]
    #[must_use]
    #[inline(always)]
    pub const fn rdctr(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0xffff;
        val as u16
    }
    #[doc = "Read Counter."]
    #[inline(always)]
    pub const fn set_rdctr(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
    }
}
impl Default for Rbsr {
    #[inline(always)]
    fn default() -> Rbsr {
        Rbsr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Rbsr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Rbsr")
            .field("rdbfl", &self.rdbfl())
            .field("rdctr", &self.rdctr())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Rbsr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Rbsr {{ rdbfl: {=u8:?}, rdctr: {=u16:?} }}",
            self.rdbfl(),
            self.rdctr()
        )
    }
}
#[doc = "Interrupt and DMA Request Select and Enable Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rser(pub u32);
impl Rser {
    #[doc = "Transaction Finished Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn tfie(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Transaction Finished Interrupt Enable."]
    #[inline(always)]
    pub const fn set_tfie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "IP Command Trigger during AHB Grant Error Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn ipgeie(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "IP Command Trigger during AHB Grant Error Interrupt Enable."]
    #[inline(always)]
    pub const fn set_ipgeie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "IP Command Trigger during IP Access Error Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn ipieie(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "IP Command Trigger during IP Access Error Interrupt Enable."]
    #[inline(always)]
    pub const fn set_ipieie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "IP Command Trigger during AHB Access Error Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn ipaeie(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "IP Command Trigger during AHB Access Error Interrupt Enable."]
    #[inline(always)]
    pub const fn set_ipaeie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "IP Command Usage Error Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn iueie(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "IP Command Usage Error Interrupt Enable."]
    #[inline(always)]
    pub const fn set_iueie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "AHB Buffer Overflow Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn aboie(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "AHB Buffer Overflow Interrupt Enable."]
    #[inline(always)]
    pub const fn set_aboie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "AHB Illegal Burst Size Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn aibsie(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "AHB Illegal Burst Size Interrupt Enable."]
    #[inline(always)]
    pub const fn set_aibsie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "AHB Illegal transaction interrupt enable."]
    #[must_use]
    #[inline(always)]
    pub const fn aitie(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "AHB Illegal transaction interrupt enable."]
    #[inline(always)]
    pub const fn set_aitie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "AHB Sequence Error Interrupt Enable: Triggered by ABSEF flags of QSPI_FR."]
    #[must_use]
    #[inline(always)]
    pub const fn abseie(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "AHB Sequence Error Interrupt Enable: Triggered by ABSEF flags of QSPI_FR."]
    #[inline(always)]
    pub const fn set_abseie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "RX Buffer Drain Interrupt Enable: Enables generation of IRQ requests for RX Buffer Drain."]
    #[must_use]
    #[inline(always)]
    pub const fn rbdie(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "RX Buffer Drain Interrupt Enable: Enables generation of IRQ requests for RX Buffer Drain."]
    #[inline(always)]
    pub const fn set_rbdie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "RX Buffer Overflow Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn rboie(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "RX Buffer Overflow Interrupt Enable."]
    #[inline(always)]
    pub const fn set_rboie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "RX Buffer Drain DMA Enable: Enables generation of DMA requests for RX Buffer Drain."]
    #[must_use]
    #[inline(always)]
    pub const fn rbdde(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "RX Buffer Drain DMA Enable: Enables generation of DMA requests for RX Buffer Drain."]
    #[inline(always)]
    pub const fn set_rbdde(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "Illegal Instruction Error Interrupt Enable. Triggered by ILLINE flag in QSPI_FR."]
    #[must_use]
    #[inline(always)]
    pub const fn illinie(&self) -> bool {
        let val = (self.0 >> 23usize) & 0x01;
        val != 0
    }
    #[doc = "Illegal Instruction Error Interrupt Enable. Triggered by ILLINE flag in QSPI_FR."]
    #[inline(always)]
    pub const fn set_illinie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
    }
    #[doc = "TX Buffer Fill DMA Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn tbfde(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "TX Buffer Fill DMA Enable."]
    #[inline(always)]
    pub const fn set_tbfde(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "TX Buffer Underrun Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn tbuie(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "TX Buffer Underrun Interrupt Enable."]
    #[inline(always)]
    pub const fn set_tbuie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "TX Buffer Fill Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn tbfie(&self) -> bool {
        let val = (self.0 >> 27usize) & 0x01;
        val != 0
    }
    #[doc = "TX Buffer Fill Interrupt Enable."]
    #[inline(always)]
    pub const fn set_tbfie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
    }
    #[doc = "Data Learning Pattern Failure Interrupt enable . Triggered by DLPFF flag in QSPI_FR register."]
    #[must_use]
    #[inline(always)]
    pub const fn dlpfie(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Data Learning Pattern Failure Interrupt enable . Triggered by DLPFF flag in QSPI_FR register."]
    #[inline(always)]
    pub const fn set_dlpfie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Rser {
    #[inline(always)]
    fn default() -> Rser {
        Rser(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Rser {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Rser")
            .field("tfie", &self.tfie())
            .field("ipgeie", &self.ipgeie())
            .field("ipieie", &self.ipieie())
            .field("ipaeie", &self.ipaeie())
            .field("iueie", &self.iueie())
            .field("aboie", &self.aboie())
            .field("aibsie", &self.aibsie())
            .field("aitie", &self.aitie())
            .field("abseie", &self.abseie())
            .field("rbdie", &self.rbdie())
            .field("rboie", &self.rboie())
            .field("rbdde", &self.rbdde())
            .field("illinie", &self.illinie())
            .field("tbfde", &self.tbfde())
            .field("tbuie", &self.tbuie())
            .field("tbfie", &self.tbfie())
            .field("dlpfie", &self.dlpfie())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Rser {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Rser {{ tfie: {=bool:?}, ipgeie: {=bool:?}, ipieie: {=bool:?}, ipaeie: {=bool:?}, iueie: {=bool:?}, aboie: {=bool:?}, aibsie: {=bool:?}, aitie: {=bool:?}, abseie: {=bool:?}, rbdie: {=bool:?}, rboie: {=bool:?}, rbdde: {=bool:?}, illinie: {=bool:?}, tbfde: {=bool:?}, tbuie: {=bool:?}, tbfie: {=bool:?}, dlpfie: {=bool:?} }}",
            self.tfie(),
            self.ipgeie(),
            self.ipieie(),
            self.ipaeie(),
            self.iueie(),
            self.aboie(),
            self.aibsie(),
            self.aitie(),
            self.abseie(),
            self.rbdie(),
            self.rboie(),
            self.rbdde(),
            self.illinie(),
            self.tbfde(),
            self.tbuie(),
            self.tbfie(),
            self.dlpfie()
        )
    }
}
#[doc = "Serial Flash A1 Top Address."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sfa1ad(pub u32);
impl Sfa1ad {
    #[doc = "Top address for Serial Flash A1. In effect, TPADxx is the first location of the next memory."]
    #[must_use]
    #[inline(always)]
    pub const fn tpada1(&self) -> u32 {
        let val = (self.0 >> 10usize) & 0x003f_ffff;
        val as u32
    }
    #[doc = "Top address for Serial Flash A1. In effect, TPADxx is the first location of the next memory."]
    #[inline(always)]
    pub const fn set_tpada1(&mut self, val: u32) {
        self.0 = (self.0 & !(0x003f_ffff << 10usize)) | (((val as u32) & 0x003f_ffff) << 10usize);
    }
}
impl Default for Sfa1ad {
    #[inline(always)]
    fn default() -> Sfa1ad {
        Sfa1ad(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Sfa1ad {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sfa1ad")
            .field("tpada1", &self.tpada1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sfa1ad {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Sfa1ad {{ tpada1: {=u32:?} }}", self.tpada1())
    }
}
#[doc = "Serial Flash A2 Top Address."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sfa2ad(pub u32);
impl Sfa2ad {
    #[doc = "Top address for Serial Flash A2. In effect, TPxxAD is the first location of the next memory."]
    #[must_use]
    #[inline(always)]
    pub const fn tpada2(&self) -> u32 {
        let val = (self.0 >> 10usize) & 0x003f_ffff;
        val as u32
    }
    #[doc = "Top address for Serial Flash A2. In effect, TPxxAD is the first location of the next memory."]
    #[inline(always)]
    pub const fn set_tpada2(&mut self, val: u32) {
        self.0 = (self.0 & !(0x003f_ffff << 10usize)) | (((val as u32) & 0x003f_ffff) << 10usize);
    }
}
impl Default for Sfa2ad {
    #[inline(always)]
    fn default() -> Sfa2ad {
        Sfa2ad(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Sfa2ad {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sfa2ad")
            .field("tpada2", &self.tpada2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sfa2ad {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Sfa2ad {{ tpada2: {=u32:?} }}", self.tpada2())
    }
}
#[doc = "Serial Flash Address Configuration Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sfacr(pub u32);
impl Sfacr {
    #[doc = "Column Address Space."]
    #[must_use]
    #[inline(always)]
    pub const fn cas(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Column Address Space."]
    #[inline(always)]
    pub const fn set_cas(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
    #[doc = "Word Addressable."]
    #[must_use]
    #[inline(always)]
    pub const fn wa(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Word Addressable."]
    #[inline(always)]
    pub const fn set_wa(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
}
impl Default for Sfacr {
    #[inline(always)]
    fn default() -> Sfacr {
        Sfacr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Sfacr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sfacr")
            .field("cas", &self.cas())
            .field("wa", &self.wa())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sfacr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Sfacr {{ cas: {=u8:?}, wa: {=bool:?} }}",
            self.cas(),
            self.wa()
        )
    }
}
#[doc = "Serial Flash Address Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sfar(pub u32);
impl Sfar {
    #[doc = "Serial Flash Address. The register content is used as byte address for all following IP Commands."]
    #[must_use]
    #[inline(always)]
    pub const fn sfadr(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Serial Flash Address. The register content is used as byte address for all following IP Commands."]
    #[inline(always)]
    pub const fn set_sfadr(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Sfar {
    #[inline(always)]
    fn default() -> Sfar {
        Sfar(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Sfar {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sfar")
            .field("sfadr", &self.sfadr())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sfar {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Sfar {{ sfadr: {=u32:?} }}", self.sfadr())
    }
}
#[doc = "Serial Flash B1Top Address."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sfb1ad(pub u32);
impl Sfb1ad {
    #[doc = "Top address for Serial Flash B1.In effect, TPxxAD is the first location of the next memory."]
    #[must_use]
    #[inline(always)]
    pub const fn tpadb1(&self) -> u32 {
        let val = (self.0 >> 10usize) & 0x003f_ffff;
        val as u32
    }
    #[doc = "Top address for Serial Flash B1.In effect, TPxxAD is the first location of the next memory."]
    #[inline(always)]
    pub const fn set_tpadb1(&mut self, val: u32) {
        self.0 = (self.0 & !(0x003f_ffff << 10usize)) | (((val as u32) & 0x003f_ffff) << 10usize);
    }
}
impl Default for Sfb1ad {
    #[inline(always)]
    fn default() -> Sfb1ad {
        Sfb1ad(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Sfb1ad {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sfb1ad")
            .field("tpadb1", &self.tpadb1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sfb1ad {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Sfb1ad {{ tpadb1: {=u32:?} }}", self.tpadb1())
    }
}
#[doc = "Serial Flash B2Top Address."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sfb2ad(pub u32);
impl Sfb2ad {
    #[doc = "Top address for Serial Flash B2. In effect, TPxxAD is the first location of the next memory."]
    #[must_use]
    #[inline(always)]
    pub const fn tpadb2(&self) -> u32 {
        let val = (self.0 >> 10usize) & 0x003f_ffff;
        val as u32
    }
    #[doc = "Top address for Serial Flash B2. In effect, TPxxAD is the first location of the next memory."]
    #[inline(always)]
    pub const fn set_tpadb2(&mut self, val: u32) {
        self.0 = (self.0 & !(0x003f_ffff << 10usize)) | (((val as u32) & 0x003f_ffff) << 10usize);
    }
}
impl Default for Sfb2ad {
    #[inline(always)]
    fn default() -> Sfb2ad {
        Sfb2ad(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Sfb2ad {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sfb2ad")
            .field("tpadb2", &self.tpadb2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sfb2ad {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Sfb2ad {{ tpadb2: {=u32:?} }}", self.tpadb2())
    }
}
#[doc = "Sampling Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Smpr(pub u32);
impl Smpr {
    #[doc = "Half Speed serial flash clock Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn hsena(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Half Speed serial flash clock Enable."]
    #[inline(always)]
    pub const fn set_hsena(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Half Speed Phase selection for SDR instructions."]
    #[must_use]
    #[inline(always)]
    pub const fn hsphs(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Half Speed Phase selection for SDR instructions."]
    #[inline(always)]
    pub const fn set_hsphs(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Half Speed Delay selection for SDR instructions."]
    #[must_use]
    #[inline(always)]
    pub const fn hsdly(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Half Speed Delay selection for SDR instructions."]
    #[inline(always)]
    pub const fn set_hsdly(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Full Speed Phase selection for SDR instructions."]
    #[must_use]
    #[inline(always)]
    pub const fn fsphs(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Full Speed Phase selection for SDR instructions."]
    #[inline(always)]
    pub const fn set_fsphs(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Full Speed Delay selection for SDR instructions. Select the delay with respect to the reference edge for the sample point valid for full speed commands."]
    #[must_use]
    #[inline(always)]
    pub const fn fsdly(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Full Speed Delay selection for SDR instructions. Select the delay with respect to the reference edge for the sample point valid for full speed commands."]
    #[inline(always)]
    pub const fn set_fsdly(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "DDR Sampling point."]
    #[must_use]
    #[inline(always)]
    pub const fn ddrsmp(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x07;
        val as u8
    }
    #[doc = "DDR Sampling point."]
    #[inline(always)]
    pub const fn set_ddrsmp(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 16usize)) | (((val as u32) & 0x07) << 16usize);
    }
}
impl Default for Smpr {
    #[inline(always)]
    fn default() -> Smpr {
        Smpr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Smpr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Smpr")
            .field("hsena", &self.hsena())
            .field("hsphs", &self.hsphs())
            .field("hsdly", &self.hsdly())
            .field("fsphs", &self.fsphs())
            .field("fsdly", &self.fsdly())
            .field("ddrsmp", &self.ddrsmp())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Smpr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Smpr {{ hsena: {=bool:?}, hsphs: {=bool:?}, hsdly: {=bool:?}, fsphs: {=bool:?}, fsdly: {=bool:?}, ddrsmp: {=u8:?} }}",
            self.hsena(),
            self.hsphs(),
            self.hsdly(),
            self.fsphs(),
            self.fsdly(),
            self.ddrsmp()
        )
    }
}
#[doc = "SOC Configuration Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Soccr(pub u32);
impl Soccr {
    #[doc = "QSPI clock source select."]
    #[must_use]
    #[inline(always)]
    pub const fn qspisrc(&self) -> super::vals::Qspisrc {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::Qspisrc::from_bits(val as u8)
    }
    #[doc = "QSPI clock source select."]
    #[inline(always)]
    pub const fn set_qspisrc(&mut self, val: super::vals::Qspisrc) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "When this bit is set the internal generated DQS is selected and looped back to QuadSPI, without going to DQS pad. DQSPADLPEN should be cleared when this bit is set."]
    #[must_use]
    #[inline(always)]
    pub const fn dqslpen(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "When this bit is set the internal generated DQS is selected and looped back to QuadSPI, without going to DQS pad. DQSPADLPEN should be cleared when this bit is set."]
    #[inline(always)]
    pub const fn set_dqslpen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "When this bit is set the internal generated DQS will be sent to the DQS pad first and then looped back to QuadSPI. DQSLPEN should be cleared when this bit is set."]
    #[must_use]
    #[inline(always)]
    pub const fn dqspadlpen(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "When this bit is set the internal generated DQS will be sent to the DQS pad first and then looped back to QuadSPI. DQSLPEN should be cleared when this bit is set."]
    #[inline(always)]
    pub const fn set_dqspadlpen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Select phase shift for internal DQS generation. These bits are always zero in SDR mode."]
    #[must_use]
    #[inline(always)]
    pub const fn dqsphasel(&self) -> super::vals::Dqsphasel {
        let val = (self.0 >> 10usize) & 0x03;
        super::vals::Dqsphasel::from_bits(val as u8)
    }
    #[doc = "Select phase shift for internal DQS generation. These bits are always zero in SDR mode."]
    #[inline(always)]
    pub const fn set_dqsphasel(&mut self, val: super::vals::Dqsphasel) {
        self.0 = (self.0 & !(0x03 << 10usize)) | (((val.to_bits() as u32) & 0x03) << 10usize);
    }
    #[doc = "Select clock source for internal DQS generation."]
    #[must_use]
    #[inline(always)]
    pub const fn dqsinvsel(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Select clock source for internal DQS generation."]
    #[inline(always)]
    pub const fn set_dqsinvsel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Flash CK2 clock pin enable."]
    #[must_use]
    #[inline(always)]
    pub const fn ck2en(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Flash CK2 clock pin enable."]
    #[inline(always)]
    pub const fn set_ck2en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Differential flash clock pins enable."]
    #[must_use]
    #[inline(always)]
    pub const fn diffcken(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Differential flash clock pins enable."]
    #[inline(always)]
    pub const fn set_diffcken(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Octal data pins enable."]
    #[must_use]
    #[inline(always)]
    pub const fn octen(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Octal data pins enable."]
    #[inline(always)]
    pub const fn set_octen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "Delay chain tap number selection for QSPI Port A DQS."]
    #[must_use]
    #[inline(always)]
    pub const fn dlytapsela(&self) -> super::vals::Dlytapsela {
        let val = (self.0 >> 16usize) & 0x3f;
        super::vals::Dlytapsela::from_bits(val as u8)
    }
    #[doc = "Delay chain tap number selection for QSPI Port A DQS."]
    #[inline(always)]
    pub const fn set_dlytapsela(&mut self, val: super::vals::Dlytapsela) {
        self.0 = (self.0 & !(0x3f << 16usize)) | (((val.to_bits() as u32) & 0x3f) << 16usize);
    }
    #[doc = "Delay chain tap number selection for QSPI Port B DQS."]
    #[must_use]
    #[inline(always)]
    pub const fn dlytapselb(&self) -> super::vals::Dlytapselb {
        let val = (self.0 >> 24usize) & 0x3f;
        super::vals::Dlytapselb::from_bits(val as u8)
    }
    #[doc = "Delay chain tap number selection for QSPI Port B DQS."]
    #[inline(always)]
    pub const fn set_dlytapselb(&mut self, val: super::vals::Dlytapselb) {
        self.0 = (self.0 & !(0x3f << 24usize)) | (((val.to_bits() as u32) & 0x3f) << 24usize);
    }
}
impl Default for Soccr {
    #[inline(always)]
    fn default() -> Soccr {
        Soccr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Soccr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Soccr")
            .field("qspisrc", &self.qspisrc())
            .field("dqslpen", &self.dqslpen())
            .field("dqspadlpen", &self.dqspadlpen())
            .field("dqsphasel", &self.dqsphasel())
            .field("dqsinvsel", &self.dqsinvsel())
            .field("ck2en", &self.ck2en())
            .field("diffcken", &self.diffcken())
            .field("octen", &self.octen())
            .field("dlytapsela", &self.dlytapsela())
            .field("dlytapselb", &self.dlytapselb())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Soccr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Soccr {{ qspisrc: {:?}, dqslpen: {=bool:?}, dqspadlpen: {=bool:?}, dqsphasel: {:?}, dqsinvsel: {=bool:?}, ck2en: {=bool:?}, diffcken: {=bool:?}, octen: {=bool:?}, dlytapsela: {:?}, dlytapselb: {:?} }}",
            self.qspisrc(),
            self.dqslpen(),
            self.dqspadlpen(),
            self.dqsphasel(),
            self.dqsinvsel(),
            self.ck2en(),
            self.diffcken(),
            self.octen(),
            self.dlytapsela(),
            self.dlytapselb()
        )
    }
}
#[doc = "Sequence Suspend Status Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Spndst(pub u32);
impl Spndst {
    #[doc = "When set, it signifies that a sequence is in suspended state."]
    #[must_use]
    #[inline(always)]
    pub const fn suspnd(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "When set, it signifies that a sequence is in suspended state."]
    #[inline(always)]
    pub const fn set_suspnd(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Suspended Buffer: Provides the suspended buffer number. Valid only when SUSPND is set to 1'b1."]
    #[must_use]
    #[inline(always)]
    pub const fn spdbuf(&self) -> u8 {
        let val = (self.0 >> 6usize) & 0x03;
        val as u8
    }
    #[doc = "Suspended Buffer: Provides the suspended buffer number. Valid only when SUSPND is set to 1'b1."]
    #[inline(always)]
    pub const fn set_spdbuf(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 6usize)) | (((val as u32) & 0x03) << 6usize);
    }
    #[doc = "Data left: Provides information about the amount of data left to be read in the suspended sequence."]
    #[must_use]
    #[inline(always)]
    pub const fn datlft(&self) -> u8 {
        let val = (self.0 >> 9usize) & 0x3f;
        val as u8
    }
    #[doc = "Data left: Provides information about the amount of data left to be read in the suspended sequence."]
    #[inline(always)]
    pub const fn set_datlft(&mut self, val: u8) {
        self.0 = (self.0 & !(0x3f << 9usize)) | (((val as u32) & 0x3f) << 9usize);
    }
}
impl Default for Spndst {
    #[inline(always)]
    fn default() -> Spndst {
        Spndst(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Spndst {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Spndst")
            .field("suspnd", &self.suspnd())
            .field("spdbuf", &self.spdbuf())
            .field("datlft", &self.datlft())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Spndst {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Spndst {{ suspnd: {=bool:?}, spdbuf: {=u8:?}, datlft: {=u8:?} }}",
            self.suspnd(),
            self.spdbuf(),
            self.datlft()
        )
    }
}
#[doc = "Sequence Pointer Clear Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sptrclr(pub u32);
impl Sptrclr {
    #[doc = "Buffer Pointer Clear: 1: Clears the sequence pointer for AHB accesses as defined in QuadSPI_BFGENCR."]
    #[must_use]
    #[inline(always)]
    pub const fn bfptrc(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Buffer Pointer Clear: 1: Clears the sequence pointer for AHB accesses as defined in QuadSPI_BFGENCR."]
    #[inline(always)]
    pub const fn set_bfptrc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "IP Pointer Clear: 1: Clears the sequence pointer for IP accesses as defined in QuadSPI_IPCR This is a self-clearing field."]
    #[must_use]
    #[inline(always)]
    pub const fn ipptrc(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "IP Pointer Clear: 1: Clears the sequence pointer for IP accesses as defined in QuadSPI_IPCR This is a self-clearing field."]
    #[inline(always)]
    pub const fn set_ipptrc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
}
impl Default for Sptrclr {
    #[inline(always)]
    fn default() -> Sptrclr {
        Sptrclr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Sptrclr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sptrclr")
            .field("bfptrc", &self.bfptrc())
            .field("ipptrc", &self.ipptrc())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sptrclr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Sptrclr {{ bfptrc: {=bool:?}, ipptrc: {=bool:?} }}",
            self.bfptrc(),
            self.ipptrc()
        )
    }
}
#[doc = "Status Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sr(pub u32);
impl Sr {
    #[doc = "Module Busy."]
    #[must_use]
    #[inline(always)]
    pub const fn busy(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Module Busy."]
    #[inline(always)]
    pub const fn set_busy(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "IP Access. Asserted when transaction currently executed was initiated by IP bus."]
    #[must_use]
    #[inline(always)]
    pub const fn ip_acc(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "IP Access. Asserted when transaction currently executed was initiated by IP bus."]
    #[inline(always)]
    pub const fn set_ip_acc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "AHB Access. Asserted when the transaction currently executed was initiated by AHB bus."]
    #[must_use]
    #[inline(always)]
    pub const fn ahb_acc(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "AHB Access. Asserted when the transaction currently executed was initiated by AHB bus."]
    #[inline(always)]
    pub const fn set_ahb_acc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "AHB Command priority Granted: Asserted when another module has been granted priority of AHB Commands against IP Commands."]
    #[must_use]
    #[inline(always)]
    pub const fn ahbgnt(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "AHB Command priority Granted: Asserted when another module has been granted priority of AHB Commands against IP Commands."]
    #[inline(always)]
    pub const fn set_ahbgnt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "AHB Access Transaction pending."]
    #[must_use]
    #[inline(always)]
    pub const fn ahbtrn(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "AHB Access Transaction pending."]
    #[inline(always)]
    pub const fn set_ahbtrn(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "AHB 0 Buffer Not Empty. Asserted when AHB 0 buffer contains data."]
    #[must_use]
    #[inline(always)]
    pub const fn ahb0ne(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "AHB 0 Buffer Not Empty. Asserted when AHB 0 buffer contains data."]
    #[inline(always)]
    pub const fn set_ahb0ne(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "AHB 1 Buffer Not Empty. Asserted when AHB 1 buffer contains data."]
    #[must_use]
    #[inline(always)]
    pub const fn ahb1ne(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "AHB 1 Buffer Not Empty. Asserted when AHB 1 buffer contains data."]
    #[inline(always)]
    pub const fn set_ahb1ne(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "AHB 2 Buffer Not Empty. Asserted when AHB 2 buffer contains data."]
    #[must_use]
    #[inline(always)]
    pub const fn ahb2ne(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "AHB 2 Buffer Not Empty. Asserted when AHB 2 buffer contains data."]
    #[inline(always)]
    pub const fn set_ahb2ne(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "AHB 3 Buffer Not Empty. Asserted when AHB 3 buffer contains data."]
    #[must_use]
    #[inline(always)]
    pub const fn ahb3ne(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "AHB 3 Buffer Not Empty. Asserted when AHB 3 buffer contains data."]
    #[inline(always)]
    pub const fn set_ahb3ne(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "AHB 0 Buffer Full. Asserted when AHB 0 buffer is full."]
    #[must_use]
    #[inline(always)]
    pub const fn ahb0ful(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "AHB 0 Buffer Full. Asserted when AHB 0 buffer is full."]
    #[inline(always)]
    pub const fn set_ahb0ful(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "AHB 1 Buffer Full. Asserted when AHB 1 buffer is full."]
    #[must_use]
    #[inline(always)]
    pub const fn ahb1ful(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "AHB 1 Buffer Full. Asserted when AHB 1 buffer is full."]
    #[inline(always)]
    pub const fn set_ahb1ful(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "AHB 2 Buffer Full. Asserted when AHB 2 buffer is full."]
    #[must_use]
    #[inline(always)]
    pub const fn ahb2ful(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "AHB 2 Buffer Full. Asserted when AHB 2 buffer is full."]
    #[inline(always)]
    pub const fn set_ahb2ful(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "AHB 3 Buffer Full. Asserted when AHB 3 buffer is full."]
    #[must_use]
    #[inline(always)]
    pub const fn ahb3ful(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "AHB 3 Buffer Full. Asserted when AHB 3 buffer is full."]
    #[inline(always)]
    pub const fn set_ahb3ful(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "RX Buffer Watermark Exceeded."]
    #[must_use]
    #[inline(always)]
    pub const fn rxwe(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "RX Buffer Watermark Exceeded."]
    #[inline(always)]
    pub const fn set_rxwe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "RX Buffer Full."]
    #[must_use]
    #[inline(always)]
    pub const fn rxfull(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "RX Buffer Full."]
    #[inline(always)]
    pub const fn set_rxfull(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "RX Buffer DMA. Asserted when RX Buffer read out via DMA is active i.e DMA is requested or running."]
    #[must_use]
    #[inline(always)]
    pub const fn rxdma(&self) -> bool {
        let val = (self.0 >> 23usize) & 0x01;
        val != 0
    }
    #[doc = "RX Buffer DMA. Asserted when RX Buffer read out via DMA is active i.e DMA is requested or running."]
    #[inline(always)]
    pub const fn set_rxdma(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
    }
    #[doc = "Tx Buffer Enough Data Available."]
    #[must_use]
    #[inline(always)]
    pub const fn txeda(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Tx Buffer Enough Data Available."]
    #[inline(always)]
    pub const fn set_txeda(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "TX Buffer watermark Available."]
    #[must_use]
    #[inline(always)]
    pub const fn txwa(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "TX Buffer watermark Available."]
    #[inline(always)]
    pub const fn set_txwa(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "TXDMA."]
    #[must_use]
    #[inline(always)]
    pub const fn txdma(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "TXDMA."]
    #[inline(always)]
    pub const fn set_txdma(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "TX Buffer Full. Asserted when no more data can be stored."]
    #[must_use]
    #[inline(always)]
    pub const fn txfull(&self) -> bool {
        let val = (self.0 >> 27usize) & 0x01;
        val != 0
    }
    #[doc = "TX Buffer Full. Asserted when no more data can be stored."]
    #[inline(always)]
    pub const fn set_txfull(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
    }
    #[doc = "Data learning pattern sampling point."]
    #[must_use]
    #[inline(always)]
    pub const fn dlpsmp(&self) -> u8 {
        let val = (self.0 >> 29usize) & 0x07;
        val as u8
    }
    #[doc = "Data learning pattern sampling point."]
    #[inline(always)]
    pub const fn set_dlpsmp(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 29usize)) | (((val as u32) & 0x07) << 29usize);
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
            .field("busy", &self.busy())
            .field("ip_acc", &self.ip_acc())
            .field("ahb_acc", &self.ahb_acc())
            .field("ahbgnt", &self.ahbgnt())
            .field("ahbtrn", &self.ahbtrn())
            .field("ahb0ne", &self.ahb0ne())
            .field("ahb1ne", &self.ahb1ne())
            .field("ahb2ne", &self.ahb2ne())
            .field("ahb3ne", &self.ahb3ne())
            .field("ahb0ful", &self.ahb0ful())
            .field("ahb1ful", &self.ahb1ful())
            .field("ahb2ful", &self.ahb2ful())
            .field("ahb3ful", &self.ahb3ful())
            .field("rxwe", &self.rxwe())
            .field("rxfull", &self.rxfull())
            .field("rxdma", &self.rxdma())
            .field("txeda", &self.txeda())
            .field("txwa", &self.txwa())
            .field("txdma", &self.txdma())
            .field("txfull", &self.txfull())
            .field("dlpsmp", &self.dlpsmp())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Sr {{ busy: {=bool:?}, ip_acc: {=bool:?}, ahb_acc: {=bool:?}, ahbgnt: {=bool:?}, ahbtrn: {=bool:?}, ahb0ne: {=bool:?}, ahb1ne: {=bool:?}, ahb2ne: {=bool:?}, ahb3ne: {=bool:?}, ahb0ful: {=bool:?}, ahb1ful: {=bool:?}, ahb2ful: {=bool:?}, ahb3ful: {=bool:?}, rxwe: {=bool:?}, rxfull: {=bool:?}, rxdma: {=bool:?}, txeda: {=bool:?}, txwa: {=bool:?}, txdma: {=bool:?}, txfull: {=bool:?}, dlpsmp: {=u8:?} }}",
            self.busy(),
            self.ip_acc(),
            self.ahb_acc(),
            self.ahbgnt(),
            self.ahbtrn(),
            self.ahb0ne(),
            self.ahb1ne(),
            self.ahb2ne(),
            self.ahb3ne(),
            self.ahb0ful(),
            self.ahb1ful(),
            self.ahb2ful(),
            self.ahb3ful(),
            self.rxwe(),
            self.rxfull(),
            self.rxdma(),
            self.txeda(),
            self.txwa(),
            self.txdma(),
            self.txfull(),
            self.dlpsmp()
        )
    }
}
#[doc = "Tx Buffer Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tbct(pub u32);
impl Tbct {
    #[doc = "Determines the watermark for the TX Buffer."]
    #[must_use]
    #[inline(always)]
    pub const fn wmrk(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Determines the watermark for the TX Buffer."]
    #[inline(always)]
    pub const fn set_wmrk(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
}
impl Default for Tbct {
    #[inline(always)]
    fn default() -> Tbct {
        Tbct(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Tbct {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Tbct").field("wmrk", &self.wmrk()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Tbct {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Tbct {{ wmrk: {=u8:?} }}", self.wmrk())
    }
}
#[doc = "TX Buffer Data Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tbdr(pub u32);
impl Tbdr {
    #[doc = "TX Data On write access the data is written into the next available entry of the TX Buffer and the QPSI_TBSR\\[TRBFL\\] field is updated accordingly."]
    #[must_use]
    #[inline(always)]
    pub const fn txdata(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "TX Data On write access the data is written into the next available entry of the TX Buffer and the QPSI_TBSR\\[TRBFL\\] field is updated accordingly."]
    #[inline(always)]
    pub const fn set_txdata(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Tbdr {
    #[inline(always)]
    fn default() -> Tbdr {
        Tbdr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Tbdr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Tbdr")
            .field("txdata", &self.txdata())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Tbdr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Tbdr {{ txdata: {=u32:?} }}", self.txdata())
    }
}
#[doc = "TX Buffer Status Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tbsr(pub u32);
impl Tbsr {
    #[doc = "TX Buffer Fill Level."]
    #[must_use]
    #[inline(always)]
    pub const fn trbfl(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0x1f;
        val as u8
    }
    #[doc = "TX Buffer Fill Level."]
    #[inline(always)]
    pub const fn set_trbfl(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 8usize)) | (((val as u32) & 0x1f) << 8usize);
    }
    #[doc = "Transmit Counter."]
    #[must_use]
    #[inline(always)]
    pub const fn trctr(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0xffff;
        val as u16
    }
    #[doc = "Transmit Counter."]
    #[inline(always)]
    pub const fn set_trctr(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
    }
}
impl Default for Tbsr {
    #[inline(always)]
    fn default() -> Tbsr {
        Tbsr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Tbsr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Tbsr")
            .field("trbfl", &self.trbfl())
            .field("trctr", &self.trctr())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Tbsr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Tbsr {{ trbfl: {=u8:?}, trctr: {=u16:?} }}",
            self.trbfl(),
            self.trctr()
        )
    }
}
