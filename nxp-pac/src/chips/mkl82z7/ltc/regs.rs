#[doc = "LTC AAD Size Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Aadsz(pub u32);
impl Ltc0Aadsz {
    #[doc = "AAD size in Bytes, mod 16."]
    #[must_use]
    #[inline(always)]
    pub const fn aadsz(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "AAD size in Bytes, mod 16."]
    #[inline(always)]
    pub const fn set_aadsz(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
    #[doc = "AAD Last. Only AAD data will be written into the Input FIFO."]
    #[must_use]
    #[inline(always)]
    pub const fn al(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "AAD Last. Only AAD data will be written into the Input FIFO."]
    #[inline(always)]
    pub const fn set_al(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Ltc0Aadsz {
    #[inline(always)]
    fn default() -> Ltc0Aadsz {
        Ltc0Aadsz(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Aadsz {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Aadsz")
            .field("aadsz", &self.aadsz())
            .field("al", &self.al())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Aadsz {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ltc0Aadsz {{ aadsz: {=u8:?}, al: {=bool:?} }}",
            self.aadsz(),
            self.al()
        )
    }
}
#[doc = "LTC CHA Version ID Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Chavid(pub u32);
impl Ltc0Chavid {
    #[doc = "AES Revision Number."]
    #[must_use]
    #[inline(always)]
    pub const fn aesrev(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "AES Revision Number."]
    #[inline(always)]
    pub const fn set_aesrev(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
    #[doc = "AES Version ID."]
    #[must_use]
    #[inline(always)]
    pub const fn aesvid(&self) -> u8 {
        let val = (self.0 >> 4usize) & 0x0f;
        val as u8
    }
    #[doc = "AES Version ID."]
    #[inline(always)]
    pub const fn set_aesvid(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
    }
    #[doc = "DES Revision Number."]
    #[must_use]
    #[inline(always)]
    pub const fn desrev(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0x0f;
        val as u8
    }
    #[doc = "DES Revision Number."]
    #[inline(always)]
    pub const fn set_desrev(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
    }
    #[doc = "DES Version ID(0x0). 0000 - High-performance DESA 0001 - Low-performance DESA."]
    #[must_use]
    #[inline(always)]
    pub const fn desvid(&self) -> u8 {
        let val = (self.0 >> 12usize) & 0x0f;
        val as u8
    }
    #[doc = "DES Version ID(0x0). 0000 - High-performance DESA 0001 - Low-performance DESA."]
    #[inline(always)]
    pub const fn set_desvid(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 12usize)) | (((val as u32) & 0x0f) << 12usize);
    }
    #[doc = "PK Revision Number."]
    #[must_use]
    #[inline(always)]
    pub const fn pkharev(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x0f;
        val as u8
    }
    #[doc = "PK Revision Number."]
    #[inline(always)]
    pub const fn set_pkharev(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 16usize)) | (((val as u32) & 0x0f) << 16usize);
    }
    #[doc = "PK Version ID 0001 - 32-bit PKHA-SD 0010 - 64-bit PKHA-SD 0011 - 128-bit PKHA-SD 0100 - 16-bit PKHA-SD."]
    #[must_use]
    #[inline(always)]
    pub const fn pkhavid(&self) -> u8 {
        let val = (self.0 >> 20usize) & 0x0f;
        val as u8
    }
    #[doc = "PK Version ID 0001 - 32-bit PKHA-SD 0010 - 64-bit PKHA-SD 0011 - 128-bit PKHA-SD 0100 - 16-bit PKHA-SD."]
    #[inline(always)]
    pub const fn set_pkhavid(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 20usize)) | (((val as u32) & 0x0f) << 20usize);
    }
    #[doc = "MDHA Revision Number."]
    #[must_use]
    #[inline(always)]
    pub const fn mdharev(&self) -> u8 {
        let val = (self.0 >> 24usize) & 0x0f;
        val as u8
    }
    #[doc = "MDHA Revision Number."]
    #[inline(always)]
    pub const fn set_mdharev(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 24usize)) | (((val as u32) & 0x0f) << 24usize);
    }
    #[doc = "MDHA Hashing Version ID."]
    #[must_use]
    #[inline(always)]
    pub const fn mdhavid(&self) -> u8 {
        let val = (self.0 >> 28usize) & 0x0f;
        val as u8
    }
    #[doc = "MDHA Hashing Version ID."]
    #[inline(always)]
    pub const fn set_mdhavid(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 28usize)) | (((val as u32) & 0x0f) << 28usize);
    }
}
impl Default for Ltc0Chavid {
    #[inline(always)]
    fn default() -> Ltc0Chavid {
        Ltc0Chavid(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Chavid {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Chavid")
            .field("aesrev", &self.aesrev())
            .field("aesvid", &self.aesvid())
            .field("desrev", &self.desrev())
            .field("desvid", &self.desvid())
            .field("pkharev", &self.pkharev())
            .field("pkhavid", &self.pkhavid())
            .field("mdharev", &self.mdharev())
            .field("mdhavid", &self.mdhavid())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Chavid {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ltc0Chavid {{ aesrev: {=u8:?}, aesvid: {=u8:?}, desrev: {=u8:?}, desvid: {=u8:?}, pkharev: {=u8:?}, pkhavid: {=u8:?}, mdharev: {=u8:?}, mdhavid: {=u8:?} }}",
            self.aesrev(),
            self.aesvid(),
            self.desrev(),
            self.desvid(),
            self.pkharev(),
            self.pkhavid(),
            self.mdharev(),
            self.mdhavid()
        )
    }
}
#[doc = "LTC Command Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Com(pub u32);
impl Ltc0Com {
    #[doc = "Reset All Internal Logic."]
    #[must_use]
    #[inline(always)]
    pub const fn all(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Reset All Internal Logic."]
    #[inline(always)]
    pub const fn set_all(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Reset AESA. Writing a 1 to this bit resets the AES Accelerator core engine."]
    #[must_use]
    #[inline(always)]
    pub const fn aes(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Reset AESA. Writing a 1 to this bit resets the AES Accelerator core engine."]
    #[inline(always)]
    pub const fn set_aes(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Reset DESA. Writing a 1 to this bit resets the DES Accelerator."]
    #[must_use]
    #[inline(always)]
    pub const fn des(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Reset DESA. Writing a 1 to this bit resets the DES Accelerator."]
    #[inline(always)]
    pub const fn set_des(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Reset PKHA. Writing a 1 to this bit resets the Public Key Hardware Accelerator."]
    #[must_use]
    #[inline(always)]
    pub const fn pk(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Reset PKHA. Writing a 1 to this bit resets the Public Key Hardware Accelerator."]
    #[inline(always)]
    pub const fn set_pk(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Reset MDHA. Writing a 1 to this bit resets the Message Digest Hardware Accelerator."]
    #[must_use]
    #[inline(always)]
    pub const fn md(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Reset MDHA. Writing a 1 to this bit resets the Message Digest Hardware Accelerator."]
    #[inline(always)]
    pub const fn set_md(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
}
impl Default for Ltc0Com {
    #[inline(always)]
    fn default() -> Ltc0Com {
        Ltc0Com(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Com {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Com")
            .field("all", &self.all())
            .field("aes", &self.aes())
            .field("des", &self.des())
            .field("pk", &self.pk())
            .field("md", &self.md())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Com {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ltc0Com {{ all: {=bool:?}, aes: {=bool:?}, des: {=bool:?}, pk: {=bool:?}, md: {=bool:?} }}",
            self.all(),
            self.aes(),
            self.des(),
            self.pk(),
            self.md()
        )
    }
}
#[doc = "LTC Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Ctl(pub u32);
impl Ltc0Ctl {
    #[doc = "Interrupt Mask. Once this bit is set, it can only be cleared by hard reset."]
    #[must_use]
    #[inline(always)]
    pub const fn im(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Interrupt Mask. Once this bit is set, it can only be cleared by hard reset."]
    #[inline(always)]
    pub const fn set_im(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "PKHA Register DMA Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn pde(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "PKHA Register DMA Enable."]
    #[inline(always)]
    pub const fn set_pde(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Input FIFO DMA Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn ife(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Input FIFO DMA Enable."]
    #[inline(always)]
    pub const fn set_ife(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Input FIFO DMA Request Size."]
    #[must_use]
    #[inline(always)]
    pub const fn ifr(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Input FIFO DMA Request Size."]
    #[inline(always)]
    pub const fn set_ifr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Output FIFO DMA Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn ofe(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Output FIFO DMA Enable."]
    #[inline(always)]
    pub const fn set_ofe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Output FIFO DMA Request Size."]
    #[must_use]
    #[inline(always)]
    pub const fn ofr(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Output FIFO DMA Request Size."]
    #[inline(always)]
    pub const fn set_ofr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Input FIFO Byte Swap. Byte swap all data that is written to the Input FIFO."]
    #[must_use]
    #[inline(always)]
    pub const fn ifs(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Input FIFO Byte Swap. Byte swap all data that is written to the Input FIFO."]
    #[inline(always)]
    pub const fn set_ifs(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Output FIFO Byte Swap. Byte swap all data that is read from the Onput FIFO."]
    #[must_use]
    #[inline(always)]
    pub const fn ofs(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Output FIFO Byte Swap. Byte swap all data that is read from the Onput FIFO."]
    #[inline(always)]
    pub const fn set_ofs(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Key Register Input Byte Swap."]
    #[must_use]
    #[inline(always)]
    pub const fn kis(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Key Register Input Byte Swap."]
    #[inline(always)]
    pub const fn set_kis(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "Key Register Output Byte Swap."]
    #[must_use]
    #[inline(always)]
    pub const fn kos(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "Key Register Output Byte Swap."]
    #[inline(always)]
    pub const fn set_kos(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "Context Register Input Byte Swap."]
    #[must_use]
    #[inline(always)]
    pub const fn cis(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "Context Register Input Byte Swap."]
    #[inline(always)]
    pub const fn set_cis(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "Context Register Output Byte Swap."]
    #[must_use]
    #[inline(always)]
    pub const fn cos(&self) -> bool {
        let val = (self.0 >> 23usize) & 0x01;
        val != 0
    }
    #[doc = "Context Register Output Byte Swap."]
    #[inline(always)]
    pub const fn set_cos(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
    }
    #[doc = "Key Register Access Lock."]
    #[must_use]
    #[inline(always)]
    pub const fn kal(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Key Register Access Lock."]
    #[inline(always)]
    pub const fn set_kal(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Ltc0Ctl {
    #[inline(always)]
    fn default() -> Ltc0Ctl {
        Ltc0Ctl(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Ctl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Ctl")
            .field("im", &self.im())
            .field("pde", &self.pde())
            .field("ife", &self.ife())
            .field("ifr", &self.ifr())
            .field("ofe", &self.ofe())
            .field("ofr", &self.ofr())
            .field("ifs", &self.ifs())
            .field("ofs", &self.ofs())
            .field("kis", &self.kis())
            .field("kos", &self.kos())
            .field("cis", &self.cis())
            .field("cos", &self.cos())
            .field("kal", &self.kal())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Ctl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ltc0Ctl {{ im: {=bool:?}, pde: {=bool:?}, ife: {=bool:?}, ifr: {=bool:?}, ofe: {=bool:?}, ofr: {=bool:?}, ifs: {=bool:?}, ofs: {=bool:?}, kis: {=bool:?}, kos: {=bool:?}, cis: {=bool:?}, cos: {=bool:?}, kal: {=bool:?} }}",
            self.im(),
            self.pde(),
            self.ife(),
            self.ifr(),
            self.ofe(),
            self.ofr(),
            self.ifs(),
            self.ofs(),
            self.kis(),
            self.kos(),
            self.cis(),
            self.cos(),
            self.kal()
        )
    }
}
#[doc = "LTC Context Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Ctx0(pub u32);
impl Ltc0Ctx0 {
    #[doc = "CTX."]
    #[must_use]
    #[inline(always)]
    pub const fn ctx(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "CTX."]
    #[inline(always)]
    pub const fn set_ctx(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Ctx0 {
    #[inline(always)]
    fn default() -> Ltc0Ctx0 {
        Ltc0Ctx0(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Ctx0 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Ctx0")
            .field("ctx", &self.ctx())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Ctx0 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Ctx0 {{ ctx: {=u32:?} }}", self.ctx())
    }
}
#[doc = "LTC Context Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Ctx1(pub u32);
impl Ltc0Ctx1 {
    #[doc = "CTX."]
    #[must_use]
    #[inline(always)]
    pub const fn ctx(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "CTX."]
    #[inline(always)]
    pub const fn set_ctx(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Ctx1 {
    #[inline(always)]
    fn default() -> Ltc0Ctx1 {
        Ltc0Ctx1(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Ctx1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Ctx1")
            .field("ctx", &self.ctx())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Ctx1 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Ctx1 {{ ctx: {=u32:?} }}", self.ctx())
    }
}
#[doc = "LTC Context Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Ctx10(pub u32);
impl Ltc0Ctx10 {
    #[doc = "CTX."]
    #[must_use]
    #[inline(always)]
    pub const fn ctx(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "CTX."]
    #[inline(always)]
    pub const fn set_ctx(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Ctx10 {
    #[inline(always)]
    fn default() -> Ltc0Ctx10 {
        Ltc0Ctx10(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Ctx10 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Ctx10")
            .field("ctx", &self.ctx())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Ctx10 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Ctx10 {{ ctx: {=u32:?} }}", self.ctx())
    }
}
#[doc = "LTC Context Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Ctx11(pub u32);
impl Ltc0Ctx11 {
    #[doc = "CTX."]
    #[must_use]
    #[inline(always)]
    pub const fn ctx(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "CTX."]
    #[inline(always)]
    pub const fn set_ctx(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Ctx11 {
    #[inline(always)]
    fn default() -> Ltc0Ctx11 {
        Ltc0Ctx11(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Ctx11 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Ctx11")
            .field("ctx", &self.ctx())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Ctx11 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Ctx11 {{ ctx: {=u32:?} }}", self.ctx())
    }
}
#[doc = "LTC Context Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Ctx12(pub u32);
impl Ltc0Ctx12 {
    #[doc = "CTX."]
    #[must_use]
    #[inline(always)]
    pub const fn ctx(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "CTX."]
    #[inline(always)]
    pub const fn set_ctx(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Ctx12 {
    #[inline(always)]
    fn default() -> Ltc0Ctx12 {
        Ltc0Ctx12(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Ctx12 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Ctx12")
            .field("ctx", &self.ctx())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Ctx12 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Ctx12 {{ ctx: {=u32:?} }}", self.ctx())
    }
}
#[doc = "LTC Context Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Ctx13(pub u32);
impl Ltc0Ctx13 {
    #[doc = "CTX."]
    #[must_use]
    #[inline(always)]
    pub const fn ctx(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "CTX."]
    #[inline(always)]
    pub const fn set_ctx(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Ctx13 {
    #[inline(always)]
    fn default() -> Ltc0Ctx13 {
        Ltc0Ctx13(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Ctx13 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Ctx13")
            .field("ctx", &self.ctx())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Ctx13 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Ctx13 {{ ctx: {=u32:?} }}", self.ctx())
    }
}
#[doc = "LTC Context Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Ctx14(pub u32);
impl Ltc0Ctx14 {
    #[doc = "CTX."]
    #[must_use]
    #[inline(always)]
    pub const fn ctx(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "CTX."]
    #[inline(always)]
    pub const fn set_ctx(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Ctx14 {
    #[inline(always)]
    fn default() -> Ltc0Ctx14 {
        Ltc0Ctx14(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Ctx14 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Ctx14")
            .field("ctx", &self.ctx())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Ctx14 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Ctx14 {{ ctx: {=u32:?} }}", self.ctx())
    }
}
#[doc = "LTC Context Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Ctx15(pub u32);
impl Ltc0Ctx15 {
    #[doc = "CTX."]
    #[must_use]
    #[inline(always)]
    pub const fn ctx(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "CTX."]
    #[inline(always)]
    pub const fn set_ctx(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Ctx15 {
    #[inline(always)]
    fn default() -> Ltc0Ctx15 {
        Ltc0Ctx15(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Ctx15 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Ctx15")
            .field("ctx", &self.ctx())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Ctx15 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Ctx15 {{ ctx: {=u32:?} }}", self.ctx())
    }
}
#[doc = "LTC Context Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Ctx2(pub u32);
impl Ltc0Ctx2 {
    #[doc = "CTX."]
    #[must_use]
    #[inline(always)]
    pub const fn ctx(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "CTX."]
    #[inline(always)]
    pub const fn set_ctx(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Ctx2 {
    #[inline(always)]
    fn default() -> Ltc0Ctx2 {
        Ltc0Ctx2(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Ctx2 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Ctx2")
            .field("ctx", &self.ctx())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Ctx2 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Ctx2 {{ ctx: {=u32:?} }}", self.ctx())
    }
}
#[doc = "LTC Context Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Ctx3(pub u32);
impl Ltc0Ctx3 {
    #[doc = "CTX."]
    #[must_use]
    #[inline(always)]
    pub const fn ctx(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "CTX."]
    #[inline(always)]
    pub const fn set_ctx(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Ctx3 {
    #[inline(always)]
    fn default() -> Ltc0Ctx3 {
        Ltc0Ctx3(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Ctx3 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Ctx3")
            .field("ctx", &self.ctx())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Ctx3 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Ctx3 {{ ctx: {=u32:?} }}", self.ctx())
    }
}
#[doc = "LTC Context Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Ctx4(pub u32);
impl Ltc0Ctx4 {
    #[doc = "CTX."]
    #[must_use]
    #[inline(always)]
    pub const fn ctx(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "CTX."]
    #[inline(always)]
    pub const fn set_ctx(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Ctx4 {
    #[inline(always)]
    fn default() -> Ltc0Ctx4 {
        Ltc0Ctx4(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Ctx4 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Ctx4")
            .field("ctx", &self.ctx())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Ctx4 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Ctx4 {{ ctx: {=u32:?} }}", self.ctx())
    }
}
#[doc = "LTC Context Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Ctx5(pub u32);
impl Ltc0Ctx5 {
    #[doc = "CTX."]
    #[must_use]
    #[inline(always)]
    pub const fn ctx(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "CTX."]
    #[inline(always)]
    pub const fn set_ctx(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Ctx5 {
    #[inline(always)]
    fn default() -> Ltc0Ctx5 {
        Ltc0Ctx5(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Ctx5 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Ctx5")
            .field("ctx", &self.ctx())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Ctx5 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Ctx5 {{ ctx: {=u32:?} }}", self.ctx())
    }
}
#[doc = "LTC Context Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Ctx6(pub u32);
impl Ltc0Ctx6 {
    #[doc = "CTX."]
    #[must_use]
    #[inline(always)]
    pub const fn ctx(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "CTX."]
    #[inline(always)]
    pub const fn set_ctx(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Ctx6 {
    #[inline(always)]
    fn default() -> Ltc0Ctx6 {
        Ltc0Ctx6(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Ctx6 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Ctx6")
            .field("ctx", &self.ctx())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Ctx6 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Ctx6 {{ ctx: {=u32:?} }}", self.ctx())
    }
}
#[doc = "LTC Context Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Ctx7(pub u32);
impl Ltc0Ctx7 {
    #[doc = "CTX."]
    #[must_use]
    #[inline(always)]
    pub const fn ctx(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "CTX."]
    #[inline(always)]
    pub const fn set_ctx(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Ctx7 {
    #[inline(always)]
    fn default() -> Ltc0Ctx7 {
        Ltc0Ctx7(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Ctx7 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Ctx7")
            .field("ctx", &self.ctx())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Ctx7 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Ctx7 {{ ctx: {=u32:?} }}", self.ctx())
    }
}
#[doc = "LTC Context Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Ctx8(pub u32);
impl Ltc0Ctx8 {
    #[doc = "CTX."]
    #[must_use]
    #[inline(always)]
    pub const fn ctx(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "CTX."]
    #[inline(always)]
    pub const fn set_ctx(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Ctx8 {
    #[inline(always)]
    fn default() -> Ltc0Ctx8 {
        Ltc0Ctx8(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Ctx8 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Ctx8")
            .field("ctx", &self.ctx())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Ctx8 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Ctx8 {{ ctx: {=u32:?} }}", self.ctx())
    }
}
#[doc = "LTC Context Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Ctx9(pub u32);
impl Ltc0Ctx9 {
    #[doc = "CTX."]
    #[must_use]
    #[inline(always)]
    pub const fn ctx(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "CTX."]
    #[inline(always)]
    pub const fn set_ctx(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Ctx9 {
    #[inline(always)]
    fn default() -> Ltc0Ctx9 {
        Ltc0Ctx9(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Ctx9 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Ctx9")
            .field("ctx", &self.ctx())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Ctx9 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Ctx9 {{ ctx: {=u32:?} }}", self.ctx())
    }
}
#[doc = "LTC Clear Written Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Cw(pub u32);
impl Ltc0Cw {
    #[doc = "Clear the Mode Register. Writing a one to this bit causes the Mode Register to be cleared."]
    #[must_use]
    #[inline(always)]
    pub const fn cm(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Clear the Mode Register. Writing a one to this bit causes the Mode Register to be cleared."]
    #[inline(always)]
    pub const fn set_cm(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Clear the Data Size Register."]
    #[must_use]
    #[inline(always)]
    pub const fn cds(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Clear the Data Size Register."]
    #[inline(always)]
    pub const fn set_cds(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Clear the ICV Size Register. Writing a one to this bit causes the ICV Size Register to be cleared."]
    #[must_use]
    #[inline(always)]
    pub const fn cicv(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Clear the ICV Size Register. Writing a one to this bit causes the ICV Size Register to be cleared."]
    #[inline(always)]
    pub const fn set_cicv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Clear the Context Register. Writing a one to this bit causes the Context Register to be cleared."]
    #[must_use]
    #[inline(always)]
    pub const fn ccr(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Clear the Context Register. Writing a one to this bit causes the Context Register to be cleared."]
    #[inline(always)]
    pub const fn set_ccr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Clear the Key Register."]
    #[must_use]
    #[inline(always)]
    pub const fn ckr(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Clear the Key Register."]
    #[inline(always)]
    pub const fn set_ckr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Clear the PKHA A Size Register."]
    #[must_use]
    #[inline(always)]
    pub const fn cpka(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Clear the PKHA A Size Register."]
    #[inline(always)]
    pub const fn set_cpka(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Clear the PKHA B Size Register."]
    #[must_use]
    #[inline(always)]
    pub const fn cpkb(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Clear the PKHA B Size Register."]
    #[inline(always)]
    pub const fn set_cpkb(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Clear the PKHA N Size Register."]
    #[must_use]
    #[inline(always)]
    pub const fn cpkn(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Clear the PKHA N Size Register."]
    #[inline(always)]
    pub const fn set_cpkn(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Clear the PKHA E Size Register."]
    #[must_use]
    #[inline(always)]
    pub const fn cpke(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Clear the PKHA E Size Register."]
    #[inline(always)]
    pub const fn set_cpke(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "Clear Output FIFO. Writing a 1 to this bit causes the Output FIFO to be cleared."]
    #[must_use]
    #[inline(always)]
    pub const fn cof(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Clear Output FIFO. Writing a 1 to this bit causes the Output FIFO to be cleared."]
    #[inline(always)]
    pub const fn set_cof(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "Clear Input FIFO. Writing a 1 to this bit causes the Input Data FIFO."]
    #[must_use]
    #[inline(always)]
    pub const fn cif(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Clear Input FIFO. Writing a 1 to this bit causes the Input Data FIFO."]
    #[inline(always)]
    pub const fn set_cif(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Ltc0Cw {
    #[inline(always)]
    fn default() -> Ltc0Cw {
        Ltc0Cw(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Cw {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Cw")
            .field("cm", &self.cm())
            .field("cds", &self.cds())
            .field("cicv", &self.cicv())
            .field("ccr", &self.ccr())
            .field("ckr", &self.ckr())
            .field("cpka", &self.cpka())
            .field("cpkb", &self.cpkb())
            .field("cpkn", &self.cpkn())
            .field("cpke", &self.cpke())
            .field("cof", &self.cof())
            .field("cif", &self.cif())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Cw {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ltc0Cw {{ cm: {=bool:?}, cds: {=bool:?}, cicv: {=bool:?}, ccr: {=bool:?}, ckr: {=bool:?}, cpka: {=bool:?}, cpkb: {=bool:?}, cpkn: {=bool:?}, cpke: {=bool:?}, cof: {=bool:?}, cif: {=bool:?} }}",
            self.cm(),
            self.cds(),
            self.cicv(),
            self.ccr(),
            self.ckr(),
            self.cpka(),
            self.cpkb(),
            self.cpkn(),
            self.cpke(),
            self.cof(),
            self.cif()
        )
    }
}
#[doc = "LTC DPA Mask Seed Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Dpams(pub u32);
impl Ltc0Dpams {
    #[doc = "Differential Power Analysis Mask Seed."]
    #[must_use]
    #[inline(always)]
    pub const fn dpams(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Differential Power Analysis Mask Seed."]
    #[inline(always)]
    pub const fn set_dpams(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Dpams {
    #[inline(always)]
    fn default() -> Ltc0Dpams {
        Ltc0Dpams(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Dpams {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Dpams")
            .field("dpams", &self.dpams())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Dpams {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Dpams {{ dpams: {=u32:?} }}", self.dpams())
    }
}
#[doc = "LTC Data Size Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Ds(pub u32);
impl Ltc0Ds {
    #[doc = "Data Size."]
    #[must_use]
    #[inline(always)]
    pub const fn ds(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x0fff;
        val as u16
    }
    #[doc = "Data Size."]
    #[inline(always)]
    pub const fn set_ds(&mut self, val: u16) {
        self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
    }
}
impl Default for Ltc0Ds {
    #[inline(always)]
    fn default() -> Ltc0Ds {
        Ltc0Ds(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Ds {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Ds").field("ds", &self.ds()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Ds {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Ds {{ ds: {=u16:?} }}", self.ds())
    }
}
#[doc = "LTC Error Status Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Esta(pub u32);
impl Ltc0Esta {
    #[doc = "Error ID 1."]
    #[must_use]
    #[inline(always)]
    pub const fn errid1(&self) -> super::vals::Errid1 {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Errid1::from_bits(val as u8)
    }
    #[doc = "Error ID 1."]
    #[inline(always)]
    pub const fn set_errid1(&mut self, val: super::vals::Errid1) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "algorithms. The algorithms field indicates which algorithm is asserting an error. Others reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn cl1(&self) -> super::vals::Cl1 {
        let val = (self.0 >> 8usize) & 0x0f;
        super::vals::Cl1::from_bits(val as u8)
    }
    #[doc = "algorithms. The algorithms field indicates which algorithm is asserting an error. Others reserved."]
    #[inline(always)]
    pub const fn set_cl1(&mut self, val: super::vals::Cl1) {
        self.0 = (self.0 & !(0x0f << 8usize)) | (((val.to_bits() as u32) & 0x0f) << 8usize);
    }
}
impl Default for Ltc0Esta {
    #[inline(always)]
    fn default() -> Ltc0Esta {
        Ltc0Esta(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Esta {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Esta")
            .field("errid1", &self.errid1())
            .field("cl1", &self.cl1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Esta {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ltc0Esta {{ errid1: {:?}, cl1: {:?} }}",
            self.errid1(),
            self.cl1()
        )
    }
}
#[doc = "LTC FIFO Status Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Fifosta(pub u32);
impl Ltc0Fifosta {
    #[doc = "Input FIFO Level. These bits indicate the current number of entries in the Input FIFO."]
    #[must_use]
    #[inline(always)]
    pub const fn ifl(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x7f;
        val as u8
    }
    #[doc = "Input FIFO Level. These bits indicate the current number of entries in the Input FIFO."]
    #[inline(always)]
    pub const fn set_ifl(&mut self, val: u8) {
        self.0 = (self.0 & !(0x7f << 0usize)) | (((val as u32) & 0x7f) << 0usize);
    }
    #[doc = "Input FIFO Full. The Input FIFO is full and should not be written to."]
    #[must_use]
    #[inline(always)]
    pub const fn iff(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Input FIFO Full. The Input FIFO is full and should not be written to."]
    #[inline(always)]
    pub const fn set_iff(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "Output FIFO Level. These bits indicate the current number of entries in the Output FIFO."]
    #[must_use]
    #[inline(always)]
    pub const fn ofl(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x7f;
        val as u8
    }
    #[doc = "Output FIFO Level. These bits indicate the current number of entries in the Output FIFO."]
    #[inline(always)]
    pub const fn set_ofl(&mut self, val: u8) {
        self.0 = (self.0 & !(0x7f << 16usize)) | (((val as u32) & 0x7f) << 16usize);
    }
    #[doc = "Output FIFO Full. The Output FIFO is full and should not be written to."]
    #[must_use]
    #[inline(always)]
    pub const fn off(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Output FIFO Full. The Output FIFO is full and should not be written to."]
    #[inline(always)]
    pub const fn set_off(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Ltc0Fifosta {
    #[inline(always)]
    fn default() -> Ltc0Fifosta {
        Ltc0Fifosta(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Fifosta {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Fifosta")
            .field("ifl", &self.ifl())
            .field("iff", &self.iff())
            .field("ofl", &self.ofl())
            .field("off", &self.off())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Fifosta {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ltc0Fifosta {{ ifl: {=u8:?}, iff: {=bool:?}, ofl: {=u8:?}, off: {=bool:?} }}",
            self.ifl(),
            self.iff(),
            self.ofl(),
            self.off()
        )
    }
}
#[doc = "LTC ICV Size Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Icvs(pub u32);
impl Ltc0Icvs {
    #[doc = "ICV Size, in Bytes."]
    #[must_use]
    #[inline(always)]
    pub const fn icvs(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x1f;
        val as u8
    }
    #[doc = "ICV Size, in Bytes."]
    #[inline(always)]
    pub const fn set_icvs(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
    }
}
impl Default for Ltc0Icvs {
    #[inline(always)]
    fn default() -> Ltc0Icvs {
        Ltc0Icvs(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Icvs {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Icvs")
            .field("icvs", &self.icvs())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Icvs {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Icvs {{ icvs: {=u8:?} }}", self.icvs())
    }
}
#[doc = "LTC Input Data FIFO."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Ififo(pub u32);
impl Ltc0Ififo {
    #[doc = "IFIFO."]
    #[must_use]
    #[inline(always)]
    pub const fn ififo(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "IFIFO."]
    #[inline(always)]
    pub const fn set_ififo(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Ififo {
    #[inline(always)]
    fn default() -> Ltc0Ififo {
        Ltc0Ififo(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Ififo {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Ififo")
            .field("ififo", &self.ififo())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Ififo {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Ififo {{ ififo: {=u32:?} }}", self.ififo())
    }
}
#[doc = "LTC IV Size Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Ivsz(pub u32);
impl Ltc0Ivsz {
    #[doc = "IV size in Bytes, mod 16."]
    #[must_use]
    #[inline(always)]
    pub const fn ivsz(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "IV size in Bytes, mod 16."]
    #[inline(always)]
    pub const fn set_ivsz(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
    #[doc = "IV Last. Only IV data will be written into the Input FIFO."]
    #[must_use]
    #[inline(always)]
    pub const fn il(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "IV Last. Only IV data will be written into the Input FIFO."]
    #[inline(always)]
    pub const fn set_il(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Ltc0Ivsz {
    #[inline(always)]
    fn default() -> Ltc0Ivsz {
        Ltc0Ivsz(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Ivsz {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Ivsz")
            .field("ivsz", &self.ivsz())
            .field("il", &self.il())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Ivsz {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ltc0Ivsz {{ ivsz: {=u8:?}, il: {=bool:?} }}",
            self.ivsz(),
            self.il()
        )
    }
}
#[doc = "LTC Key Registers."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Key0(pub u32);
impl Ltc0Key0 {
    #[doc = "KEY."]
    #[must_use]
    #[inline(always)]
    pub const fn key(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "KEY."]
    #[inline(always)]
    pub const fn set_key(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Key0 {
    #[inline(always)]
    fn default() -> Ltc0Key0 {
        Ltc0Key0(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Key0 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Key0")
            .field("key", &self.key())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Key0 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Key0 {{ key: {=u32:?} }}", self.key())
    }
}
#[doc = "LTC Key Registers."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Key1(pub u32);
impl Ltc0Key1 {
    #[doc = "KEY."]
    #[must_use]
    #[inline(always)]
    pub const fn key(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "KEY."]
    #[inline(always)]
    pub const fn set_key(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Key1 {
    #[inline(always)]
    fn default() -> Ltc0Key1 {
        Ltc0Key1(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Key1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Key1")
            .field("key", &self.key())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Key1 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Key1 {{ key: {=u32:?} }}", self.key())
    }
}
#[doc = "LTC Key Registers."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Key2(pub u32);
impl Ltc0Key2 {
    #[doc = "KEY."]
    #[must_use]
    #[inline(always)]
    pub const fn key(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "KEY."]
    #[inline(always)]
    pub const fn set_key(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Key2 {
    #[inline(always)]
    fn default() -> Ltc0Key2 {
        Ltc0Key2(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Key2 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Key2")
            .field("key", &self.key())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Key2 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Key2 {{ key: {=u32:?} }}", self.key())
    }
}
#[doc = "LTC Key Registers."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Key3(pub u32);
impl Ltc0Key3 {
    #[doc = "KEY."]
    #[must_use]
    #[inline(always)]
    pub const fn key(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "KEY."]
    #[inline(always)]
    pub const fn set_key(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Key3 {
    #[inline(always)]
    fn default() -> Ltc0Key3 {
        Ltc0Key3(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Key3 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Key3")
            .field("key", &self.key())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Key3 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Key3 {{ key: {=u32:?} }}", self.key())
    }
}
#[doc = "LTC Key Registers."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Key4(pub u32);
impl Ltc0Key4 {
    #[doc = "KEY."]
    #[must_use]
    #[inline(always)]
    pub const fn key(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "KEY."]
    #[inline(always)]
    pub const fn set_key(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Key4 {
    #[inline(always)]
    fn default() -> Ltc0Key4 {
        Ltc0Key4(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Key4 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Key4")
            .field("key", &self.key())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Key4 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Key4 {{ key: {=u32:?} }}", self.key())
    }
}
#[doc = "LTC Key Registers."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Key5(pub u32);
impl Ltc0Key5 {
    #[doc = "KEY."]
    #[must_use]
    #[inline(always)]
    pub const fn key(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "KEY."]
    #[inline(always)]
    pub const fn set_key(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Key5 {
    #[inline(always)]
    fn default() -> Ltc0Key5 {
        Ltc0Key5(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Key5 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Key5")
            .field("key", &self.key())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Key5 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Key5 {{ key: {=u32:?} }}", self.key())
    }
}
#[doc = "LTC Key Registers."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Key6(pub u32);
impl Ltc0Key6 {
    #[doc = "KEY."]
    #[must_use]
    #[inline(always)]
    pub const fn key(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "KEY."]
    #[inline(always)]
    pub const fn set_key(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Key6 {
    #[inline(always)]
    fn default() -> Ltc0Key6 {
        Ltc0Key6(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Key6 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Key6")
            .field("key", &self.key())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Key6 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Key6 {{ key: {=u32:?} }}", self.key())
    }
}
#[doc = "LTC Key Registers."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Key7(pub u32);
impl Ltc0Key7 {
    #[doc = "KEY."]
    #[must_use]
    #[inline(always)]
    pub const fn key(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "KEY."]
    #[inline(always)]
    pub const fn set_key(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Key7 {
    #[inline(always)]
    fn default() -> Ltc0Key7 {
        Ltc0Key7(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Key7 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Key7")
            .field("key", &self.key())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Key7 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Key7 {{ key: {=u32:?} }}", self.key())
    }
}
#[doc = "LTC Key Size Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Ks(pub u32);
impl Ltc0Ks {
    #[doc = "Key Size. This is the size of a Key measured in bytes."]
    #[must_use]
    #[inline(always)]
    pub const fn ks(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x3f;
        val as u8
    }
    #[doc = "Key Size. This is the size of a Key measured in bytes."]
    #[inline(always)]
    pub const fn set_ks(&mut self, val: u8) {
        self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
    }
}
impl Default for Ltc0Ks {
    #[inline(always)]
    fn default() -> Ltc0Ks {
        Ltc0Ks(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Ks {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Ks").field("ks", &self.ks()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Ks {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Ks {{ ks: {=u8:?} }}", self.ks())
    }
}
#[doc = "LTC Mode Register (non-PKHA/non-RNG use)."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Md(pub u32);
impl Ltc0Md {
    #[doc = "Encrypt/Decrypt. This bit selects encryption or decryption."]
    #[must_use]
    #[inline(always)]
    pub const fn enc(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Encrypt/Decrypt. This bit selects encryption or decryption."]
    #[inline(always)]
    pub const fn set_enc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "ICV Checking / Test AES fault detection."]
    #[must_use]
    #[inline(always)]
    pub const fn icv_test(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "ICV Checking / Test AES fault detection."]
    #[inline(always)]
    pub const fn set_icv_test(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Algorithm State."]
    #[must_use]
    #[inline(always)]
    pub const fn as_(&self) -> super::vals::As {
        let val = (self.0 >> 2usize) & 0x03;
        super::vals::As::from_bits(val as u8)
    }
    #[doc = "Algorithm State."]
    #[inline(always)]
    pub const fn set_as_(&mut self, val: super::vals::As) {
        self.0 = (self.0 & !(0x03 << 2usize)) | (((val.to_bits() as u32) & 0x03) << 2usize);
    }
    #[doc = "Additional Algorithm information."]
    #[must_use]
    #[inline(always)]
    pub const fn aai(&self) -> u16 {
        let val = (self.0 >> 4usize) & 0x01ff;
        val as u16
    }
    #[doc = "Additional Algorithm information."]
    #[inline(always)]
    pub const fn set_aai(&mut self, val: u16) {
        self.0 = (self.0 & !(0x01ff << 4usize)) | (((val as u32) & 0x01ff) << 4usize);
    }
    #[doc = "Algorithm. This field specifies which algorithm is being selected."]
    #[must_use]
    #[inline(always)]
    pub const fn alg(&self) -> super::vals::Ltc0MdAlg {
        let val = (self.0 >> 16usize) & 0xff;
        super::vals::Ltc0MdAlg::from_bits(val as u8)
    }
    #[doc = "Algorithm. This field specifies which algorithm is being selected."]
    #[inline(always)]
    pub const fn set_alg(&mut self, val: super::vals::Ltc0MdAlg) {
        self.0 = (self.0 & !(0xff << 16usize)) | (((val.to_bits() as u32) & 0xff) << 16usize);
    }
}
impl Default for Ltc0Md {
    #[inline(always)]
    fn default() -> Ltc0Md {
        Ltc0Md(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Md {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Md")
            .field("enc", &self.enc())
            .field("icv_test", &self.icv_test())
            .field("as_", &self.as_())
            .field("aai", &self.aai())
            .field("alg", &self.alg())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Md {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ltc0Md {{ enc: {=bool:?}, icv_test: {=bool:?}, as_: {:?}, aai: {=u16:?}, alg: {:?} }}",
            self.enc(),
            self.icv_test(),
            self.as_(),
            self.aai(),
            self.alg()
        )
    }
}
#[doc = "LTC Mode Register (PublicKey)."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Mdpk(pub u32);
impl Ltc0Mdpk {
    #[doc = "PKHA_MODE least significant 12 bits."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_mode_ls(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x0fff;
        val as u16
    }
    #[doc = "PKHA_MODE least significant 12 bits."]
    #[inline(always)]
    pub const fn set_pkha_mode_ls(&mut self, val: u16) {
        self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
    }
    #[doc = "PKHA_MODE most-significant 4 bits."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_mode_ms(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x0f;
        val as u8
    }
    #[doc = "PKHA_MODE most-significant 4 bits."]
    #[inline(always)]
    pub const fn set_pkha_mode_ms(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 16usize)) | (((val as u32) & 0x0f) << 16usize);
    }
    #[doc = "Algorithm. This field specifies which algorithm is being selected."]
    #[must_use]
    #[inline(always)]
    pub const fn alg(&self) -> super::vals::Ltc0MdpkAlg {
        let val = (self.0 >> 20usize) & 0x0f;
        super::vals::Ltc0MdpkAlg::from_bits(val as u8)
    }
    #[doc = "Algorithm. This field specifies which algorithm is being selected."]
    #[inline(always)]
    pub const fn set_alg(&mut self, val: super::vals::Ltc0MdpkAlg) {
        self.0 = (self.0 & !(0x0f << 20usize)) | (((val.to_bits() as u32) & 0x0f) << 20usize);
    }
}
impl Default for Ltc0Mdpk {
    #[inline(always)]
    fn default() -> Ltc0Mdpk {
        Ltc0Mdpk(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Mdpk {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Mdpk")
            .field("pkha_mode_ls", &self.pkha_mode_ls())
            .field("pkha_mode_ms", &self.pkha_mode_ms())
            .field("alg", &self.alg())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Mdpk {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ltc0Mdpk {{ pkha_mode_ls: {=u16:?}, pkha_mode_ms: {=u8:?}, alg: {:?} }}",
            self.pkha_mode_ls(),
            self.pkha_mode_ms(),
            self.alg()
        )
    }
}
#[doc = "LTC Output Data FIFO."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Ofifo(pub u32);
impl Ltc0Ofifo {
    #[doc = "Output FIFO."]
    #[must_use]
    #[inline(always)]
    pub const fn ofifo(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Output FIFO."]
    #[inline(always)]
    pub const fn set_ofifo(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Ofifo {
    #[inline(always)]
    fn default() -> Ltc0Ofifo {
        Ltc0Ofifo(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Ofifo {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Ofifo")
            .field("ofifo", &self.ofifo())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Ofifo {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Ofifo {{ ofifo: {=u32:?} }}", self.ofifo())
    }
}
#[doc = "LTC PKHA A0 0 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka00(pub u32);
impl Ltc0Pka00 {
    #[doc = "A0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka00 {
    #[inline(always)]
    fn default() -> Ltc0Pka00 {
        Ltc0Pka00(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka00 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka00")
            .field("pkha_a0", &self.pkha_a0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka00 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka00 {{ pkha_a0: {=u32:?} }}", self.pkha_a0())
    }
}
#[doc = "LTC PKHA A0 1 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka01(pub u32);
impl Ltc0Pka01 {
    #[doc = "A0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka01 {
    #[inline(always)]
    fn default() -> Ltc0Pka01 {
        Ltc0Pka01(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka01 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka01")
            .field("pkha_a0", &self.pkha_a0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka01 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka01 {{ pkha_a0: {=u32:?} }}", self.pkha_a0())
    }
}
#[doc = "LTC PKHA A0 10 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka010(pub u32);
impl Ltc0Pka010 {
    #[doc = "A0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka010 {
    #[inline(always)]
    fn default() -> Ltc0Pka010 {
        Ltc0Pka010(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka010 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka010")
            .field("pkha_a0", &self.pkha_a0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka010 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka010 {{ pkha_a0: {=u32:?} }}", self.pkha_a0())
    }
}
#[doc = "LTC PKHA A0 11 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka011(pub u32);
impl Ltc0Pka011 {
    #[doc = "A0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka011 {
    #[inline(always)]
    fn default() -> Ltc0Pka011 {
        Ltc0Pka011(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka011 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka011")
            .field("pkha_a0", &self.pkha_a0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka011 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka011 {{ pkha_a0: {=u32:?} }}", self.pkha_a0())
    }
}
#[doc = "LTC PKHA A0 12 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka012(pub u32);
impl Ltc0Pka012 {
    #[doc = "A0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka012 {
    #[inline(always)]
    fn default() -> Ltc0Pka012 {
        Ltc0Pka012(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka012 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka012")
            .field("pkha_a0", &self.pkha_a0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka012 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka012 {{ pkha_a0: {=u32:?} }}", self.pkha_a0())
    }
}
#[doc = "LTC PKHA A0 13 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka013(pub u32);
impl Ltc0Pka013 {
    #[doc = "A0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka013 {
    #[inline(always)]
    fn default() -> Ltc0Pka013 {
        Ltc0Pka013(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka013 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka013")
            .field("pkha_a0", &self.pkha_a0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka013 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka013 {{ pkha_a0: {=u32:?} }}", self.pkha_a0())
    }
}
#[doc = "LTC PKHA A0 14 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka014(pub u32);
impl Ltc0Pka014 {
    #[doc = "A0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka014 {
    #[inline(always)]
    fn default() -> Ltc0Pka014 {
        Ltc0Pka014(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka014 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka014")
            .field("pkha_a0", &self.pkha_a0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka014 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka014 {{ pkha_a0: {=u32:?} }}", self.pkha_a0())
    }
}
#[doc = "LTC PKHA A0 15 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka015(pub u32);
impl Ltc0Pka015 {
    #[doc = "A0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka015 {
    #[inline(always)]
    fn default() -> Ltc0Pka015 {
        Ltc0Pka015(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka015 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka015")
            .field("pkha_a0", &self.pkha_a0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka015 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka015 {{ pkha_a0: {=u32:?} }}", self.pkha_a0())
    }
}
#[doc = "LTC PKHA A0 2 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka02(pub u32);
impl Ltc0Pka02 {
    #[doc = "A0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka02 {
    #[inline(always)]
    fn default() -> Ltc0Pka02 {
        Ltc0Pka02(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka02 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka02")
            .field("pkha_a0", &self.pkha_a0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka02 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka02 {{ pkha_a0: {=u32:?} }}", self.pkha_a0())
    }
}
#[doc = "LTC PKHA A0 3 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka03(pub u32);
impl Ltc0Pka03 {
    #[doc = "A0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka03 {
    #[inline(always)]
    fn default() -> Ltc0Pka03 {
        Ltc0Pka03(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka03 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka03")
            .field("pkha_a0", &self.pkha_a0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka03 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka03 {{ pkha_a0: {=u32:?} }}", self.pkha_a0())
    }
}
#[doc = "LTC PKHA A0 4 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka04(pub u32);
impl Ltc0Pka04 {
    #[doc = "A0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka04 {
    #[inline(always)]
    fn default() -> Ltc0Pka04 {
        Ltc0Pka04(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka04 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka04")
            .field("pkha_a0", &self.pkha_a0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka04 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka04 {{ pkha_a0: {=u32:?} }}", self.pkha_a0())
    }
}
#[doc = "LTC PKHA A0 5 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka05(pub u32);
impl Ltc0Pka05 {
    #[doc = "A0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka05 {
    #[inline(always)]
    fn default() -> Ltc0Pka05 {
        Ltc0Pka05(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka05 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka05")
            .field("pkha_a0", &self.pkha_a0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka05 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka05 {{ pkha_a0: {=u32:?} }}", self.pkha_a0())
    }
}
#[doc = "LTC PKHA A0 6 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka06(pub u32);
impl Ltc0Pka06 {
    #[doc = "A0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka06 {
    #[inline(always)]
    fn default() -> Ltc0Pka06 {
        Ltc0Pka06(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka06 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka06")
            .field("pkha_a0", &self.pkha_a0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka06 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka06 {{ pkha_a0: {=u32:?} }}", self.pkha_a0())
    }
}
#[doc = "LTC PKHA A0 7 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka07(pub u32);
impl Ltc0Pka07 {
    #[doc = "A0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka07 {
    #[inline(always)]
    fn default() -> Ltc0Pka07 {
        Ltc0Pka07(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka07 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka07")
            .field("pkha_a0", &self.pkha_a0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka07 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka07 {{ pkha_a0: {=u32:?} }}", self.pkha_a0())
    }
}
#[doc = "LTC PKHA A0 8 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka08(pub u32);
impl Ltc0Pka08 {
    #[doc = "A0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka08 {
    #[inline(always)]
    fn default() -> Ltc0Pka08 {
        Ltc0Pka08(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka08 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka08")
            .field("pkha_a0", &self.pkha_a0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka08 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka08 {{ pkha_a0: {=u32:?} }}", self.pkha_a0())
    }
}
#[doc = "LTC PKHA A0 9 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka09(pub u32);
impl Ltc0Pka09 {
    #[doc = "A0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka09 {
    #[inline(always)]
    fn default() -> Ltc0Pka09 {
        Ltc0Pka09(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka09 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka09")
            .field("pkha_a0", &self.pkha_a0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka09 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka09 {{ pkha_a0: {=u32:?} }}", self.pkha_a0())
    }
}
#[doc = "LTC PKHA A1 0 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka10(pub u32);
impl Ltc0Pka10 {
    #[doc = "A1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka10 {
    #[inline(always)]
    fn default() -> Ltc0Pka10 {
        Ltc0Pka10(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka10 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka10")
            .field("pkha_a1", &self.pkha_a1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka10 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka10 {{ pkha_a1: {=u32:?} }}", self.pkha_a1())
    }
}
#[doc = "LTC PKHA A1 1 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka11(pub u32);
impl Ltc0Pka11 {
    #[doc = "A1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka11 {
    #[inline(always)]
    fn default() -> Ltc0Pka11 {
        Ltc0Pka11(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka11 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka11")
            .field("pkha_a1", &self.pkha_a1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka11 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka11 {{ pkha_a1: {=u32:?} }}", self.pkha_a1())
    }
}
#[doc = "LTC PKHA A1 10 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka110(pub u32);
impl Ltc0Pka110 {
    #[doc = "A1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka110 {
    #[inline(always)]
    fn default() -> Ltc0Pka110 {
        Ltc0Pka110(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka110 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka110")
            .field("pkha_a1", &self.pkha_a1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka110 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka110 {{ pkha_a1: {=u32:?} }}", self.pkha_a1())
    }
}
#[doc = "LTC PKHA A1 11 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka111(pub u32);
impl Ltc0Pka111 {
    #[doc = "A1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka111 {
    #[inline(always)]
    fn default() -> Ltc0Pka111 {
        Ltc0Pka111(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka111 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka111")
            .field("pkha_a1", &self.pkha_a1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka111 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka111 {{ pkha_a1: {=u32:?} }}", self.pkha_a1())
    }
}
#[doc = "LTC PKHA A1 12 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka112(pub u32);
impl Ltc0Pka112 {
    #[doc = "A1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka112 {
    #[inline(always)]
    fn default() -> Ltc0Pka112 {
        Ltc0Pka112(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka112 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka112")
            .field("pkha_a1", &self.pkha_a1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka112 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka112 {{ pkha_a1: {=u32:?} }}", self.pkha_a1())
    }
}
#[doc = "LTC PKHA A1 13 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka113(pub u32);
impl Ltc0Pka113 {
    #[doc = "A1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka113 {
    #[inline(always)]
    fn default() -> Ltc0Pka113 {
        Ltc0Pka113(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka113 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka113")
            .field("pkha_a1", &self.pkha_a1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka113 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka113 {{ pkha_a1: {=u32:?} }}", self.pkha_a1())
    }
}
#[doc = "LTC PKHA A1 14 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka114(pub u32);
impl Ltc0Pka114 {
    #[doc = "A1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka114 {
    #[inline(always)]
    fn default() -> Ltc0Pka114 {
        Ltc0Pka114(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka114 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka114")
            .field("pkha_a1", &self.pkha_a1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka114 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka114 {{ pkha_a1: {=u32:?} }}", self.pkha_a1())
    }
}
#[doc = "LTC PKHA A1 15 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka115(pub u32);
impl Ltc0Pka115 {
    #[doc = "A1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka115 {
    #[inline(always)]
    fn default() -> Ltc0Pka115 {
        Ltc0Pka115(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka115 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka115")
            .field("pkha_a1", &self.pkha_a1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka115 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka115 {{ pkha_a1: {=u32:?} }}", self.pkha_a1())
    }
}
#[doc = "LTC PKHA A1 2 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka12(pub u32);
impl Ltc0Pka12 {
    #[doc = "A1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka12 {
    #[inline(always)]
    fn default() -> Ltc0Pka12 {
        Ltc0Pka12(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka12 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka12")
            .field("pkha_a1", &self.pkha_a1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka12 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka12 {{ pkha_a1: {=u32:?} }}", self.pkha_a1())
    }
}
#[doc = "LTC PKHA A1 3 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka13(pub u32);
impl Ltc0Pka13 {
    #[doc = "A1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka13 {
    #[inline(always)]
    fn default() -> Ltc0Pka13 {
        Ltc0Pka13(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka13 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka13")
            .field("pkha_a1", &self.pkha_a1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka13 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka13 {{ pkha_a1: {=u32:?} }}", self.pkha_a1())
    }
}
#[doc = "LTC PKHA A1 4 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka14(pub u32);
impl Ltc0Pka14 {
    #[doc = "A1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka14 {
    #[inline(always)]
    fn default() -> Ltc0Pka14 {
        Ltc0Pka14(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka14 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka14")
            .field("pkha_a1", &self.pkha_a1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka14 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka14 {{ pkha_a1: {=u32:?} }}", self.pkha_a1())
    }
}
#[doc = "LTC PKHA A1 5 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka15(pub u32);
impl Ltc0Pka15 {
    #[doc = "A1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka15 {
    #[inline(always)]
    fn default() -> Ltc0Pka15 {
        Ltc0Pka15(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka15 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka15")
            .field("pkha_a1", &self.pkha_a1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka15 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka15 {{ pkha_a1: {=u32:?} }}", self.pkha_a1())
    }
}
#[doc = "LTC PKHA A1 6 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka16(pub u32);
impl Ltc0Pka16 {
    #[doc = "A1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka16 {
    #[inline(always)]
    fn default() -> Ltc0Pka16 {
        Ltc0Pka16(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka16 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka16")
            .field("pkha_a1", &self.pkha_a1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka16 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka16 {{ pkha_a1: {=u32:?} }}", self.pkha_a1())
    }
}
#[doc = "LTC PKHA A1 7 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka17(pub u32);
impl Ltc0Pka17 {
    #[doc = "A1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka17 {
    #[inline(always)]
    fn default() -> Ltc0Pka17 {
        Ltc0Pka17(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka17 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka17")
            .field("pkha_a1", &self.pkha_a1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka17 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka17 {{ pkha_a1: {=u32:?} }}", self.pkha_a1())
    }
}
#[doc = "LTC PKHA A1 8 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka18(pub u32);
impl Ltc0Pka18 {
    #[doc = "A1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka18 {
    #[inline(always)]
    fn default() -> Ltc0Pka18 {
        Ltc0Pka18(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka18 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka18")
            .field("pkha_a1", &self.pkha_a1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka18 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka18 {{ pkha_a1: {=u32:?} }}", self.pkha_a1())
    }
}
#[doc = "LTC PKHA A1 9 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka19(pub u32);
impl Ltc0Pka19 {
    #[doc = "A1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka19 {
    #[inline(always)]
    fn default() -> Ltc0Pka19 {
        Ltc0Pka19(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka19 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka19")
            .field("pkha_a1", &self.pkha_a1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka19 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka19 {{ pkha_a1: {=u32:?} }}", self.pkha_a1())
    }
}
#[doc = "LTC PKHA A2 0 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka20(pub u32);
impl Ltc0Pka20 {
    #[doc = "A2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka20 {
    #[inline(always)]
    fn default() -> Ltc0Pka20 {
        Ltc0Pka20(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka20 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka20")
            .field("pkha_a2", &self.pkha_a2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka20 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka20 {{ pkha_a2: {=u32:?} }}", self.pkha_a2())
    }
}
#[doc = "LTC PKHA A2 1 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka21(pub u32);
impl Ltc0Pka21 {
    #[doc = "A2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka21 {
    #[inline(always)]
    fn default() -> Ltc0Pka21 {
        Ltc0Pka21(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka21 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka21")
            .field("pkha_a2", &self.pkha_a2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka21 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka21 {{ pkha_a2: {=u32:?} }}", self.pkha_a2())
    }
}
#[doc = "LTC PKHA A2 10 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka210(pub u32);
impl Ltc0Pka210 {
    #[doc = "A2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka210 {
    #[inline(always)]
    fn default() -> Ltc0Pka210 {
        Ltc0Pka210(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka210 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka210")
            .field("pkha_a2", &self.pkha_a2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka210 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka210 {{ pkha_a2: {=u32:?} }}", self.pkha_a2())
    }
}
#[doc = "LTC PKHA A2 11 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka211(pub u32);
impl Ltc0Pka211 {
    #[doc = "A2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka211 {
    #[inline(always)]
    fn default() -> Ltc0Pka211 {
        Ltc0Pka211(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka211 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka211")
            .field("pkha_a2", &self.pkha_a2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka211 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka211 {{ pkha_a2: {=u32:?} }}", self.pkha_a2())
    }
}
#[doc = "LTC PKHA A2 12 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka212(pub u32);
impl Ltc0Pka212 {
    #[doc = "A2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka212 {
    #[inline(always)]
    fn default() -> Ltc0Pka212 {
        Ltc0Pka212(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka212 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka212")
            .field("pkha_a2", &self.pkha_a2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka212 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka212 {{ pkha_a2: {=u32:?} }}", self.pkha_a2())
    }
}
#[doc = "LTC PKHA A2 13 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka213(pub u32);
impl Ltc0Pka213 {
    #[doc = "A2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka213 {
    #[inline(always)]
    fn default() -> Ltc0Pka213 {
        Ltc0Pka213(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka213 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka213")
            .field("pkha_a2", &self.pkha_a2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka213 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka213 {{ pkha_a2: {=u32:?} }}", self.pkha_a2())
    }
}
#[doc = "LTC PKHA A2 14 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka214(pub u32);
impl Ltc0Pka214 {
    #[doc = "A2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka214 {
    #[inline(always)]
    fn default() -> Ltc0Pka214 {
        Ltc0Pka214(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka214 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka214")
            .field("pkha_a2", &self.pkha_a2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka214 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka214 {{ pkha_a2: {=u32:?} }}", self.pkha_a2())
    }
}
#[doc = "LTC PKHA A2 15 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka215(pub u32);
impl Ltc0Pka215 {
    #[doc = "A2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka215 {
    #[inline(always)]
    fn default() -> Ltc0Pka215 {
        Ltc0Pka215(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka215 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka215")
            .field("pkha_a2", &self.pkha_a2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka215 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka215 {{ pkha_a2: {=u32:?} }}", self.pkha_a2())
    }
}
#[doc = "LTC PKHA A2 2 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka22(pub u32);
impl Ltc0Pka22 {
    #[doc = "A2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka22 {
    #[inline(always)]
    fn default() -> Ltc0Pka22 {
        Ltc0Pka22(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka22 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka22")
            .field("pkha_a2", &self.pkha_a2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka22 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka22 {{ pkha_a2: {=u32:?} }}", self.pkha_a2())
    }
}
#[doc = "LTC PKHA A2 3 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka23(pub u32);
impl Ltc0Pka23 {
    #[doc = "A2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka23 {
    #[inline(always)]
    fn default() -> Ltc0Pka23 {
        Ltc0Pka23(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka23 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka23")
            .field("pkha_a2", &self.pkha_a2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka23 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka23 {{ pkha_a2: {=u32:?} }}", self.pkha_a2())
    }
}
#[doc = "LTC PKHA A2 4 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka24(pub u32);
impl Ltc0Pka24 {
    #[doc = "A2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka24 {
    #[inline(always)]
    fn default() -> Ltc0Pka24 {
        Ltc0Pka24(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka24 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka24")
            .field("pkha_a2", &self.pkha_a2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka24 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka24 {{ pkha_a2: {=u32:?} }}", self.pkha_a2())
    }
}
#[doc = "LTC PKHA A2 5 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka25(pub u32);
impl Ltc0Pka25 {
    #[doc = "A2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka25 {
    #[inline(always)]
    fn default() -> Ltc0Pka25 {
        Ltc0Pka25(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka25 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka25")
            .field("pkha_a2", &self.pkha_a2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka25 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka25 {{ pkha_a2: {=u32:?} }}", self.pkha_a2())
    }
}
#[doc = "LTC PKHA A2 6 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka26(pub u32);
impl Ltc0Pka26 {
    #[doc = "A2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka26 {
    #[inline(always)]
    fn default() -> Ltc0Pka26 {
        Ltc0Pka26(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka26 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka26")
            .field("pkha_a2", &self.pkha_a2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka26 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka26 {{ pkha_a2: {=u32:?} }}", self.pkha_a2())
    }
}
#[doc = "LTC PKHA A2 7 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka27(pub u32);
impl Ltc0Pka27 {
    #[doc = "A2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka27 {
    #[inline(always)]
    fn default() -> Ltc0Pka27 {
        Ltc0Pka27(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka27 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka27")
            .field("pkha_a2", &self.pkha_a2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka27 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka27 {{ pkha_a2: {=u32:?} }}", self.pkha_a2())
    }
}
#[doc = "LTC PKHA A2 8 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka28(pub u32);
impl Ltc0Pka28 {
    #[doc = "A2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka28 {
    #[inline(always)]
    fn default() -> Ltc0Pka28 {
        Ltc0Pka28(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka28 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka28")
            .field("pkha_a2", &self.pkha_a2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka28 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka28 {{ pkha_a2: {=u32:?} }}", self.pkha_a2())
    }
}
#[doc = "LTC PKHA A2 9 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka29(pub u32);
impl Ltc0Pka29 {
    #[doc = "A2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka29 {
    #[inline(always)]
    fn default() -> Ltc0Pka29 {
        Ltc0Pka29(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka29 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka29")
            .field("pkha_a2", &self.pkha_a2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka29 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka29 {{ pkha_a2: {=u32:?} }}", self.pkha_a2())
    }
}
#[doc = "LTC PKHA A3 0 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka30(pub u32);
impl Ltc0Pka30 {
    #[doc = "A3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka30 {
    #[inline(always)]
    fn default() -> Ltc0Pka30 {
        Ltc0Pka30(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka30 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka30")
            .field("pkha_a3", &self.pkha_a3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka30 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka30 {{ pkha_a3: {=u32:?} }}", self.pkha_a3())
    }
}
#[doc = "LTC PKHA A3 1 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka31(pub u32);
impl Ltc0Pka31 {
    #[doc = "A3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka31 {
    #[inline(always)]
    fn default() -> Ltc0Pka31 {
        Ltc0Pka31(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka31 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka31")
            .field("pkha_a3", &self.pkha_a3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka31 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka31 {{ pkha_a3: {=u32:?} }}", self.pkha_a3())
    }
}
#[doc = "LTC PKHA A3 10 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka310(pub u32);
impl Ltc0Pka310 {
    #[doc = "A3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka310 {
    #[inline(always)]
    fn default() -> Ltc0Pka310 {
        Ltc0Pka310(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka310 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka310")
            .field("pkha_a3", &self.pkha_a3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka310 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka310 {{ pkha_a3: {=u32:?} }}", self.pkha_a3())
    }
}
#[doc = "LTC PKHA A3 11 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka311(pub u32);
impl Ltc0Pka311 {
    #[doc = "A3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka311 {
    #[inline(always)]
    fn default() -> Ltc0Pka311 {
        Ltc0Pka311(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka311 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka311")
            .field("pkha_a3", &self.pkha_a3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka311 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka311 {{ pkha_a3: {=u32:?} }}", self.pkha_a3())
    }
}
#[doc = "LTC PKHA A3 12 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka312(pub u32);
impl Ltc0Pka312 {
    #[doc = "A3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka312 {
    #[inline(always)]
    fn default() -> Ltc0Pka312 {
        Ltc0Pka312(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka312 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka312")
            .field("pkha_a3", &self.pkha_a3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka312 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka312 {{ pkha_a3: {=u32:?} }}", self.pkha_a3())
    }
}
#[doc = "LTC PKHA A3 13 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka313(pub u32);
impl Ltc0Pka313 {
    #[doc = "A3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka313 {
    #[inline(always)]
    fn default() -> Ltc0Pka313 {
        Ltc0Pka313(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka313 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka313")
            .field("pkha_a3", &self.pkha_a3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka313 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka313 {{ pkha_a3: {=u32:?} }}", self.pkha_a3())
    }
}
#[doc = "LTC PKHA A3 14 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka314(pub u32);
impl Ltc0Pka314 {
    #[doc = "A3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka314 {
    #[inline(always)]
    fn default() -> Ltc0Pka314 {
        Ltc0Pka314(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka314 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka314")
            .field("pkha_a3", &self.pkha_a3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka314 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka314 {{ pkha_a3: {=u32:?} }}", self.pkha_a3())
    }
}
#[doc = "LTC PKHA A3 15 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka315(pub u32);
impl Ltc0Pka315 {
    #[doc = "A3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka315 {
    #[inline(always)]
    fn default() -> Ltc0Pka315 {
        Ltc0Pka315(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka315 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka315")
            .field("pkha_a3", &self.pkha_a3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka315 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka315 {{ pkha_a3: {=u32:?} }}", self.pkha_a3())
    }
}
#[doc = "LTC PKHA A3 2 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka32(pub u32);
impl Ltc0Pka32 {
    #[doc = "A3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka32 {
    #[inline(always)]
    fn default() -> Ltc0Pka32 {
        Ltc0Pka32(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka32 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka32")
            .field("pkha_a3", &self.pkha_a3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka32 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka32 {{ pkha_a3: {=u32:?} }}", self.pkha_a3())
    }
}
#[doc = "LTC PKHA A3 3 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka33(pub u32);
impl Ltc0Pka33 {
    #[doc = "A3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka33 {
    #[inline(always)]
    fn default() -> Ltc0Pka33 {
        Ltc0Pka33(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka33 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka33")
            .field("pkha_a3", &self.pkha_a3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka33 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka33 {{ pkha_a3: {=u32:?} }}", self.pkha_a3())
    }
}
#[doc = "LTC PKHA A3 4 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka34(pub u32);
impl Ltc0Pka34 {
    #[doc = "A3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka34 {
    #[inline(always)]
    fn default() -> Ltc0Pka34 {
        Ltc0Pka34(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka34 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka34")
            .field("pkha_a3", &self.pkha_a3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka34 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka34 {{ pkha_a3: {=u32:?} }}", self.pkha_a3())
    }
}
#[doc = "LTC PKHA A3 5 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka35(pub u32);
impl Ltc0Pka35 {
    #[doc = "A3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka35 {
    #[inline(always)]
    fn default() -> Ltc0Pka35 {
        Ltc0Pka35(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka35 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka35")
            .field("pkha_a3", &self.pkha_a3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka35 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka35 {{ pkha_a3: {=u32:?} }}", self.pkha_a3())
    }
}
#[doc = "LTC PKHA A3 6 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka36(pub u32);
impl Ltc0Pka36 {
    #[doc = "A3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka36 {
    #[inline(always)]
    fn default() -> Ltc0Pka36 {
        Ltc0Pka36(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka36 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka36")
            .field("pkha_a3", &self.pkha_a3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka36 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka36 {{ pkha_a3: {=u32:?} }}", self.pkha_a3())
    }
}
#[doc = "LTC PKHA A3 7 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka37(pub u32);
impl Ltc0Pka37 {
    #[doc = "A3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka37 {
    #[inline(always)]
    fn default() -> Ltc0Pka37 {
        Ltc0Pka37(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka37 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka37")
            .field("pkha_a3", &self.pkha_a3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka37 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka37 {{ pkha_a3: {=u32:?} }}", self.pkha_a3())
    }
}
#[doc = "LTC PKHA A3 8 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka38(pub u32);
impl Ltc0Pka38 {
    #[doc = "A3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka38 {
    #[inline(always)]
    fn default() -> Ltc0Pka38 {
        Ltc0Pka38(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka38 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka38")
            .field("pkha_a3", &self.pkha_a3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka38 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka38 {{ pkha_a3: {=u32:?} }}", self.pkha_a3())
    }
}
#[doc = "LTC PKHA A3 9 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pka39(pub u32);
impl Ltc0Pka39 {
    #[doc = "A3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_a3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "A3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_a3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pka39 {
    #[inline(always)]
    fn default() -> Ltc0Pka39 {
        Ltc0Pka39(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pka39 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pka39")
            .field("pkha_a3", &self.pkha_a3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pka39 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pka39 {{ pkha_a3: {=u32:?} }}", self.pkha_a3())
    }
}
#[doc = "LTC PKHA A Size Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkasz(pub u32);
impl Ltc0Pkasz {
    #[doc = "PKHA A Size. This is the size of the numeric value, in bytes, contained within the PKHA A Register."]
    #[must_use]
    #[inline(always)]
    pub const fn pkasz(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x01ff;
        val as u16
    }
    #[doc = "PKHA A Size. This is the size of the numeric value, in bytes, contained within the PKHA A Register."]
    #[inline(always)]
    pub const fn set_pkasz(&mut self, val: u16) {
        self.0 = (self.0 & !(0x01ff << 0usize)) | (((val as u32) & 0x01ff) << 0usize);
    }
}
impl Default for Ltc0Pkasz {
    #[inline(always)]
    fn default() -> Ltc0Pkasz {
        Ltc0Pkasz(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkasz {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkasz")
            .field("pkasz", &self.pkasz())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkasz {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkasz {{ pkasz: {=u16:?} }}", self.pkasz())
    }
}
#[doc = "LTC PKHA B0 0 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb00(pub u32);
impl Ltc0Pkb00 {
    #[doc = "B0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb00 {
    #[inline(always)]
    fn default() -> Ltc0Pkb00 {
        Ltc0Pkb00(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb00 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb00")
            .field("pkha_b0", &self.pkha_b0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb00 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb00 {{ pkha_b0: {=u32:?} }}", self.pkha_b0())
    }
}
#[doc = "LTC PKHA B0 1 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb01(pub u32);
impl Ltc0Pkb01 {
    #[doc = "B0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb01 {
    #[inline(always)]
    fn default() -> Ltc0Pkb01 {
        Ltc0Pkb01(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb01 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb01")
            .field("pkha_b0", &self.pkha_b0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb01 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb01 {{ pkha_b0: {=u32:?} }}", self.pkha_b0())
    }
}
#[doc = "LTC PKHA B0 10 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb010(pub u32);
impl Ltc0Pkb010 {
    #[doc = "B0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb010 {
    #[inline(always)]
    fn default() -> Ltc0Pkb010 {
        Ltc0Pkb010(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb010 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb010")
            .field("pkha_b0", &self.pkha_b0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb010 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb010 {{ pkha_b0: {=u32:?} }}", self.pkha_b0())
    }
}
#[doc = "LTC PKHA B0 11 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb011(pub u32);
impl Ltc0Pkb011 {
    #[doc = "B0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb011 {
    #[inline(always)]
    fn default() -> Ltc0Pkb011 {
        Ltc0Pkb011(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb011 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb011")
            .field("pkha_b0", &self.pkha_b0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb011 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb011 {{ pkha_b0: {=u32:?} }}", self.pkha_b0())
    }
}
#[doc = "LTC PKHA B0 12 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb012(pub u32);
impl Ltc0Pkb012 {
    #[doc = "B0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb012 {
    #[inline(always)]
    fn default() -> Ltc0Pkb012 {
        Ltc0Pkb012(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb012 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb012")
            .field("pkha_b0", &self.pkha_b0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb012 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb012 {{ pkha_b0: {=u32:?} }}", self.pkha_b0())
    }
}
#[doc = "LTC PKHA B0 13 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb013(pub u32);
impl Ltc0Pkb013 {
    #[doc = "B0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb013 {
    #[inline(always)]
    fn default() -> Ltc0Pkb013 {
        Ltc0Pkb013(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb013 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb013")
            .field("pkha_b0", &self.pkha_b0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb013 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb013 {{ pkha_b0: {=u32:?} }}", self.pkha_b0())
    }
}
#[doc = "LTC PKHA B0 14 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb014(pub u32);
impl Ltc0Pkb014 {
    #[doc = "B0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb014 {
    #[inline(always)]
    fn default() -> Ltc0Pkb014 {
        Ltc0Pkb014(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb014 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb014")
            .field("pkha_b0", &self.pkha_b0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb014 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb014 {{ pkha_b0: {=u32:?} }}", self.pkha_b0())
    }
}
#[doc = "LTC PKHA B0 15 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb015(pub u32);
impl Ltc0Pkb015 {
    #[doc = "B0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb015 {
    #[inline(always)]
    fn default() -> Ltc0Pkb015 {
        Ltc0Pkb015(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb015 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb015")
            .field("pkha_b0", &self.pkha_b0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb015 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb015 {{ pkha_b0: {=u32:?} }}", self.pkha_b0())
    }
}
#[doc = "LTC PKHA B0 2 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb02(pub u32);
impl Ltc0Pkb02 {
    #[doc = "B0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb02 {
    #[inline(always)]
    fn default() -> Ltc0Pkb02 {
        Ltc0Pkb02(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb02 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb02")
            .field("pkha_b0", &self.pkha_b0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb02 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb02 {{ pkha_b0: {=u32:?} }}", self.pkha_b0())
    }
}
#[doc = "LTC PKHA B0 3 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb03(pub u32);
impl Ltc0Pkb03 {
    #[doc = "B0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb03 {
    #[inline(always)]
    fn default() -> Ltc0Pkb03 {
        Ltc0Pkb03(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb03 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb03")
            .field("pkha_b0", &self.pkha_b0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb03 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb03 {{ pkha_b0: {=u32:?} }}", self.pkha_b0())
    }
}
#[doc = "LTC PKHA B0 4 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb04(pub u32);
impl Ltc0Pkb04 {
    #[doc = "B0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb04 {
    #[inline(always)]
    fn default() -> Ltc0Pkb04 {
        Ltc0Pkb04(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb04 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb04")
            .field("pkha_b0", &self.pkha_b0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb04 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb04 {{ pkha_b0: {=u32:?} }}", self.pkha_b0())
    }
}
#[doc = "LTC PKHA B0 5 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb05(pub u32);
impl Ltc0Pkb05 {
    #[doc = "B0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb05 {
    #[inline(always)]
    fn default() -> Ltc0Pkb05 {
        Ltc0Pkb05(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb05 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb05")
            .field("pkha_b0", &self.pkha_b0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb05 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb05 {{ pkha_b0: {=u32:?} }}", self.pkha_b0())
    }
}
#[doc = "LTC PKHA B0 6 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb06(pub u32);
impl Ltc0Pkb06 {
    #[doc = "B0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb06 {
    #[inline(always)]
    fn default() -> Ltc0Pkb06 {
        Ltc0Pkb06(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb06 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb06")
            .field("pkha_b0", &self.pkha_b0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb06 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb06 {{ pkha_b0: {=u32:?} }}", self.pkha_b0())
    }
}
#[doc = "LTC PKHA B0 7 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb07(pub u32);
impl Ltc0Pkb07 {
    #[doc = "B0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb07 {
    #[inline(always)]
    fn default() -> Ltc0Pkb07 {
        Ltc0Pkb07(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb07 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb07")
            .field("pkha_b0", &self.pkha_b0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb07 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb07 {{ pkha_b0: {=u32:?} }}", self.pkha_b0())
    }
}
#[doc = "LTC PKHA B0 8 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb08(pub u32);
impl Ltc0Pkb08 {
    #[doc = "B0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb08 {
    #[inline(always)]
    fn default() -> Ltc0Pkb08 {
        Ltc0Pkb08(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb08 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb08")
            .field("pkha_b0", &self.pkha_b0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb08 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb08 {{ pkha_b0: {=u32:?} }}", self.pkha_b0())
    }
}
#[doc = "LTC PKHA B0 9 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb09(pub u32);
impl Ltc0Pkb09 {
    #[doc = "B0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb09 {
    #[inline(always)]
    fn default() -> Ltc0Pkb09 {
        Ltc0Pkb09(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb09 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb09")
            .field("pkha_b0", &self.pkha_b0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb09 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb09 {{ pkha_b0: {=u32:?} }}", self.pkha_b0())
    }
}
#[doc = "LTC PKHA B1 0 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb10(pub u32);
impl Ltc0Pkb10 {
    #[doc = "B1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb10 {
    #[inline(always)]
    fn default() -> Ltc0Pkb10 {
        Ltc0Pkb10(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb10 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb10")
            .field("pkha_b1", &self.pkha_b1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb10 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb10 {{ pkha_b1: {=u32:?} }}", self.pkha_b1())
    }
}
#[doc = "LTC PKHA B1 1 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb11(pub u32);
impl Ltc0Pkb11 {
    #[doc = "B1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb11 {
    #[inline(always)]
    fn default() -> Ltc0Pkb11 {
        Ltc0Pkb11(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb11 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb11")
            .field("pkha_b1", &self.pkha_b1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb11 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb11 {{ pkha_b1: {=u32:?} }}", self.pkha_b1())
    }
}
#[doc = "LTC PKHA B1 10 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb110(pub u32);
impl Ltc0Pkb110 {
    #[doc = "B1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb110 {
    #[inline(always)]
    fn default() -> Ltc0Pkb110 {
        Ltc0Pkb110(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb110 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb110")
            .field("pkha_b1", &self.pkha_b1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb110 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb110 {{ pkha_b1: {=u32:?} }}", self.pkha_b1())
    }
}
#[doc = "LTC PKHA B1 11 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb111(pub u32);
impl Ltc0Pkb111 {
    #[doc = "B1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb111 {
    #[inline(always)]
    fn default() -> Ltc0Pkb111 {
        Ltc0Pkb111(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb111 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb111")
            .field("pkha_b1", &self.pkha_b1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb111 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb111 {{ pkha_b1: {=u32:?} }}", self.pkha_b1())
    }
}
#[doc = "LTC PKHA B1 12 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb112(pub u32);
impl Ltc0Pkb112 {
    #[doc = "B1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb112 {
    #[inline(always)]
    fn default() -> Ltc0Pkb112 {
        Ltc0Pkb112(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb112 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb112")
            .field("pkha_b1", &self.pkha_b1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb112 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb112 {{ pkha_b1: {=u32:?} }}", self.pkha_b1())
    }
}
#[doc = "LTC PKHA B1 13 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb113(pub u32);
impl Ltc0Pkb113 {
    #[doc = "B1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb113 {
    #[inline(always)]
    fn default() -> Ltc0Pkb113 {
        Ltc0Pkb113(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb113 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb113")
            .field("pkha_b1", &self.pkha_b1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb113 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb113 {{ pkha_b1: {=u32:?} }}", self.pkha_b1())
    }
}
#[doc = "LTC PKHA B1 14 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb114(pub u32);
impl Ltc0Pkb114 {
    #[doc = "B1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb114 {
    #[inline(always)]
    fn default() -> Ltc0Pkb114 {
        Ltc0Pkb114(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb114 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb114")
            .field("pkha_b1", &self.pkha_b1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb114 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb114 {{ pkha_b1: {=u32:?} }}", self.pkha_b1())
    }
}
#[doc = "LTC PKHA B1 15 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb115(pub u32);
impl Ltc0Pkb115 {
    #[doc = "B1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb115 {
    #[inline(always)]
    fn default() -> Ltc0Pkb115 {
        Ltc0Pkb115(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb115 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb115")
            .field("pkha_b1", &self.pkha_b1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb115 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb115 {{ pkha_b1: {=u32:?} }}", self.pkha_b1())
    }
}
#[doc = "LTC PKHA B1 2 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb12(pub u32);
impl Ltc0Pkb12 {
    #[doc = "B1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb12 {
    #[inline(always)]
    fn default() -> Ltc0Pkb12 {
        Ltc0Pkb12(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb12 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb12")
            .field("pkha_b1", &self.pkha_b1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb12 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb12 {{ pkha_b1: {=u32:?} }}", self.pkha_b1())
    }
}
#[doc = "LTC PKHA B1 3 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb13(pub u32);
impl Ltc0Pkb13 {
    #[doc = "B1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb13 {
    #[inline(always)]
    fn default() -> Ltc0Pkb13 {
        Ltc0Pkb13(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb13 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb13")
            .field("pkha_b1", &self.pkha_b1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb13 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb13 {{ pkha_b1: {=u32:?} }}", self.pkha_b1())
    }
}
#[doc = "LTC PKHA B1 4 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb14(pub u32);
impl Ltc0Pkb14 {
    #[doc = "B1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb14 {
    #[inline(always)]
    fn default() -> Ltc0Pkb14 {
        Ltc0Pkb14(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb14 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb14")
            .field("pkha_b1", &self.pkha_b1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb14 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb14 {{ pkha_b1: {=u32:?} }}", self.pkha_b1())
    }
}
#[doc = "LTC PKHA B1 5 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb15(pub u32);
impl Ltc0Pkb15 {
    #[doc = "B1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb15 {
    #[inline(always)]
    fn default() -> Ltc0Pkb15 {
        Ltc0Pkb15(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb15 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb15")
            .field("pkha_b1", &self.pkha_b1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb15 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb15 {{ pkha_b1: {=u32:?} }}", self.pkha_b1())
    }
}
#[doc = "LTC PKHA B1 6 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb16(pub u32);
impl Ltc0Pkb16 {
    #[doc = "B1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb16 {
    #[inline(always)]
    fn default() -> Ltc0Pkb16 {
        Ltc0Pkb16(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb16 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb16")
            .field("pkha_b1", &self.pkha_b1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb16 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb16 {{ pkha_b1: {=u32:?} }}", self.pkha_b1())
    }
}
#[doc = "LTC PKHA B1 7 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb17(pub u32);
impl Ltc0Pkb17 {
    #[doc = "B1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb17 {
    #[inline(always)]
    fn default() -> Ltc0Pkb17 {
        Ltc0Pkb17(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb17 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb17")
            .field("pkha_b1", &self.pkha_b1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb17 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb17 {{ pkha_b1: {=u32:?} }}", self.pkha_b1())
    }
}
#[doc = "LTC PKHA B1 8 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb18(pub u32);
impl Ltc0Pkb18 {
    #[doc = "B1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb18 {
    #[inline(always)]
    fn default() -> Ltc0Pkb18 {
        Ltc0Pkb18(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb18 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb18")
            .field("pkha_b1", &self.pkha_b1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb18 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb18 {{ pkha_b1: {=u32:?} }}", self.pkha_b1())
    }
}
#[doc = "LTC PKHA B1 9 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb19(pub u32);
impl Ltc0Pkb19 {
    #[doc = "B1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb19 {
    #[inline(always)]
    fn default() -> Ltc0Pkb19 {
        Ltc0Pkb19(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb19 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb19")
            .field("pkha_b1", &self.pkha_b1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb19 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb19 {{ pkha_b1: {=u32:?} }}", self.pkha_b1())
    }
}
#[doc = "LTC PKHA B2 0 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb20(pub u32);
impl Ltc0Pkb20 {
    #[doc = "B2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb20 {
    #[inline(always)]
    fn default() -> Ltc0Pkb20 {
        Ltc0Pkb20(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb20 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb20")
            .field("pkha_b2", &self.pkha_b2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb20 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb20 {{ pkha_b2: {=u32:?} }}", self.pkha_b2())
    }
}
#[doc = "LTC PKHA B2 1 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb21(pub u32);
impl Ltc0Pkb21 {
    #[doc = "B2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb21 {
    #[inline(always)]
    fn default() -> Ltc0Pkb21 {
        Ltc0Pkb21(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb21 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb21")
            .field("pkha_b2", &self.pkha_b2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb21 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb21 {{ pkha_b2: {=u32:?} }}", self.pkha_b2())
    }
}
#[doc = "LTC PKHA B2 10 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb210(pub u32);
impl Ltc0Pkb210 {
    #[doc = "B2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb210 {
    #[inline(always)]
    fn default() -> Ltc0Pkb210 {
        Ltc0Pkb210(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb210 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb210")
            .field("pkha_b2", &self.pkha_b2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb210 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb210 {{ pkha_b2: {=u32:?} }}", self.pkha_b2())
    }
}
#[doc = "LTC PKHA B2 11 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb211(pub u32);
impl Ltc0Pkb211 {
    #[doc = "B2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb211 {
    #[inline(always)]
    fn default() -> Ltc0Pkb211 {
        Ltc0Pkb211(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb211 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb211")
            .field("pkha_b2", &self.pkha_b2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb211 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb211 {{ pkha_b2: {=u32:?} }}", self.pkha_b2())
    }
}
#[doc = "LTC PKHA B2 12 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb212(pub u32);
impl Ltc0Pkb212 {
    #[doc = "B2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb212 {
    #[inline(always)]
    fn default() -> Ltc0Pkb212 {
        Ltc0Pkb212(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb212 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb212")
            .field("pkha_b2", &self.pkha_b2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb212 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb212 {{ pkha_b2: {=u32:?} }}", self.pkha_b2())
    }
}
#[doc = "LTC PKHA B2 13 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb213(pub u32);
impl Ltc0Pkb213 {
    #[doc = "B2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb213 {
    #[inline(always)]
    fn default() -> Ltc0Pkb213 {
        Ltc0Pkb213(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb213 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb213")
            .field("pkha_b2", &self.pkha_b2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb213 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb213 {{ pkha_b2: {=u32:?} }}", self.pkha_b2())
    }
}
#[doc = "LTC PKHA B2 14 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb214(pub u32);
impl Ltc0Pkb214 {
    #[doc = "B2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb214 {
    #[inline(always)]
    fn default() -> Ltc0Pkb214 {
        Ltc0Pkb214(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb214 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb214")
            .field("pkha_b2", &self.pkha_b2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb214 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb214 {{ pkha_b2: {=u32:?} }}", self.pkha_b2())
    }
}
#[doc = "LTC PKHA B2 15 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb215(pub u32);
impl Ltc0Pkb215 {
    #[doc = "B2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb215 {
    #[inline(always)]
    fn default() -> Ltc0Pkb215 {
        Ltc0Pkb215(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb215 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb215")
            .field("pkha_b2", &self.pkha_b2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb215 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb215 {{ pkha_b2: {=u32:?} }}", self.pkha_b2())
    }
}
#[doc = "LTC PKHA B2 2 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb22(pub u32);
impl Ltc0Pkb22 {
    #[doc = "B2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb22 {
    #[inline(always)]
    fn default() -> Ltc0Pkb22 {
        Ltc0Pkb22(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb22 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb22")
            .field("pkha_b2", &self.pkha_b2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb22 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb22 {{ pkha_b2: {=u32:?} }}", self.pkha_b2())
    }
}
#[doc = "LTC PKHA B2 3 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb23(pub u32);
impl Ltc0Pkb23 {
    #[doc = "B2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb23 {
    #[inline(always)]
    fn default() -> Ltc0Pkb23 {
        Ltc0Pkb23(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb23 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb23")
            .field("pkha_b2", &self.pkha_b2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb23 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb23 {{ pkha_b2: {=u32:?} }}", self.pkha_b2())
    }
}
#[doc = "LTC PKHA B2 4 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb24(pub u32);
impl Ltc0Pkb24 {
    #[doc = "B2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb24 {
    #[inline(always)]
    fn default() -> Ltc0Pkb24 {
        Ltc0Pkb24(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb24 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb24")
            .field("pkha_b2", &self.pkha_b2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb24 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb24 {{ pkha_b2: {=u32:?} }}", self.pkha_b2())
    }
}
#[doc = "LTC PKHA B2 5 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb25(pub u32);
impl Ltc0Pkb25 {
    #[doc = "B2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb25 {
    #[inline(always)]
    fn default() -> Ltc0Pkb25 {
        Ltc0Pkb25(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb25 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb25")
            .field("pkha_b2", &self.pkha_b2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb25 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb25 {{ pkha_b2: {=u32:?} }}", self.pkha_b2())
    }
}
#[doc = "LTC PKHA B2 6 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb26(pub u32);
impl Ltc0Pkb26 {
    #[doc = "B2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb26 {
    #[inline(always)]
    fn default() -> Ltc0Pkb26 {
        Ltc0Pkb26(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb26 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb26")
            .field("pkha_b2", &self.pkha_b2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb26 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb26 {{ pkha_b2: {=u32:?} }}", self.pkha_b2())
    }
}
#[doc = "LTC PKHA B2 7 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb27(pub u32);
impl Ltc0Pkb27 {
    #[doc = "B2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb27 {
    #[inline(always)]
    fn default() -> Ltc0Pkb27 {
        Ltc0Pkb27(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb27 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb27")
            .field("pkha_b2", &self.pkha_b2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb27 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb27 {{ pkha_b2: {=u32:?} }}", self.pkha_b2())
    }
}
#[doc = "LTC PKHA B2 8 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb28(pub u32);
impl Ltc0Pkb28 {
    #[doc = "B2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb28 {
    #[inline(always)]
    fn default() -> Ltc0Pkb28 {
        Ltc0Pkb28(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb28 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb28")
            .field("pkha_b2", &self.pkha_b2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb28 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb28 {{ pkha_b2: {=u32:?} }}", self.pkha_b2())
    }
}
#[doc = "LTC PKHA B2 9 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb29(pub u32);
impl Ltc0Pkb29 {
    #[doc = "B2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb29 {
    #[inline(always)]
    fn default() -> Ltc0Pkb29 {
        Ltc0Pkb29(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb29 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb29")
            .field("pkha_b2", &self.pkha_b2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb29 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb29 {{ pkha_b2: {=u32:?} }}", self.pkha_b2())
    }
}
#[doc = "LTC PKHA B3 0 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb30(pub u32);
impl Ltc0Pkb30 {
    #[doc = "B3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb30 {
    #[inline(always)]
    fn default() -> Ltc0Pkb30 {
        Ltc0Pkb30(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb30 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb30")
            .field("pkha_b3", &self.pkha_b3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb30 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb30 {{ pkha_b3: {=u32:?} }}", self.pkha_b3())
    }
}
#[doc = "LTC PKHA B3 1 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb31(pub u32);
impl Ltc0Pkb31 {
    #[doc = "B3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb31 {
    #[inline(always)]
    fn default() -> Ltc0Pkb31 {
        Ltc0Pkb31(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb31 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb31")
            .field("pkha_b3", &self.pkha_b3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb31 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb31 {{ pkha_b3: {=u32:?} }}", self.pkha_b3())
    }
}
#[doc = "LTC PKHA B3 10 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb310(pub u32);
impl Ltc0Pkb310 {
    #[doc = "B3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb310 {
    #[inline(always)]
    fn default() -> Ltc0Pkb310 {
        Ltc0Pkb310(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb310 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb310")
            .field("pkha_b3", &self.pkha_b3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb310 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb310 {{ pkha_b3: {=u32:?} }}", self.pkha_b3())
    }
}
#[doc = "LTC PKHA B3 11 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb311(pub u32);
impl Ltc0Pkb311 {
    #[doc = "B3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb311 {
    #[inline(always)]
    fn default() -> Ltc0Pkb311 {
        Ltc0Pkb311(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb311 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb311")
            .field("pkha_b3", &self.pkha_b3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb311 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb311 {{ pkha_b3: {=u32:?} }}", self.pkha_b3())
    }
}
#[doc = "LTC PKHA B3 12 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb312(pub u32);
impl Ltc0Pkb312 {
    #[doc = "B3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb312 {
    #[inline(always)]
    fn default() -> Ltc0Pkb312 {
        Ltc0Pkb312(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb312 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb312")
            .field("pkha_b3", &self.pkha_b3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb312 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb312 {{ pkha_b3: {=u32:?} }}", self.pkha_b3())
    }
}
#[doc = "LTC PKHA B3 13 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb313(pub u32);
impl Ltc0Pkb313 {
    #[doc = "B3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb313 {
    #[inline(always)]
    fn default() -> Ltc0Pkb313 {
        Ltc0Pkb313(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb313 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb313")
            .field("pkha_b3", &self.pkha_b3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb313 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb313 {{ pkha_b3: {=u32:?} }}", self.pkha_b3())
    }
}
#[doc = "LTC PKHA B3 14 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb314(pub u32);
impl Ltc0Pkb314 {
    #[doc = "B3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb314 {
    #[inline(always)]
    fn default() -> Ltc0Pkb314 {
        Ltc0Pkb314(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb314 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb314")
            .field("pkha_b3", &self.pkha_b3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb314 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb314 {{ pkha_b3: {=u32:?} }}", self.pkha_b3())
    }
}
#[doc = "LTC PKHA B3 15 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb315(pub u32);
impl Ltc0Pkb315 {
    #[doc = "B3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb315 {
    #[inline(always)]
    fn default() -> Ltc0Pkb315 {
        Ltc0Pkb315(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb315 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb315")
            .field("pkha_b3", &self.pkha_b3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb315 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb315 {{ pkha_b3: {=u32:?} }}", self.pkha_b3())
    }
}
#[doc = "LTC PKHA B3 2 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb32(pub u32);
impl Ltc0Pkb32 {
    #[doc = "B3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb32 {
    #[inline(always)]
    fn default() -> Ltc0Pkb32 {
        Ltc0Pkb32(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb32 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb32")
            .field("pkha_b3", &self.pkha_b3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb32 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb32 {{ pkha_b3: {=u32:?} }}", self.pkha_b3())
    }
}
#[doc = "LTC PKHA B3 3 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb33(pub u32);
impl Ltc0Pkb33 {
    #[doc = "B3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb33 {
    #[inline(always)]
    fn default() -> Ltc0Pkb33 {
        Ltc0Pkb33(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb33 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb33")
            .field("pkha_b3", &self.pkha_b3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb33 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb33 {{ pkha_b3: {=u32:?} }}", self.pkha_b3())
    }
}
#[doc = "LTC PKHA B3 4 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb34(pub u32);
impl Ltc0Pkb34 {
    #[doc = "B3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb34 {
    #[inline(always)]
    fn default() -> Ltc0Pkb34 {
        Ltc0Pkb34(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb34 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb34")
            .field("pkha_b3", &self.pkha_b3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb34 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb34 {{ pkha_b3: {=u32:?} }}", self.pkha_b3())
    }
}
#[doc = "LTC PKHA B3 5 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb35(pub u32);
impl Ltc0Pkb35 {
    #[doc = "B3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb35 {
    #[inline(always)]
    fn default() -> Ltc0Pkb35 {
        Ltc0Pkb35(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb35 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb35")
            .field("pkha_b3", &self.pkha_b3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb35 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb35 {{ pkha_b3: {=u32:?} }}", self.pkha_b3())
    }
}
#[doc = "LTC PKHA B3 6 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb36(pub u32);
impl Ltc0Pkb36 {
    #[doc = "B3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb36 {
    #[inline(always)]
    fn default() -> Ltc0Pkb36 {
        Ltc0Pkb36(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb36 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb36")
            .field("pkha_b3", &self.pkha_b3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb36 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb36 {{ pkha_b3: {=u32:?} }}", self.pkha_b3())
    }
}
#[doc = "LTC PKHA B3 7 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb37(pub u32);
impl Ltc0Pkb37 {
    #[doc = "B3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb37 {
    #[inline(always)]
    fn default() -> Ltc0Pkb37 {
        Ltc0Pkb37(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb37 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb37")
            .field("pkha_b3", &self.pkha_b3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb37 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb37 {{ pkha_b3: {=u32:?} }}", self.pkha_b3())
    }
}
#[doc = "LTC PKHA B3 8 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb38(pub u32);
impl Ltc0Pkb38 {
    #[doc = "B3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb38 {
    #[inline(always)]
    fn default() -> Ltc0Pkb38 {
        Ltc0Pkb38(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb38 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb38")
            .field("pkha_b3", &self.pkha_b3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb38 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb38 {{ pkha_b3: {=u32:?} }}", self.pkha_b3())
    }
}
#[doc = "LTC PKHA B3 9 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkb39(pub u32);
impl Ltc0Pkb39 {
    #[doc = "B3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_b3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "B3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_b3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkb39 {
    #[inline(always)]
    fn default() -> Ltc0Pkb39 {
        Ltc0Pkb39(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkb39 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkb39")
            .field("pkha_b3", &self.pkha_b3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkb39 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkb39 {{ pkha_b3: {=u32:?} }}", self.pkha_b3())
    }
}
#[doc = "LTC PKHA B Size Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkbsz(pub u32);
impl Ltc0Pkbsz {
    #[doc = "PKHA B Size. This is the size of the numeric value, in bytes, contained within the PKHA B Register."]
    #[must_use]
    #[inline(always)]
    pub const fn pkbsz(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x01ff;
        val as u16
    }
    #[doc = "PKHA B Size. This is the size of the numeric value, in bytes, contained within the PKHA B Register."]
    #[inline(always)]
    pub const fn set_pkbsz(&mut self, val: u16) {
        self.0 = (self.0 & !(0x01ff << 0usize)) | (((val as u32) & 0x01ff) << 0usize);
    }
}
impl Default for Ltc0Pkbsz {
    #[inline(always)]
    fn default() -> Ltc0Pkbsz {
        Ltc0Pkbsz(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkbsz {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkbsz")
            .field("pkbsz", &self.pkbsz())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkbsz {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkbsz {{ pkbsz: {=u16:?} }}", self.pkbsz())
    }
}
#[doc = "LTC PKHA E0 0 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke00(pub u32);
impl Ltc0Pke00 {
    #[doc = "E0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke00 {
    #[inline(always)]
    fn default() -> Ltc0Pke00 {
        Ltc0Pke00(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke00 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke00")
            .field("pkha_e0", &self.pkha_e0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke00 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke00 {{ pkha_e0: {=u32:?} }}", self.pkha_e0())
    }
}
#[doc = "LTC PKHA E0 1 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke01(pub u32);
impl Ltc0Pke01 {
    #[doc = "E0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke01 {
    #[inline(always)]
    fn default() -> Ltc0Pke01 {
        Ltc0Pke01(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke01 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke01")
            .field("pkha_e0", &self.pkha_e0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke01 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke01 {{ pkha_e0: {=u32:?} }}", self.pkha_e0())
    }
}
#[doc = "LTC PKHA E0 10 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke010(pub u32);
impl Ltc0Pke010 {
    #[doc = "E0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke010 {
    #[inline(always)]
    fn default() -> Ltc0Pke010 {
        Ltc0Pke010(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke010 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke010")
            .field("pkha_e0", &self.pkha_e0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke010 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke010 {{ pkha_e0: {=u32:?} }}", self.pkha_e0())
    }
}
#[doc = "LTC PKHA E0 11 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke011(pub u32);
impl Ltc0Pke011 {
    #[doc = "E0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke011 {
    #[inline(always)]
    fn default() -> Ltc0Pke011 {
        Ltc0Pke011(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke011 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke011")
            .field("pkha_e0", &self.pkha_e0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke011 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke011 {{ pkha_e0: {=u32:?} }}", self.pkha_e0())
    }
}
#[doc = "LTC PKHA E0 12 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke012(pub u32);
impl Ltc0Pke012 {
    #[doc = "E0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke012 {
    #[inline(always)]
    fn default() -> Ltc0Pke012 {
        Ltc0Pke012(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke012 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke012")
            .field("pkha_e0", &self.pkha_e0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke012 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke012 {{ pkha_e0: {=u32:?} }}", self.pkha_e0())
    }
}
#[doc = "LTC PKHA E0 13 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke013(pub u32);
impl Ltc0Pke013 {
    #[doc = "E0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke013 {
    #[inline(always)]
    fn default() -> Ltc0Pke013 {
        Ltc0Pke013(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke013 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke013")
            .field("pkha_e0", &self.pkha_e0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke013 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke013 {{ pkha_e0: {=u32:?} }}", self.pkha_e0())
    }
}
#[doc = "LTC PKHA E0 14 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke014(pub u32);
impl Ltc0Pke014 {
    #[doc = "E0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke014 {
    #[inline(always)]
    fn default() -> Ltc0Pke014 {
        Ltc0Pke014(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke014 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke014")
            .field("pkha_e0", &self.pkha_e0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke014 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke014 {{ pkha_e0: {=u32:?} }}", self.pkha_e0())
    }
}
#[doc = "LTC PKHA E0 15 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke015(pub u32);
impl Ltc0Pke015 {
    #[doc = "E0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke015 {
    #[inline(always)]
    fn default() -> Ltc0Pke015 {
        Ltc0Pke015(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke015 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke015")
            .field("pkha_e0", &self.pkha_e0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke015 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke015 {{ pkha_e0: {=u32:?} }}", self.pkha_e0())
    }
}
#[doc = "LTC PKHA E0 2 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke02(pub u32);
impl Ltc0Pke02 {
    #[doc = "E0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke02 {
    #[inline(always)]
    fn default() -> Ltc0Pke02 {
        Ltc0Pke02(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke02 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke02")
            .field("pkha_e0", &self.pkha_e0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke02 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke02 {{ pkha_e0: {=u32:?} }}", self.pkha_e0())
    }
}
#[doc = "LTC PKHA E0 3 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke03(pub u32);
impl Ltc0Pke03 {
    #[doc = "E0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke03 {
    #[inline(always)]
    fn default() -> Ltc0Pke03 {
        Ltc0Pke03(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke03 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke03")
            .field("pkha_e0", &self.pkha_e0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke03 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke03 {{ pkha_e0: {=u32:?} }}", self.pkha_e0())
    }
}
#[doc = "LTC PKHA E0 4 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke04(pub u32);
impl Ltc0Pke04 {
    #[doc = "E0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke04 {
    #[inline(always)]
    fn default() -> Ltc0Pke04 {
        Ltc0Pke04(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke04 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke04")
            .field("pkha_e0", &self.pkha_e0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke04 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke04 {{ pkha_e0: {=u32:?} }}", self.pkha_e0())
    }
}
#[doc = "LTC PKHA E0 5 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke05(pub u32);
impl Ltc0Pke05 {
    #[doc = "E0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke05 {
    #[inline(always)]
    fn default() -> Ltc0Pke05 {
        Ltc0Pke05(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke05 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke05")
            .field("pkha_e0", &self.pkha_e0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke05 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke05 {{ pkha_e0: {=u32:?} }}", self.pkha_e0())
    }
}
#[doc = "LTC PKHA E0 6 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke06(pub u32);
impl Ltc0Pke06 {
    #[doc = "E0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke06 {
    #[inline(always)]
    fn default() -> Ltc0Pke06 {
        Ltc0Pke06(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke06 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke06")
            .field("pkha_e0", &self.pkha_e0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke06 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke06 {{ pkha_e0: {=u32:?} }}", self.pkha_e0())
    }
}
#[doc = "LTC PKHA E0 7 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke07(pub u32);
impl Ltc0Pke07 {
    #[doc = "E0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke07 {
    #[inline(always)]
    fn default() -> Ltc0Pke07 {
        Ltc0Pke07(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke07 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke07")
            .field("pkha_e0", &self.pkha_e0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke07 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke07 {{ pkha_e0: {=u32:?} }}", self.pkha_e0())
    }
}
#[doc = "LTC PKHA E0 8 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke08(pub u32);
impl Ltc0Pke08 {
    #[doc = "E0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke08 {
    #[inline(always)]
    fn default() -> Ltc0Pke08 {
        Ltc0Pke08(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke08 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke08")
            .field("pkha_e0", &self.pkha_e0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke08 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke08 {{ pkha_e0: {=u32:?} }}", self.pkha_e0())
    }
}
#[doc = "LTC PKHA E0 9 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke09(pub u32);
impl Ltc0Pke09 {
    #[doc = "E0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke09 {
    #[inline(always)]
    fn default() -> Ltc0Pke09 {
        Ltc0Pke09(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke09 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke09")
            .field("pkha_e0", &self.pkha_e0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke09 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke09 {{ pkha_e0: {=u32:?} }}", self.pkha_e0())
    }
}
#[doc = "LTC PKHA E1 0 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke10(pub u32);
impl Ltc0Pke10 {
    #[doc = "E1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke10 {
    #[inline(always)]
    fn default() -> Ltc0Pke10 {
        Ltc0Pke10(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke10 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke10")
            .field("pkha_e1", &self.pkha_e1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke10 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke10 {{ pkha_e1: {=u32:?} }}", self.pkha_e1())
    }
}
#[doc = "LTC PKHA E1 1 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke11(pub u32);
impl Ltc0Pke11 {
    #[doc = "E1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke11 {
    #[inline(always)]
    fn default() -> Ltc0Pke11 {
        Ltc0Pke11(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke11 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke11")
            .field("pkha_e1", &self.pkha_e1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke11 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke11 {{ pkha_e1: {=u32:?} }}", self.pkha_e1())
    }
}
#[doc = "LTC PKHA E1 10 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke110(pub u32);
impl Ltc0Pke110 {
    #[doc = "E1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke110 {
    #[inline(always)]
    fn default() -> Ltc0Pke110 {
        Ltc0Pke110(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke110 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke110")
            .field("pkha_e1", &self.pkha_e1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke110 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke110 {{ pkha_e1: {=u32:?} }}", self.pkha_e1())
    }
}
#[doc = "LTC PKHA E1 11 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke111(pub u32);
impl Ltc0Pke111 {
    #[doc = "E1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke111 {
    #[inline(always)]
    fn default() -> Ltc0Pke111 {
        Ltc0Pke111(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke111 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke111")
            .field("pkha_e1", &self.pkha_e1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke111 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke111 {{ pkha_e1: {=u32:?} }}", self.pkha_e1())
    }
}
#[doc = "LTC PKHA E1 12 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke112(pub u32);
impl Ltc0Pke112 {
    #[doc = "E1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke112 {
    #[inline(always)]
    fn default() -> Ltc0Pke112 {
        Ltc0Pke112(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke112 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke112")
            .field("pkha_e1", &self.pkha_e1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke112 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke112 {{ pkha_e1: {=u32:?} }}", self.pkha_e1())
    }
}
#[doc = "LTC PKHA E1 13 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke113(pub u32);
impl Ltc0Pke113 {
    #[doc = "E1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke113 {
    #[inline(always)]
    fn default() -> Ltc0Pke113 {
        Ltc0Pke113(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke113 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke113")
            .field("pkha_e1", &self.pkha_e1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke113 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke113 {{ pkha_e1: {=u32:?} }}", self.pkha_e1())
    }
}
#[doc = "LTC PKHA E1 14 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke114(pub u32);
impl Ltc0Pke114 {
    #[doc = "E1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke114 {
    #[inline(always)]
    fn default() -> Ltc0Pke114 {
        Ltc0Pke114(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke114 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke114")
            .field("pkha_e1", &self.pkha_e1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke114 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke114 {{ pkha_e1: {=u32:?} }}", self.pkha_e1())
    }
}
#[doc = "LTC PKHA E1 15 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke115(pub u32);
impl Ltc0Pke115 {
    #[doc = "E1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke115 {
    #[inline(always)]
    fn default() -> Ltc0Pke115 {
        Ltc0Pke115(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke115 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke115")
            .field("pkha_e1", &self.pkha_e1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke115 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke115 {{ pkha_e1: {=u32:?} }}", self.pkha_e1())
    }
}
#[doc = "LTC PKHA E1 2 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke12(pub u32);
impl Ltc0Pke12 {
    #[doc = "E1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke12 {
    #[inline(always)]
    fn default() -> Ltc0Pke12 {
        Ltc0Pke12(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke12 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke12")
            .field("pkha_e1", &self.pkha_e1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke12 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke12 {{ pkha_e1: {=u32:?} }}", self.pkha_e1())
    }
}
#[doc = "LTC PKHA E1 3 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke13(pub u32);
impl Ltc0Pke13 {
    #[doc = "E1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke13 {
    #[inline(always)]
    fn default() -> Ltc0Pke13 {
        Ltc0Pke13(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke13 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke13")
            .field("pkha_e1", &self.pkha_e1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke13 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke13 {{ pkha_e1: {=u32:?} }}", self.pkha_e1())
    }
}
#[doc = "LTC PKHA E1 4 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke14(pub u32);
impl Ltc0Pke14 {
    #[doc = "E1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke14 {
    #[inline(always)]
    fn default() -> Ltc0Pke14 {
        Ltc0Pke14(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke14 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke14")
            .field("pkha_e1", &self.pkha_e1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke14 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke14 {{ pkha_e1: {=u32:?} }}", self.pkha_e1())
    }
}
#[doc = "LTC PKHA E1 5 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke15(pub u32);
impl Ltc0Pke15 {
    #[doc = "E1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke15 {
    #[inline(always)]
    fn default() -> Ltc0Pke15 {
        Ltc0Pke15(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke15 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke15")
            .field("pkha_e1", &self.pkha_e1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke15 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke15 {{ pkha_e1: {=u32:?} }}", self.pkha_e1())
    }
}
#[doc = "LTC PKHA E1 6 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke16(pub u32);
impl Ltc0Pke16 {
    #[doc = "E1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke16 {
    #[inline(always)]
    fn default() -> Ltc0Pke16 {
        Ltc0Pke16(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke16 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke16")
            .field("pkha_e1", &self.pkha_e1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke16 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke16 {{ pkha_e1: {=u32:?} }}", self.pkha_e1())
    }
}
#[doc = "LTC PKHA E1 7 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke17(pub u32);
impl Ltc0Pke17 {
    #[doc = "E1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke17 {
    #[inline(always)]
    fn default() -> Ltc0Pke17 {
        Ltc0Pke17(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke17 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke17")
            .field("pkha_e1", &self.pkha_e1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke17 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke17 {{ pkha_e1: {=u32:?} }}", self.pkha_e1())
    }
}
#[doc = "LTC PKHA E1 8 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke18(pub u32);
impl Ltc0Pke18 {
    #[doc = "E1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke18 {
    #[inline(always)]
    fn default() -> Ltc0Pke18 {
        Ltc0Pke18(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke18 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke18")
            .field("pkha_e1", &self.pkha_e1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke18 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke18 {{ pkha_e1: {=u32:?} }}", self.pkha_e1())
    }
}
#[doc = "LTC PKHA E1 9 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke19(pub u32);
impl Ltc0Pke19 {
    #[doc = "E1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke19 {
    #[inline(always)]
    fn default() -> Ltc0Pke19 {
        Ltc0Pke19(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke19 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke19")
            .field("pkha_e1", &self.pkha_e1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke19 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke19 {{ pkha_e1: {=u32:?} }}", self.pkha_e1())
    }
}
#[doc = "LTC PKHA E2 0 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke20(pub u32);
impl Ltc0Pke20 {
    #[doc = "E2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke20 {
    #[inline(always)]
    fn default() -> Ltc0Pke20 {
        Ltc0Pke20(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke20 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke20")
            .field("pkha_e2", &self.pkha_e2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke20 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke20 {{ pkha_e2: {=u32:?} }}", self.pkha_e2())
    }
}
#[doc = "LTC PKHA E2 1 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke21(pub u32);
impl Ltc0Pke21 {
    #[doc = "E2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke21 {
    #[inline(always)]
    fn default() -> Ltc0Pke21 {
        Ltc0Pke21(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke21 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke21")
            .field("pkha_e2", &self.pkha_e2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke21 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke21 {{ pkha_e2: {=u32:?} }}", self.pkha_e2())
    }
}
#[doc = "LTC PKHA E2 10 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke210(pub u32);
impl Ltc0Pke210 {
    #[doc = "E2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke210 {
    #[inline(always)]
    fn default() -> Ltc0Pke210 {
        Ltc0Pke210(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke210 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke210")
            .field("pkha_e2", &self.pkha_e2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke210 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke210 {{ pkha_e2: {=u32:?} }}", self.pkha_e2())
    }
}
#[doc = "LTC PKHA E2 11 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke211(pub u32);
impl Ltc0Pke211 {
    #[doc = "E2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke211 {
    #[inline(always)]
    fn default() -> Ltc0Pke211 {
        Ltc0Pke211(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke211 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke211")
            .field("pkha_e2", &self.pkha_e2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke211 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke211 {{ pkha_e2: {=u32:?} }}", self.pkha_e2())
    }
}
#[doc = "LTC PKHA E2 12 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke212(pub u32);
impl Ltc0Pke212 {
    #[doc = "E2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke212 {
    #[inline(always)]
    fn default() -> Ltc0Pke212 {
        Ltc0Pke212(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke212 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke212")
            .field("pkha_e2", &self.pkha_e2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke212 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke212 {{ pkha_e2: {=u32:?} }}", self.pkha_e2())
    }
}
#[doc = "LTC PKHA E2 13 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke213(pub u32);
impl Ltc0Pke213 {
    #[doc = "E2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke213 {
    #[inline(always)]
    fn default() -> Ltc0Pke213 {
        Ltc0Pke213(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke213 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke213")
            .field("pkha_e2", &self.pkha_e2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke213 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke213 {{ pkha_e2: {=u32:?} }}", self.pkha_e2())
    }
}
#[doc = "LTC PKHA E2 14 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke214(pub u32);
impl Ltc0Pke214 {
    #[doc = "E2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke214 {
    #[inline(always)]
    fn default() -> Ltc0Pke214 {
        Ltc0Pke214(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke214 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke214")
            .field("pkha_e2", &self.pkha_e2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke214 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke214 {{ pkha_e2: {=u32:?} }}", self.pkha_e2())
    }
}
#[doc = "LTC PKHA E2 15 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke215(pub u32);
impl Ltc0Pke215 {
    #[doc = "E2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke215 {
    #[inline(always)]
    fn default() -> Ltc0Pke215 {
        Ltc0Pke215(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke215 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke215")
            .field("pkha_e2", &self.pkha_e2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke215 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke215 {{ pkha_e2: {=u32:?} }}", self.pkha_e2())
    }
}
#[doc = "LTC PKHA E2 2 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke22(pub u32);
impl Ltc0Pke22 {
    #[doc = "E2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke22 {
    #[inline(always)]
    fn default() -> Ltc0Pke22 {
        Ltc0Pke22(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke22 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke22")
            .field("pkha_e2", &self.pkha_e2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke22 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke22 {{ pkha_e2: {=u32:?} }}", self.pkha_e2())
    }
}
#[doc = "LTC PKHA E2 3 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke23(pub u32);
impl Ltc0Pke23 {
    #[doc = "E2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke23 {
    #[inline(always)]
    fn default() -> Ltc0Pke23 {
        Ltc0Pke23(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke23 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke23")
            .field("pkha_e2", &self.pkha_e2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke23 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke23 {{ pkha_e2: {=u32:?} }}", self.pkha_e2())
    }
}
#[doc = "LTC PKHA E2 4 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke24(pub u32);
impl Ltc0Pke24 {
    #[doc = "E2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke24 {
    #[inline(always)]
    fn default() -> Ltc0Pke24 {
        Ltc0Pke24(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke24 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke24")
            .field("pkha_e2", &self.pkha_e2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke24 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke24 {{ pkha_e2: {=u32:?} }}", self.pkha_e2())
    }
}
#[doc = "LTC PKHA E2 5 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke25(pub u32);
impl Ltc0Pke25 {
    #[doc = "E2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke25 {
    #[inline(always)]
    fn default() -> Ltc0Pke25 {
        Ltc0Pke25(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke25 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke25")
            .field("pkha_e2", &self.pkha_e2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke25 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke25 {{ pkha_e2: {=u32:?} }}", self.pkha_e2())
    }
}
#[doc = "LTC PKHA E2 6 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke26(pub u32);
impl Ltc0Pke26 {
    #[doc = "E2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke26 {
    #[inline(always)]
    fn default() -> Ltc0Pke26 {
        Ltc0Pke26(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke26 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke26")
            .field("pkha_e2", &self.pkha_e2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke26 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke26 {{ pkha_e2: {=u32:?} }}", self.pkha_e2())
    }
}
#[doc = "LTC PKHA E2 7 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke27(pub u32);
impl Ltc0Pke27 {
    #[doc = "E2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke27 {
    #[inline(always)]
    fn default() -> Ltc0Pke27 {
        Ltc0Pke27(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke27 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke27")
            .field("pkha_e2", &self.pkha_e2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke27 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke27 {{ pkha_e2: {=u32:?} }}", self.pkha_e2())
    }
}
#[doc = "LTC PKHA E2 8 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke28(pub u32);
impl Ltc0Pke28 {
    #[doc = "E2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke28 {
    #[inline(always)]
    fn default() -> Ltc0Pke28 {
        Ltc0Pke28(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke28 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke28")
            .field("pkha_e2", &self.pkha_e2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke28 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke28 {{ pkha_e2: {=u32:?} }}", self.pkha_e2())
    }
}
#[doc = "LTC PKHA E2 9 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke29(pub u32);
impl Ltc0Pke29 {
    #[doc = "E2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke29 {
    #[inline(always)]
    fn default() -> Ltc0Pke29 {
        Ltc0Pke29(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke29 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke29")
            .field("pkha_e2", &self.pkha_e2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke29 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke29 {{ pkha_e2: {=u32:?} }}", self.pkha_e2())
    }
}
#[doc = "LTC PKHA E3 0 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke30(pub u32);
impl Ltc0Pke30 {
    #[doc = "E3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke30 {
    #[inline(always)]
    fn default() -> Ltc0Pke30 {
        Ltc0Pke30(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke30 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke30")
            .field("pkha_e3", &self.pkha_e3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke30 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke30 {{ pkha_e3: {=u32:?} }}", self.pkha_e3())
    }
}
#[doc = "LTC PKHA E3 1 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke31(pub u32);
impl Ltc0Pke31 {
    #[doc = "E3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke31 {
    #[inline(always)]
    fn default() -> Ltc0Pke31 {
        Ltc0Pke31(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke31 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke31")
            .field("pkha_e3", &self.pkha_e3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke31 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke31 {{ pkha_e3: {=u32:?} }}", self.pkha_e3())
    }
}
#[doc = "LTC PKHA E3 10 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke310(pub u32);
impl Ltc0Pke310 {
    #[doc = "E3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke310 {
    #[inline(always)]
    fn default() -> Ltc0Pke310 {
        Ltc0Pke310(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke310 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke310")
            .field("pkha_e3", &self.pkha_e3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke310 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke310 {{ pkha_e3: {=u32:?} }}", self.pkha_e3())
    }
}
#[doc = "LTC PKHA E3 11 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke311(pub u32);
impl Ltc0Pke311 {
    #[doc = "E3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke311 {
    #[inline(always)]
    fn default() -> Ltc0Pke311 {
        Ltc0Pke311(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke311 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke311")
            .field("pkha_e3", &self.pkha_e3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke311 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke311 {{ pkha_e3: {=u32:?} }}", self.pkha_e3())
    }
}
#[doc = "LTC PKHA E3 12 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke312(pub u32);
impl Ltc0Pke312 {
    #[doc = "E3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke312 {
    #[inline(always)]
    fn default() -> Ltc0Pke312 {
        Ltc0Pke312(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke312 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke312")
            .field("pkha_e3", &self.pkha_e3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke312 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke312 {{ pkha_e3: {=u32:?} }}", self.pkha_e3())
    }
}
#[doc = "LTC PKHA E3 13 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke313(pub u32);
impl Ltc0Pke313 {
    #[doc = "E3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke313 {
    #[inline(always)]
    fn default() -> Ltc0Pke313 {
        Ltc0Pke313(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke313 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke313")
            .field("pkha_e3", &self.pkha_e3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke313 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke313 {{ pkha_e3: {=u32:?} }}", self.pkha_e3())
    }
}
#[doc = "LTC PKHA E3 14 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke314(pub u32);
impl Ltc0Pke314 {
    #[doc = "E3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke314 {
    #[inline(always)]
    fn default() -> Ltc0Pke314 {
        Ltc0Pke314(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke314 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke314")
            .field("pkha_e3", &self.pkha_e3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke314 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke314 {{ pkha_e3: {=u32:?} }}", self.pkha_e3())
    }
}
#[doc = "LTC PKHA E3 15 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke315(pub u32);
impl Ltc0Pke315 {
    #[doc = "E3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke315 {
    #[inline(always)]
    fn default() -> Ltc0Pke315 {
        Ltc0Pke315(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke315 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke315")
            .field("pkha_e3", &self.pkha_e3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke315 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke315 {{ pkha_e3: {=u32:?} }}", self.pkha_e3())
    }
}
#[doc = "LTC PKHA E3 2 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke32(pub u32);
impl Ltc0Pke32 {
    #[doc = "E3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke32 {
    #[inline(always)]
    fn default() -> Ltc0Pke32 {
        Ltc0Pke32(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke32 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke32")
            .field("pkha_e3", &self.pkha_e3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke32 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke32 {{ pkha_e3: {=u32:?} }}", self.pkha_e3())
    }
}
#[doc = "LTC PKHA E3 3 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke33(pub u32);
impl Ltc0Pke33 {
    #[doc = "E3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke33 {
    #[inline(always)]
    fn default() -> Ltc0Pke33 {
        Ltc0Pke33(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke33 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke33")
            .field("pkha_e3", &self.pkha_e3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke33 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke33 {{ pkha_e3: {=u32:?} }}", self.pkha_e3())
    }
}
#[doc = "LTC PKHA E3 4 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke34(pub u32);
impl Ltc0Pke34 {
    #[doc = "E3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke34 {
    #[inline(always)]
    fn default() -> Ltc0Pke34 {
        Ltc0Pke34(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke34 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke34")
            .field("pkha_e3", &self.pkha_e3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke34 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke34 {{ pkha_e3: {=u32:?} }}", self.pkha_e3())
    }
}
#[doc = "LTC PKHA E3 5 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke35(pub u32);
impl Ltc0Pke35 {
    #[doc = "E3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke35 {
    #[inline(always)]
    fn default() -> Ltc0Pke35 {
        Ltc0Pke35(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke35 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke35")
            .field("pkha_e3", &self.pkha_e3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke35 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke35 {{ pkha_e3: {=u32:?} }}", self.pkha_e3())
    }
}
#[doc = "LTC PKHA E3 6 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke36(pub u32);
impl Ltc0Pke36 {
    #[doc = "E3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke36 {
    #[inline(always)]
    fn default() -> Ltc0Pke36 {
        Ltc0Pke36(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke36 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke36")
            .field("pkha_e3", &self.pkha_e3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke36 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke36 {{ pkha_e3: {=u32:?} }}", self.pkha_e3())
    }
}
#[doc = "LTC PKHA E3 7 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke37(pub u32);
impl Ltc0Pke37 {
    #[doc = "E3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke37 {
    #[inline(always)]
    fn default() -> Ltc0Pke37 {
        Ltc0Pke37(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke37 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke37")
            .field("pkha_e3", &self.pkha_e3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke37 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke37 {{ pkha_e3: {=u32:?} }}", self.pkha_e3())
    }
}
#[doc = "LTC PKHA E3 8 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke38(pub u32);
impl Ltc0Pke38 {
    #[doc = "E3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke38 {
    #[inline(always)]
    fn default() -> Ltc0Pke38 {
        Ltc0Pke38(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke38 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke38")
            .field("pkha_e3", &self.pkha_e3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke38 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke38 {{ pkha_e3: {=u32:?} }}", self.pkha_e3())
    }
}
#[doc = "LTC PKHA E3 9 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pke39(pub u32);
impl Ltc0Pke39 {
    #[doc = "E3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_e3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "E3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_e3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pke39 {
    #[inline(always)]
    fn default() -> Ltc0Pke39 {
        Ltc0Pke39(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pke39 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pke39")
            .field("pkha_e3", &self.pkha_e3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pke39 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pke39 {{ pkha_e3: {=u32:?} }}", self.pkha_e3())
    }
}
#[doc = "LTC PKHA E Size Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkesz(pub u32);
impl Ltc0Pkesz {
    #[doc = "PKHA E Size. This is the size of the numeric value, in bytes, contained within the PKHA E Register."]
    #[must_use]
    #[inline(always)]
    pub const fn pkesz(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x01ff;
        val as u16
    }
    #[doc = "PKHA E Size. This is the size of the numeric value, in bytes, contained within the PKHA E Register."]
    #[inline(always)]
    pub const fn set_pkesz(&mut self, val: u16) {
        self.0 = (self.0 & !(0x01ff << 0usize)) | (((val as u32) & 0x01ff) << 0usize);
    }
}
impl Default for Ltc0Pkesz {
    #[inline(always)]
    fn default() -> Ltc0Pkesz {
        Ltc0Pkesz(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkesz {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkesz")
            .field("pkesz", &self.pkesz())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkesz {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkesz {{ pkesz: {=u16:?} }}", self.pkesz())
    }
}
#[doc = "LTC PKHA N0 0 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn00(pub u32);
impl Ltc0Pkn00 {
    #[doc = "N0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn00 {
    #[inline(always)]
    fn default() -> Ltc0Pkn00 {
        Ltc0Pkn00(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn00 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn00")
            .field("pkha_n0", &self.pkha_n0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn00 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn00 {{ pkha_n0: {=u32:?} }}", self.pkha_n0())
    }
}
#[doc = "LTC PKHA N0 1 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn01(pub u32);
impl Ltc0Pkn01 {
    #[doc = "N0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn01 {
    #[inline(always)]
    fn default() -> Ltc0Pkn01 {
        Ltc0Pkn01(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn01 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn01")
            .field("pkha_n0", &self.pkha_n0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn01 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn01 {{ pkha_n0: {=u32:?} }}", self.pkha_n0())
    }
}
#[doc = "LTC PKHA N0 10 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn010(pub u32);
impl Ltc0Pkn010 {
    #[doc = "N0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn010 {
    #[inline(always)]
    fn default() -> Ltc0Pkn010 {
        Ltc0Pkn010(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn010 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn010")
            .field("pkha_n0", &self.pkha_n0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn010 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn010 {{ pkha_n0: {=u32:?} }}", self.pkha_n0())
    }
}
#[doc = "LTC PKHA N0 11 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn011(pub u32);
impl Ltc0Pkn011 {
    #[doc = "N0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn011 {
    #[inline(always)]
    fn default() -> Ltc0Pkn011 {
        Ltc0Pkn011(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn011 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn011")
            .field("pkha_n0", &self.pkha_n0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn011 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn011 {{ pkha_n0: {=u32:?} }}", self.pkha_n0())
    }
}
#[doc = "LTC PKHA N0 12 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn012(pub u32);
impl Ltc0Pkn012 {
    #[doc = "N0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn012 {
    #[inline(always)]
    fn default() -> Ltc0Pkn012 {
        Ltc0Pkn012(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn012 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn012")
            .field("pkha_n0", &self.pkha_n0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn012 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn012 {{ pkha_n0: {=u32:?} }}", self.pkha_n0())
    }
}
#[doc = "LTC PKHA N0 13 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn013(pub u32);
impl Ltc0Pkn013 {
    #[doc = "N0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn013 {
    #[inline(always)]
    fn default() -> Ltc0Pkn013 {
        Ltc0Pkn013(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn013 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn013")
            .field("pkha_n0", &self.pkha_n0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn013 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn013 {{ pkha_n0: {=u32:?} }}", self.pkha_n0())
    }
}
#[doc = "LTC PKHA N0 14 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn014(pub u32);
impl Ltc0Pkn014 {
    #[doc = "N0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn014 {
    #[inline(always)]
    fn default() -> Ltc0Pkn014 {
        Ltc0Pkn014(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn014 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn014")
            .field("pkha_n0", &self.pkha_n0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn014 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn014 {{ pkha_n0: {=u32:?} }}", self.pkha_n0())
    }
}
#[doc = "LTC PKHA N0 15 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn015(pub u32);
impl Ltc0Pkn015 {
    #[doc = "N0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn015 {
    #[inline(always)]
    fn default() -> Ltc0Pkn015 {
        Ltc0Pkn015(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn015 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn015")
            .field("pkha_n0", &self.pkha_n0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn015 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn015 {{ pkha_n0: {=u32:?} }}", self.pkha_n0())
    }
}
#[doc = "LTC PKHA N0 2 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn02(pub u32);
impl Ltc0Pkn02 {
    #[doc = "N0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn02 {
    #[inline(always)]
    fn default() -> Ltc0Pkn02 {
        Ltc0Pkn02(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn02 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn02")
            .field("pkha_n0", &self.pkha_n0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn02 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn02 {{ pkha_n0: {=u32:?} }}", self.pkha_n0())
    }
}
#[doc = "LTC PKHA N0 3 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn03(pub u32);
impl Ltc0Pkn03 {
    #[doc = "N0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn03 {
    #[inline(always)]
    fn default() -> Ltc0Pkn03 {
        Ltc0Pkn03(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn03 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn03")
            .field("pkha_n0", &self.pkha_n0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn03 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn03 {{ pkha_n0: {=u32:?} }}", self.pkha_n0())
    }
}
#[doc = "LTC PKHA N0 4 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn04(pub u32);
impl Ltc0Pkn04 {
    #[doc = "N0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn04 {
    #[inline(always)]
    fn default() -> Ltc0Pkn04 {
        Ltc0Pkn04(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn04 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn04")
            .field("pkha_n0", &self.pkha_n0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn04 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn04 {{ pkha_n0: {=u32:?} }}", self.pkha_n0())
    }
}
#[doc = "LTC PKHA N0 5 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn05(pub u32);
impl Ltc0Pkn05 {
    #[doc = "N0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn05 {
    #[inline(always)]
    fn default() -> Ltc0Pkn05 {
        Ltc0Pkn05(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn05 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn05")
            .field("pkha_n0", &self.pkha_n0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn05 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn05 {{ pkha_n0: {=u32:?} }}", self.pkha_n0())
    }
}
#[doc = "LTC PKHA N0 6 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn06(pub u32);
impl Ltc0Pkn06 {
    #[doc = "N0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn06 {
    #[inline(always)]
    fn default() -> Ltc0Pkn06 {
        Ltc0Pkn06(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn06 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn06")
            .field("pkha_n0", &self.pkha_n0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn06 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn06 {{ pkha_n0: {=u32:?} }}", self.pkha_n0())
    }
}
#[doc = "LTC PKHA N0 7 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn07(pub u32);
impl Ltc0Pkn07 {
    #[doc = "N0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn07 {
    #[inline(always)]
    fn default() -> Ltc0Pkn07 {
        Ltc0Pkn07(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn07 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn07")
            .field("pkha_n0", &self.pkha_n0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn07 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn07 {{ pkha_n0: {=u32:?} }}", self.pkha_n0())
    }
}
#[doc = "LTC PKHA N0 8 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn08(pub u32);
impl Ltc0Pkn08 {
    #[doc = "N0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn08 {
    #[inline(always)]
    fn default() -> Ltc0Pkn08 {
        Ltc0Pkn08(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn08 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn08")
            .field("pkha_n0", &self.pkha_n0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn08 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn08 {{ pkha_n0: {=u32:?} }}", self.pkha_n0())
    }
}
#[doc = "LTC PKHA N0 9 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn09(pub u32);
impl Ltc0Pkn09 {
    #[doc = "N0 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n0(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N0 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n0(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn09 {
    #[inline(always)]
    fn default() -> Ltc0Pkn09 {
        Ltc0Pkn09(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn09 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn09")
            .field("pkha_n0", &self.pkha_n0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn09 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn09 {{ pkha_n0: {=u32:?} }}", self.pkha_n0())
    }
}
#[doc = "LTC PKHA N1 0 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn10(pub u32);
impl Ltc0Pkn10 {
    #[doc = "N1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn10 {
    #[inline(always)]
    fn default() -> Ltc0Pkn10 {
        Ltc0Pkn10(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn10 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn10")
            .field("pkha_n1", &self.pkha_n1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn10 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn10 {{ pkha_n1: {=u32:?} }}", self.pkha_n1())
    }
}
#[doc = "LTC PKHA N1 1 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn11(pub u32);
impl Ltc0Pkn11 {
    #[doc = "N1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn11 {
    #[inline(always)]
    fn default() -> Ltc0Pkn11 {
        Ltc0Pkn11(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn11 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn11")
            .field("pkha_n1", &self.pkha_n1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn11 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn11 {{ pkha_n1: {=u32:?} }}", self.pkha_n1())
    }
}
#[doc = "LTC PKHA N1 10 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn110(pub u32);
impl Ltc0Pkn110 {
    #[doc = "N1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn110 {
    #[inline(always)]
    fn default() -> Ltc0Pkn110 {
        Ltc0Pkn110(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn110 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn110")
            .field("pkha_n1", &self.pkha_n1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn110 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn110 {{ pkha_n1: {=u32:?} }}", self.pkha_n1())
    }
}
#[doc = "LTC PKHA N1 11 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn111(pub u32);
impl Ltc0Pkn111 {
    #[doc = "N1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn111 {
    #[inline(always)]
    fn default() -> Ltc0Pkn111 {
        Ltc0Pkn111(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn111 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn111")
            .field("pkha_n1", &self.pkha_n1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn111 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn111 {{ pkha_n1: {=u32:?} }}", self.pkha_n1())
    }
}
#[doc = "LTC PKHA N1 12 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn112(pub u32);
impl Ltc0Pkn112 {
    #[doc = "N1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn112 {
    #[inline(always)]
    fn default() -> Ltc0Pkn112 {
        Ltc0Pkn112(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn112 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn112")
            .field("pkha_n1", &self.pkha_n1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn112 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn112 {{ pkha_n1: {=u32:?} }}", self.pkha_n1())
    }
}
#[doc = "LTC PKHA N1 13 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn113(pub u32);
impl Ltc0Pkn113 {
    #[doc = "N1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn113 {
    #[inline(always)]
    fn default() -> Ltc0Pkn113 {
        Ltc0Pkn113(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn113 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn113")
            .field("pkha_n1", &self.pkha_n1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn113 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn113 {{ pkha_n1: {=u32:?} }}", self.pkha_n1())
    }
}
#[doc = "LTC PKHA N1 14 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn114(pub u32);
impl Ltc0Pkn114 {
    #[doc = "N1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn114 {
    #[inline(always)]
    fn default() -> Ltc0Pkn114 {
        Ltc0Pkn114(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn114 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn114")
            .field("pkha_n1", &self.pkha_n1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn114 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn114 {{ pkha_n1: {=u32:?} }}", self.pkha_n1())
    }
}
#[doc = "LTC PKHA N1 15 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn115(pub u32);
impl Ltc0Pkn115 {
    #[doc = "N1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn115 {
    #[inline(always)]
    fn default() -> Ltc0Pkn115 {
        Ltc0Pkn115(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn115 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn115")
            .field("pkha_n1", &self.pkha_n1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn115 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn115 {{ pkha_n1: {=u32:?} }}", self.pkha_n1())
    }
}
#[doc = "LTC PKHA N1 2 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn12(pub u32);
impl Ltc0Pkn12 {
    #[doc = "N1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn12 {
    #[inline(always)]
    fn default() -> Ltc0Pkn12 {
        Ltc0Pkn12(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn12 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn12")
            .field("pkha_n1", &self.pkha_n1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn12 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn12 {{ pkha_n1: {=u32:?} }}", self.pkha_n1())
    }
}
#[doc = "LTC PKHA N1 3 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn13(pub u32);
impl Ltc0Pkn13 {
    #[doc = "N1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn13 {
    #[inline(always)]
    fn default() -> Ltc0Pkn13 {
        Ltc0Pkn13(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn13 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn13")
            .field("pkha_n1", &self.pkha_n1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn13 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn13 {{ pkha_n1: {=u32:?} }}", self.pkha_n1())
    }
}
#[doc = "LTC PKHA N1 4 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn14(pub u32);
impl Ltc0Pkn14 {
    #[doc = "N1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn14 {
    #[inline(always)]
    fn default() -> Ltc0Pkn14 {
        Ltc0Pkn14(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn14 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn14")
            .field("pkha_n1", &self.pkha_n1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn14 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn14 {{ pkha_n1: {=u32:?} }}", self.pkha_n1())
    }
}
#[doc = "LTC PKHA N1 5 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn15(pub u32);
impl Ltc0Pkn15 {
    #[doc = "N1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn15 {
    #[inline(always)]
    fn default() -> Ltc0Pkn15 {
        Ltc0Pkn15(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn15 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn15")
            .field("pkha_n1", &self.pkha_n1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn15 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn15 {{ pkha_n1: {=u32:?} }}", self.pkha_n1())
    }
}
#[doc = "LTC PKHA N1 6 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn16(pub u32);
impl Ltc0Pkn16 {
    #[doc = "N1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn16 {
    #[inline(always)]
    fn default() -> Ltc0Pkn16 {
        Ltc0Pkn16(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn16 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn16")
            .field("pkha_n1", &self.pkha_n1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn16 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn16 {{ pkha_n1: {=u32:?} }}", self.pkha_n1())
    }
}
#[doc = "LTC PKHA N1 7 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn17(pub u32);
impl Ltc0Pkn17 {
    #[doc = "N1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn17 {
    #[inline(always)]
    fn default() -> Ltc0Pkn17 {
        Ltc0Pkn17(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn17 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn17")
            .field("pkha_n1", &self.pkha_n1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn17 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn17 {{ pkha_n1: {=u32:?} }}", self.pkha_n1())
    }
}
#[doc = "LTC PKHA N1 8 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn18(pub u32);
impl Ltc0Pkn18 {
    #[doc = "N1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn18 {
    #[inline(always)]
    fn default() -> Ltc0Pkn18 {
        Ltc0Pkn18(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn18 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn18")
            .field("pkha_n1", &self.pkha_n1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn18 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn18 {{ pkha_n1: {=u32:?} }}", self.pkha_n1())
    }
}
#[doc = "LTC PKHA N1 9 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn19(pub u32);
impl Ltc0Pkn19 {
    #[doc = "N1 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n1(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N1 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n1(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn19 {
    #[inline(always)]
    fn default() -> Ltc0Pkn19 {
        Ltc0Pkn19(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn19 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn19")
            .field("pkha_n1", &self.pkha_n1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn19 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn19 {{ pkha_n1: {=u32:?} }}", self.pkha_n1())
    }
}
#[doc = "LTC PKHA N2 0 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn20(pub u32);
impl Ltc0Pkn20 {
    #[doc = "N2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn20 {
    #[inline(always)]
    fn default() -> Ltc0Pkn20 {
        Ltc0Pkn20(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn20 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn20")
            .field("pkha_n2", &self.pkha_n2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn20 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn20 {{ pkha_n2: {=u32:?} }}", self.pkha_n2())
    }
}
#[doc = "LTC PKHA N2 1 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn21(pub u32);
impl Ltc0Pkn21 {
    #[doc = "N2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn21 {
    #[inline(always)]
    fn default() -> Ltc0Pkn21 {
        Ltc0Pkn21(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn21 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn21")
            .field("pkha_n2", &self.pkha_n2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn21 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn21 {{ pkha_n2: {=u32:?} }}", self.pkha_n2())
    }
}
#[doc = "LTC PKHA N2 10 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn210(pub u32);
impl Ltc0Pkn210 {
    #[doc = "N2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn210 {
    #[inline(always)]
    fn default() -> Ltc0Pkn210 {
        Ltc0Pkn210(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn210 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn210")
            .field("pkha_n2", &self.pkha_n2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn210 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn210 {{ pkha_n2: {=u32:?} }}", self.pkha_n2())
    }
}
#[doc = "LTC PKHA N2 11 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn211(pub u32);
impl Ltc0Pkn211 {
    #[doc = "N2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn211 {
    #[inline(always)]
    fn default() -> Ltc0Pkn211 {
        Ltc0Pkn211(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn211 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn211")
            .field("pkha_n2", &self.pkha_n2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn211 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn211 {{ pkha_n2: {=u32:?} }}", self.pkha_n2())
    }
}
#[doc = "LTC PKHA N2 12 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn212(pub u32);
impl Ltc0Pkn212 {
    #[doc = "N2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn212 {
    #[inline(always)]
    fn default() -> Ltc0Pkn212 {
        Ltc0Pkn212(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn212 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn212")
            .field("pkha_n2", &self.pkha_n2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn212 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn212 {{ pkha_n2: {=u32:?} }}", self.pkha_n2())
    }
}
#[doc = "LTC PKHA N2 13 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn213(pub u32);
impl Ltc0Pkn213 {
    #[doc = "N2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn213 {
    #[inline(always)]
    fn default() -> Ltc0Pkn213 {
        Ltc0Pkn213(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn213 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn213")
            .field("pkha_n2", &self.pkha_n2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn213 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn213 {{ pkha_n2: {=u32:?} }}", self.pkha_n2())
    }
}
#[doc = "LTC PKHA N2 14 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn214(pub u32);
impl Ltc0Pkn214 {
    #[doc = "N2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn214 {
    #[inline(always)]
    fn default() -> Ltc0Pkn214 {
        Ltc0Pkn214(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn214 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn214")
            .field("pkha_n2", &self.pkha_n2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn214 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn214 {{ pkha_n2: {=u32:?} }}", self.pkha_n2())
    }
}
#[doc = "LTC PKHA N2 15 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn215(pub u32);
impl Ltc0Pkn215 {
    #[doc = "N2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn215 {
    #[inline(always)]
    fn default() -> Ltc0Pkn215 {
        Ltc0Pkn215(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn215 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn215")
            .field("pkha_n2", &self.pkha_n2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn215 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn215 {{ pkha_n2: {=u32:?} }}", self.pkha_n2())
    }
}
#[doc = "LTC PKHA N2 2 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn22(pub u32);
impl Ltc0Pkn22 {
    #[doc = "N2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn22 {
    #[inline(always)]
    fn default() -> Ltc0Pkn22 {
        Ltc0Pkn22(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn22 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn22")
            .field("pkha_n2", &self.pkha_n2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn22 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn22 {{ pkha_n2: {=u32:?} }}", self.pkha_n2())
    }
}
#[doc = "LTC PKHA N2 3 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn23(pub u32);
impl Ltc0Pkn23 {
    #[doc = "N2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn23 {
    #[inline(always)]
    fn default() -> Ltc0Pkn23 {
        Ltc0Pkn23(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn23 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn23")
            .field("pkha_n2", &self.pkha_n2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn23 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn23 {{ pkha_n2: {=u32:?} }}", self.pkha_n2())
    }
}
#[doc = "LTC PKHA N2 4 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn24(pub u32);
impl Ltc0Pkn24 {
    #[doc = "N2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn24 {
    #[inline(always)]
    fn default() -> Ltc0Pkn24 {
        Ltc0Pkn24(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn24 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn24")
            .field("pkha_n2", &self.pkha_n2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn24 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn24 {{ pkha_n2: {=u32:?} }}", self.pkha_n2())
    }
}
#[doc = "LTC PKHA N2 5 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn25(pub u32);
impl Ltc0Pkn25 {
    #[doc = "N2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn25 {
    #[inline(always)]
    fn default() -> Ltc0Pkn25 {
        Ltc0Pkn25(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn25 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn25")
            .field("pkha_n2", &self.pkha_n2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn25 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn25 {{ pkha_n2: {=u32:?} }}", self.pkha_n2())
    }
}
#[doc = "LTC PKHA N2 6 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn26(pub u32);
impl Ltc0Pkn26 {
    #[doc = "N2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn26 {
    #[inline(always)]
    fn default() -> Ltc0Pkn26 {
        Ltc0Pkn26(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn26 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn26")
            .field("pkha_n2", &self.pkha_n2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn26 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn26 {{ pkha_n2: {=u32:?} }}", self.pkha_n2())
    }
}
#[doc = "LTC PKHA N2 7 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn27(pub u32);
impl Ltc0Pkn27 {
    #[doc = "N2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn27 {
    #[inline(always)]
    fn default() -> Ltc0Pkn27 {
        Ltc0Pkn27(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn27 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn27")
            .field("pkha_n2", &self.pkha_n2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn27 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn27 {{ pkha_n2: {=u32:?} }}", self.pkha_n2())
    }
}
#[doc = "LTC PKHA N2 8 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn28(pub u32);
impl Ltc0Pkn28 {
    #[doc = "N2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn28 {
    #[inline(always)]
    fn default() -> Ltc0Pkn28 {
        Ltc0Pkn28(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn28 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn28")
            .field("pkha_n2", &self.pkha_n2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn28 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn28 {{ pkha_n2: {=u32:?} }}", self.pkha_n2())
    }
}
#[doc = "LTC PKHA N2 9 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn29(pub u32);
impl Ltc0Pkn29 {
    #[doc = "N2 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n2(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N2 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n2(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn29 {
    #[inline(always)]
    fn default() -> Ltc0Pkn29 {
        Ltc0Pkn29(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn29 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn29")
            .field("pkha_n2", &self.pkha_n2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn29 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn29 {{ pkha_n2: {=u32:?} }}", self.pkha_n2())
    }
}
#[doc = "LTC PKHA N3 0 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn30(pub u32);
impl Ltc0Pkn30 {
    #[doc = "N3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn30 {
    #[inline(always)]
    fn default() -> Ltc0Pkn30 {
        Ltc0Pkn30(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn30 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn30")
            .field("pkha_n3", &self.pkha_n3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn30 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn30 {{ pkha_n3: {=u32:?} }}", self.pkha_n3())
    }
}
#[doc = "LTC PKHA N3 1 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn31(pub u32);
impl Ltc0Pkn31 {
    #[doc = "N3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn31 {
    #[inline(always)]
    fn default() -> Ltc0Pkn31 {
        Ltc0Pkn31(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn31 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn31")
            .field("pkha_n3", &self.pkha_n3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn31 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn31 {{ pkha_n3: {=u32:?} }}", self.pkha_n3())
    }
}
#[doc = "LTC PKHA N3 10 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn310(pub u32);
impl Ltc0Pkn310 {
    #[doc = "N3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn310 {
    #[inline(always)]
    fn default() -> Ltc0Pkn310 {
        Ltc0Pkn310(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn310 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn310")
            .field("pkha_n3", &self.pkha_n3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn310 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn310 {{ pkha_n3: {=u32:?} }}", self.pkha_n3())
    }
}
#[doc = "LTC PKHA N3 11 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn311(pub u32);
impl Ltc0Pkn311 {
    #[doc = "N3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn311 {
    #[inline(always)]
    fn default() -> Ltc0Pkn311 {
        Ltc0Pkn311(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn311 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn311")
            .field("pkha_n3", &self.pkha_n3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn311 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn311 {{ pkha_n3: {=u32:?} }}", self.pkha_n3())
    }
}
#[doc = "LTC PKHA N3 12 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn312(pub u32);
impl Ltc0Pkn312 {
    #[doc = "N3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn312 {
    #[inline(always)]
    fn default() -> Ltc0Pkn312 {
        Ltc0Pkn312(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn312 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn312")
            .field("pkha_n3", &self.pkha_n3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn312 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn312 {{ pkha_n3: {=u32:?} }}", self.pkha_n3())
    }
}
#[doc = "LTC PKHA N3 13 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn313(pub u32);
impl Ltc0Pkn313 {
    #[doc = "N3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn313 {
    #[inline(always)]
    fn default() -> Ltc0Pkn313 {
        Ltc0Pkn313(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn313 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn313")
            .field("pkha_n3", &self.pkha_n3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn313 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn313 {{ pkha_n3: {=u32:?} }}", self.pkha_n3())
    }
}
#[doc = "LTC PKHA N3 14 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn314(pub u32);
impl Ltc0Pkn314 {
    #[doc = "N3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn314 {
    #[inline(always)]
    fn default() -> Ltc0Pkn314 {
        Ltc0Pkn314(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn314 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn314")
            .field("pkha_n3", &self.pkha_n3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn314 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn314 {{ pkha_n3: {=u32:?} }}", self.pkha_n3())
    }
}
#[doc = "LTC PKHA N3 15 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn315(pub u32);
impl Ltc0Pkn315 {
    #[doc = "N3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn315 {
    #[inline(always)]
    fn default() -> Ltc0Pkn315 {
        Ltc0Pkn315(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn315 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn315")
            .field("pkha_n3", &self.pkha_n3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn315 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn315 {{ pkha_n3: {=u32:?} }}", self.pkha_n3())
    }
}
#[doc = "LTC PKHA N3 2 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn32(pub u32);
impl Ltc0Pkn32 {
    #[doc = "N3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn32 {
    #[inline(always)]
    fn default() -> Ltc0Pkn32 {
        Ltc0Pkn32(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn32 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn32")
            .field("pkha_n3", &self.pkha_n3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn32 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn32 {{ pkha_n3: {=u32:?} }}", self.pkha_n3())
    }
}
#[doc = "LTC PKHA N3 3 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn33(pub u32);
impl Ltc0Pkn33 {
    #[doc = "N3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn33 {
    #[inline(always)]
    fn default() -> Ltc0Pkn33 {
        Ltc0Pkn33(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn33 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn33")
            .field("pkha_n3", &self.pkha_n3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn33 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn33 {{ pkha_n3: {=u32:?} }}", self.pkha_n3())
    }
}
#[doc = "LTC PKHA N3 4 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn34(pub u32);
impl Ltc0Pkn34 {
    #[doc = "N3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn34 {
    #[inline(always)]
    fn default() -> Ltc0Pkn34 {
        Ltc0Pkn34(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn34 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn34")
            .field("pkha_n3", &self.pkha_n3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn34 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn34 {{ pkha_n3: {=u32:?} }}", self.pkha_n3())
    }
}
#[doc = "LTC PKHA N3 5 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn35(pub u32);
impl Ltc0Pkn35 {
    #[doc = "N3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn35 {
    #[inline(always)]
    fn default() -> Ltc0Pkn35 {
        Ltc0Pkn35(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn35 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn35")
            .field("pkha_n3", &self.pkha_n3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn35 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn35 {{ pkha_n3: {=u32:?} }}", self.pkha_n3())
    }
}
#[doc = "LTC PKHA N3 6 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn36(pub u32);
impl Ltc0Pkn36 {
    #[doc = "N3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn36 {
    #[inline(always)]
    fn default() -> Ltc0Pkn36 {
        Ltc0Pkn36(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn36 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn36")
            .field("pkha_n3", &self.pkha_n3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn36 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn36 {{ pkha_n3: {=u32:?} }}", self.pkha_n3())
    }
}
#[doc = "LTC PKHA N3 7 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn37(pub u32);
impl Ltc0Pkn37 {
    #[doc = "N3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn37 {
    #[inline(always)]
    fn default() -> Ltc0Pkn37 {
        Ltc0Pkn37(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn37 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn37")
            .field("pkha_n3", &self.pkha_n3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn37 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn37 {{ pkha_n3: {=u32:?} }}", self.pkha_n3())
    }
}
#[doc = "LTC PKHA N3 8 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn38(pub u32);
impl Ltc0Pkn38 {
    #[doc = "N3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn38 {
    #[inline(always)]
    fn default() -> Ltc0Pkn38 {
        Ltc0Pkn38(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn38 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn38")
            .field("pkha_n3", &self.pkha_n3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn38 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn38 {{ pkha_n3: {=u32:?} }}", self.pkha_n3())
    }
}
#[doc = "LTC PKHA N3 9 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pkn39(pub u32);
impl Ltc0Pkn39 {
    #[doc = "N3 VALUE."]
    #[must_use]
    #[inline(always)]
    pub const fn pkha_n3(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "N3 VALUE."]
    #[inline(always)]
    pub const fn set_pkha_n3(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Ltc0Pkn39 {
    #[inline(always)]
    fn default() -> Ltc0Pkn39 {
        Ltc0Pkn39(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pkn39 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pkn39")
            .field("pkha_n3", &self.pkha_n3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pkn39 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pkn39 {{ pkha_n3: {=u32:?} }}", self.pkha_n3())
    }
}
#[doc = "LTC PKHA N Size Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Pknsz(pub u32);
impl Ltc0Pknsz {
    #[doc = "PKHA N Size. This is the size of the numeric value, in bytes, contained within the PKHA N Register."]
    #[must_use]
    #[inline(always)]
    pub const fn pknsz(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x01ff;
        val as u16
    }
    #[doc = "PKHA N Size. This is the size of the numeric value, in bytes, contained within the PKHA N Register."]
    #[inline(always)]
    pub const fn set_pknsz(&mut self, val: u16) {
        self.0 = (self.0 & !(0x01ff << 0usize)) | (((val as u32) & 0x01ff) << 0usize);
    }
}
impl Default for Ltc0Pknsz {
    #[inline(always)]
    fn default() -> Ltc0Pknsz {
        Ltc0Pknsz(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Pknsz {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Pknsz")
            .field("pknsz", &self.pknsz())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Pknsz {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ltc0Pknsz {{ pknsz: {=u16:?} }}", self.pknsz())
    }
}
#[doc = "LTC Status Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Sta(pub u32);
impl Ltc0Sta {
    #[doc = "AESA Busy."]
    #[must_use]
    #[inline(always)]
    pub const fn ab(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "AESA Busy."]
    #[inline(always)]
    pub const fn set_ab(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "DESA Busy."]
    #[must_use]
    #[inline(always)]
    pub const fn db(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "DESA Busy."]
    #[inline(always)]
    pub const fn set_db(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "PKHA Busy."]
    #[must_use]
    #[inline(always)]
    pub const fn pb(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "PKHA Busy."]
    #[inline(always)]
    pub const fn set_pb(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "MDHA Busy."]
    #[must_use]
    #[inline(always)]
    pub const fn mb(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "MDHA Busy."]
    #[inline(always)]
    pub const fn set_mb(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "Done Interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn di(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Done Interrupt."]
    #[inline(always)]
    pub const fn set_di(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Error Interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn ei(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Error Interrupt."]
    #[inline(always)]
    pub const fn set_ei(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "This bit is asserted after POR and after every 50K blocks processed by AESA to indicate it is advisable for added security to write a new seed to."]
    #[must_use]
    #[inline(always)]
    pub const fn dparrn(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "This bit is asserted after POR and after every 50K blocks processed by AESA to indicate it is advisable for added security to write a new seed to."]
    #[inline(always)]
    pub const fn set_dparrn(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "Public Key is Prime."]
    #[must_use]
    #[inline(always)]
    pub const fn pkp(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "Public Key is Prime."]
    #[inline(always)]
    pub const fn set_pkp(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
    #[doc = "Public Key Operation is One."]
    #[must_use]
    #[inline(always)]
    pub const fn pko(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Public Key Operation is One."]
    #[inline(always)]
    pub const fn set_pko(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Public Key Operation is Zero."]
    #[must_use]
    #[inline(always)]
    pub const fn pkz(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Public Key Operation is Zero."]
    #[inline(always)]
    pub const fn set_pkz(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
}
impl Default for Ltc0Sta {
    #[inline(always)]
    fn default() -> Ltc0Sta {
        Ltc0Sta(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Sta {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Sta")
            .field("ab", &self.ab())
            .field("db", &self.db())
            .field("pb", &self.pb())
            .field("mb", &self.mb())
            .field("di", &self.di())
            .field("ei", &self.ei())
            .field("dparrn", &self.dparrn())
            .field("pkp", &self.pkp())
            .field("pko", &self.pko())
            .field("pkz", &self.pkz())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Sta {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ltc0Sta {{ ab: {=bool:?}, db: {=bool:?}, pb: {=bool:?}, mb: {=bool:?}, di: {=bool:?}, ei: {=bool:?}, dparrn: {=bool:?}, pkp: {=bool:?}, pko: {=bool:?}, pkz: {=bool:?} }}",
            self.ab(),
            self.db(),
            self.pb(),
            self.mb(),
            self.di(),
            self.ei(),
            self.dparrn(),
            self.pkp(),
            self.pko(),
            self.pkz()
        )
    }
}
#[doc = "LTC Version ID Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Vid1(pub u32);
impl Ltc0Vid1 {
    #[doc = "Minor revision number."]
    #[must_use]
    #[inline(always)]
    pub const fn min_rev(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Minor revision number."]
    #[inline(always)]
    pub const fn set_min_rev(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "Major revision number."]
    #[must_use]
    #[inline(always)]
    pub const fn maj_rev(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0xff;
        val as u8
    }
    #[doc = "Major revision number."]
    #[inline(always)]
    pub const fn set_maj_rev(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
    }
    #[doc = "ID(0x0038)."]
    #[must_use]
    #[inline(always)]
    pub const fn ip_id(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0xffff;
        val as u16
    }
    #[doc = "ID(0x0038)."]
    #[inline(always)]
    pub const fn set_ip_id(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
    }
}
impl Default for Ltc0Vid1 {
    #[inline(always)]
    fn default() -> Ltc0Vid1 {
        Ltc0Vid1(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Vid1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Vid1")
            .field("min_rev", &self.min_rev())
            .field("maj_rev", &self.maj_rev())
            .field("ip_id", &self.ip_id())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Vid1 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ltc0Vid1 {{ min_rev: {=u8:?}, maj_rev: {=u8:?}, ip_id: {=u16:?} }}",
            self.min_rev(),
            self.maj_rev(),
            self.ip_id()
        )
    }
}
#[doc = "LTC Version ID 2 Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc0Vid2(pub u32);
impl Ltc0Vid2 {
    #[doc = "ECO revision number."]
    #[must_use]
    #[inline(always)]
    pub const fn eco_rev(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "ECO revision number."]
    #[inline(always)]
    pub const fn set_eco_rev(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "Architectural ERA."]
    #[must_use]
    #[inline(always)]
    pub const fn arch_era(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0xff;
        val as u8
    }
    #[doc = "Architectural ERA."]
    #[inline(always)]
    pub const fn set_arch_era(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
    }
}
impl Default for Ltc0Vid2 {
    #[inline(always)]
    fn default() -> Ltc0Vid2 {
        Ltc0Vid2(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ltc0Vid2 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ltc0Vid2")
            .field("eco_rev", &self.eco_rev())
            .field("arch_era", &self.arch_era())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ltc0Vid2 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ltc0Vid2 {{ eco_rev: {=u8:?}, arch_era: {=u8:?} }}",
            self.eco_rev(),
            self.arch_era()
        )
    }
}
