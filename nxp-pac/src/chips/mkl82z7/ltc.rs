#[doc = "LTC."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltc {
    ptr: *mut u8,
}
unsafe impl Send for Ltc {}
unsafe impl Sync for Ltc {}
impl Ltc {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "LTC Mode Register (non-PKHA/non-RNG use)."]
    #[inline(always)]
    pub const fn ltc0_md(self) -> crate::common::Reg<regs::Ltc0Md, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "LTC Mode Register (PublicKey)."]
    #[inline(always)]
    pub const fn ltc0_mdpk(self) -> crate::common::Reg<regs::Ltc0Mdpk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "LTC Key Size Register."]
    #[inline(always)]
    pub const fn ltc0_ks(self) -> crate::common::Reg<regs::Ltc0Ks, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "LTC Data Size Register."]
    #[inline(always)]
    pub const fn ltc0_ds(self) -> crate::common::Reg<regs::Ltc0Ds, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "LTC ICV Size Register."]
    #[inline(always)]
    pub const fn ltc0_icvs(self) -> crate::common::Reg<regs::Ltc0Icvs, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "LTC Command Register."]
    #[inline(always)]
    pub const fn ltc0_com(self) -> crate::common::Reg<regs::Ltc0Com, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "LTC Control Register."]
    #[inline(always)]
    pub const fn ltc0_ctl(self) -> crate::common::Reg<regs::Ltc0Ctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "LTC Clear Written Register."]
    #[inline(always)]
    pub const fn ltc0_cw(self) -> crate::common::Reg<regs::Ltc0Cw, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "LTC Status Register."]
    #[inline(always)]
    pub const fn ltc0_sta(self) -> crate::common::Reg<regs::Ltc0Sta, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x48usize) as _) }
    }
    #[doc = "LTC Error Status Register."]
    #[inline(always)]
    pub const fn ltc0_esta(self) -> crate::common::Reg<regs::Ltc0Esta, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x4cusize) as _) }
    }
    #[doc = "LTC AAD Size Register."]
    #[inline(always)]
    pub const fn ltc0_aadsz(self) -> crate::common::Reg<regs::Ltc0Aadsz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x58usize) as _) }
    }
    #[doc = "LTC IV Size Register."]
    #[inline(always)]
    pub const fn ltc0_ivsz(self) -> crate::common::Reg<regs::Ltc0Ivsz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x60usize) as _) }
    }
    #[doc = "LTC DPA Mask Seed Register."]
    #[inline(always)]
    pub const fn ltc0_dpams(self) -> crate::common::Reg<regs::Ltc0Dpams, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x68usize) as _) }
    }
    #[doc = "LTC PKHA A Size Register."]
    #[inline(always)]
    pub const fn ltc0_pkasz(self) -> crate::common::Reg<regs::Ltc0Pkasz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x80usize) as _) }
    }
    #[doc = "LTC PKHA B Size Register."]
    #[inline(always)]
    pub const fn ltc0_pkbsz(self) -> crate::common::Reg<regs::Ltc0Pkbsz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x88usize) as _) }
    }
    #[doc = "LTC PKHA N Size Register."]
    #[inline(always)]
    pub const fn ltc0_pknsz(self) -> crate::common::Reg<regs::Ltc0Pknsz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x90usize) as _) }
    }
    #[doc = "LTC PKHA E Size Register."]
    #[inline(always)]
    pub const fn ltc0_pkesz(self) -> crate::common::Reg<regs::Ltc0Pkesz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x98usize) as _) }
    }
    #[doc = "LTC Context Register."]
    #[inline(always)]
    pub const fn ltc0_ctx_0(self) -> crate::common::Reg<regs::Ltc0Ctx0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0100usize) as _) }
    }
    #[doc = "LTC Context Register."]
    #[inline(always)]
    pub const fn ltc0_ctx_1(self) -> crate::common::Reg<regs::Ltc0Ctx1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0104usize) as _) }
    }
    #[doc = "LTC Context Register."]
    #[inline(always)]
    pub const fn ltc0_ctx_2(self) -> crate::common::Reg<regs::Ltc0Ctx2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0108usize) as _) }
    }
    #[doc = "LTC Context Register."]
    #[inline(always)]
    pub const fn ltc0_ctx_3(self) -> crate::common::Reg<regs::Ltc0Ctx3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x010cusize) as _) }
    }
    #[doc = "LTC Context Register."]
    #[inline(always)]
    pub const fn ltc0_ctx_4(self) -> crate::common::Reg<regs::Ltc0Ctx4, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0110usize) as _) }
    }
    #[doc = "LTC Context Register."]
    #[inline(always)]
    pub const fn ltc0_ctx_5(self) -> crate::common::Reg<regs::Ltc0Ctx5, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0114usize) as _) }
    }
    #[doc = "LTC Context Register."]
    #[inline(always)]
    pub const fn ltc0_ctx_6(self) -> crate::common::Reg<regs::Ltc0Ctx6, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0118usize) as _) }
    }
    #[doc = "LTC Context Register."]
    #[inline(always)]
    pub const fn ltc0_ctx_7(self) -> crate::common::Reg<regs::Ltc0Ctx7, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x011cusize) as _) }
    }
    #[doc = "LTC Context Register."]
    #[inline(always)]
    pub const fn ltc0_ctx_8(self) -> crate::common::Reg<regs::Ltc0Ctx8, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0120usize) as _) }
    }
    #[doc = "LTC Context Register."]
    #[inline(always)]
    pub const fn ltc0_ctx_9(self) -> crate::common::Reg<regs::Ltc0Ctx9, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0124usize) as _) }
    }
    #[doc = "LTC Context Register."]
    #[inline(always)]
    pub const fn ltc0_ctx_10(self) -> crate::common::Reg<regs::Ltc0Ctx10, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0128usize) as _) }
    }
    #[doc = "LTC Context Register."]
    #[inline(always)]
    pub const fn ltc0_ctx_11(self) -> crate::common::Reg<regs::Ltc0Ctx11, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x012cusize) as _) }
    }
    #[doc = "LTC Context Register."]
    #[inline(always)]
    pub const fn ltc0_ctx_12(self) -> crate::common::Reg<regs::Ltc0Ctx12, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0130usize) as _) }
    }
    #[doc = "LTC Context Register."]
    #[inline(always)]
    pub const fn ltc0_ctx_13(self) -> crate::common::Reg<regs::Ltc0Ctx13, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0134usize) as _) }
    }
    #[doc = "LTC Context Register."]
    #[inline(always)]
    pub const fn ltc0_ctx_14(self) -> crate::common::Reg<regs::Ltc0Ctx14, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0138usize) as _) }
    }
    #[doc = "LTC Context Register."]
    #[inline(always)]
    pub const fn ltc0_ctx_15(self) -> crate::common::Reg<regs::Ltc0Ctx15, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x013cusize) as _) }
    }
    #[doc = "LTC Key Registers."]
    #[inline(always)]
    pub const fn ltc0_key_0(self) -> crate::common::Reg<regs::Ltc0Key0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0200usize) as _) }
    }
    #[doc = "LTC Key Registers."]
    #[inline(always)]
    pub const fn ltc0_key_1(self) -> crate::common::Reg<regs::Ltc0Key1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0204usize) as _) }
    }
    #[doc = "LTC Key Registers."]
    #[inline(always)]
    pub const fn ltc0_key_2(self) -> crate::common::Reg<regs::Ltc0Key2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0208usize) as _) }
    }
    #[doc = "LTC Key Registers."]
    #[inline(always)]
    pub const fn ltc0_key_3(self) -> crate::common::Reg<regs::Ltc0Key3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x020cusize) as _) }
    }
    #[doc = "LTC Key Registers."]
    #[inline(always)]
    pub const fn ltc0_key_4(self) -> crate::common::Reg<regs::Ltc0Key4, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0210usize) as _) }
    }
    #[doc = "LTC Key Registers."]
    #[inline(always)]
    pub const fn ltc0_key_5(self) -> crate::common::Reg<regs::Ltc0Key5, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0214usize) as _) }
    }
    #[doc = "LTC Key Registers."]
    #[inline(always)]
    pub const fn ltc0_key_6(self) -> crate::common::Reg<regs::Ltc0Key6, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0218usize) as _) }
    }
    #[doc = "LTC Key Registers."]
    #[inline(always)]
    pub const fn ltc0_key_7(self) -> crate::common::Reg<regs::Ltc0Key7, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x021cusize) as _) }
    }
    #[doc = "LTC Version ID Register."]
    #[inline(always)]
    pub const fn ltc0_vid1(self) -> crate::common::Reg<regs::Ltc0Vid1, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04f0usize) as _) }
    }
    #[doc = "LTC Version ID 2 Register."]
    #[inline(always)]
    pub const fn ltc0_vid2(self) -> crate::common::Reg<regs::Ltc0Vid2, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04f4usize) as _) }
    }
    #[doc = "LTC CHA Version ID Register."]
    #[inline(always)]
    pub const fn ltc0_chavid(self) -> crate::common::Reg<regs::Ltc0Chavid, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04f8usize) as _) }
    }
    #[doc = "LTC FIFO Status Register."]
    #[inline(always)]
    pub const fn ltc0_fifosta(self) -> crate::common::Reg<regs::Ltc0Fifosta, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x07c0usize) as _) }
    }
    #[doc = "LTC Input Data FIFO."]
    #[inline(always)]
    pub const fn ltc0_ififo(self) -> crate::common::Reg<regs::Ltc0Ififo, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x07e0usize) as _) }
    }
    #[doc = "LTC Output Data FIFO."]
    #[inline(always)]
    pub const fn ltc0_ofifo(self) -> crate::common::Reg<regs::Ltc0Ofifo, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x07f0usize) as _) }
    }
    #[doc = "LTC PKHA A0 0 Register."]
    #[inline(always)]
    pub const fn ltc0_pka0_0(self) -> crate::common::Reg<regs::Ltc0Pka00, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0800usize) as _) }
    }
    #[doc = "LTC PKHA A 0 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_0(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0800usize) as _) }
    }
    #[doc = "LTC PKHA A0 1 Register."]
    #[inline(always)]
    pub const fn ltc0_pka0_1(self) -> crate::common::Reg<regs::Ltc0Pka01, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0804usize) as _) }
    }
    #[doc = "LTC PKHA A 1 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_1(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0804usize) as _) }
    }
    #[doc = "LTC PKHA A0 2 Register."]
    #[inline(always)]
    pub const fn ltc0_pka0_2(self) -> crate::common::Reg<regs::Ltc0Pka02, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0808usize) as _) }
    }
    #[doc = "LTC PKHA A 2 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_2(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0808usize) as _) }
    }
    #[doc = "LTC PKHA A0 3 Register."]
    #[inline(always)]
    pub const fn ltc0_pka0_3(self) -> crate::common::Reg<regs::Ltc0Pka03, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x080cusize) as _) }
    }
    #[doc = "LTC PKHA A 3 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_3(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x080cusize) as _) }
    }
    #[doc = "LTC PKHA A0 4 Register."]
    #[inline(always)]
    pub const fn ltc0_pka0_4(self) -> crate::common::Reg<regs::Ltc0Pka04, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0810usize) as _) }
    }
    #[doc = "LTC PKHA A 4 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_4(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0810usize) as _) }
    }
    #[doc = "LTC PKHA A0 5 Register."]
    #[inline(always)]
    pub const fn ltc0_pka0_5(self) -> crate::common::Reg<regs::Ltc0Pka05, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0814usize) as _) }
    }
    #[doc = "LTC PKHA A 5 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_5(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0814usize) as _) }
    }
    #[doc = "LTC PKHA A0 6 Register."]
    #[inline(always)]
    pub const fn ltc0_pka0_6(self) -> crate::common::Reg<regs::Ltc0Pka06, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0818usize) as _) }
    }
    #[doc = "LTC PKHA A 6 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_6(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0818usize) as _) }
    }
    #[doc = "LTC PKHA A0 7 Register."]
    #[inline(always)]
    pub const fn ltc0_pka0_7(self) -> crate::common::Reg<regs::Ltc0Pka07, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x081cusize) as _) }
    }
    #[doc = "LTC PKHA A 7 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_7(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x081cusize) as _) }
    }
    #[doc = "LTC PKHA A0 8 Register."]
    #[inline(always)]
    pub const fn ltc0_pka0_8(self) -> crate::common::Reg<regs::Ltc0Pka08, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0820usize) as _) }
    }
    #[doc = "LTC PKHA A 8 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_8(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0820usize) as _) }
    }
    #[doc = "LTC PKHA A0 9 Register."]
    #[inline(always)]
    pub const fn ltc0_pka0_9(self) -> crate::common::Reg<regs::Ltc0Pka09, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0824usize) as _) }
    }
    #[doc = "LTC PKHA A 9 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_9(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0824usize) as _) }
    }
    #[doc = "LTC PKHA A0 10 Register."]
    #[inline(always)]
    pub const fn ltc0_pka0_10(self) -> crate::common::Reg<regs::Ltc0Pka010, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0828usize) as _) }
    }
    #[doc = "LTC PKHA A 10 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_10(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0828usize) as _) }
    }
    #[doc = "LTC PKHA A0 11 Register."]
    #[inline(always)]
    pub const fn ltc0_pka0_11(self) -> crate::common::Reg<regs::Ltc0Pka011, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x082cusize) as _) }
    }
    #[doc = "LTC PKHA A 11 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_11(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x082cusize) as _) }
    }
    #[doc = "LTC PKHA A0 12 Register."]
    #[inline(always)]
    pub const fn ltc0_pka0_12(self) -> crate::common::Reg<regs::Ltc0Pka012, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0830usize) as _) }
    }
    #[doc = "LTC PKHA A 12 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_12(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0830usize) as _) }
    }
    #[doc = "LTC PKHA A0 13 Register."]
    #[inline(always)]
    pub const fn ltc0_pka0_13(self) -> crate::common::Reg<regs::Ltc0Pka013, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0834usize) as _) }
    }
    #[doc = "LTC PKHA A 13 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_13(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0834usize) as _) }
    }
    #[doc = "LTC PKHA A0 14 Register."]
    #[inline(always)]
    pub const fn ltc0_pka0_14(self) -> crate::common::Reg<regs::Ltc0Pka014, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0838usize) as _) }
    }
    #[doc = "LTC PKHA A 14 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_14(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0838usize) as _) }
    }
    #[doc = "LTC PKHA A0 15 Register."]
    #[inline(always)]
    pub const fn ltc0_pka0_15(self) -> crate::common::Reg<regs::Ltc0Pka015, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x083cusize) as _) }
    }
    #[doc = "LTC PKHA A 15 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_15(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x083cusize) as _) }
    }
    #[doc = "LTC PKHA A1 0 Register."]
    #[inline(always)]
    pub const fn ltc0_pka1_0(self) -> crate::common::Reg<regs::Ltc0Pka10, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0840usize) as _) }
    }
    #[doc = "LTC PKHA A 16 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_16(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0840usize) as _) }
    }
    #[doc = "LTC PKHA A1 1 Register."]
    #[inline(always)]
    pub const fn ltc0_pka1_1(self) -> crate::common::Reg<regs::Ltc0Pka11, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0844usize) as _) }
    }
    #[doc = "LTC PKHA A 17 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_17(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0844usize) as _) }
    }
    #[doc = "LTC PKHA A1 2 Register."]
    #[inline(always)]
    pub const fn ltc0_pka1_2(self) -> crate::common::Reg<regs::Ltc0Pka12, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0848usize) as _) }
    }
    #[doc = "LTC PKHA A 18 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_18(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0848usize) as _) }
    }
    #[doc = "LTC PKHA A1 3 Register."]
    #[inline(always)]
    pub const fn ltc0_pka1_3(self) -> crate::common::Reg<regs::Ltc0Pka13, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x084cusize) as _) }
    }
    #[doc = "LTC PKHA A 19 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_19(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x084cusize) as _) }
    }
    #[doc = "LTC PKHA A1 4 Register."]
    #[inline(always)]
    pub const fn ltc0_pka1_4(self) -> crate::common::Reg<regs::Ltc0Pka14, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0850usize) as _) }
    }
    #[doc = "LTC PKHA A 20 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_20(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0850usize) as _) }
    }
    #[doc = "LTC PKHA A1 5 Register."]
    #[inline(always)]
    pub const fn ltc0_pka1_5(self) -> crate::common::Reg<regs::Ltc0Pka15, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0854usize) as _) }
    }
    #[doc = "LTC PKHA A 21 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_21(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0854usize) as _) }
    }
    #[doc = "LTC PKHA A1 6 Register."]
    #[inline(always)]
    pub const fn ltc0_pka1_6(self) -> crate::common::Reg<regs::Ltc0Pka16, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0858usize) as _) }
    }
    #[doc = "LTC PKHA A 22 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_22(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0858usize) as _) }
    }
    #[doc = "LTC PKHA A1 7 Register."]
    #[inline(always)]
    pub const fn ltc0_pka1_7(self) -> crate::common::Reg<regs::Ltc0Pka17, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x085cusize) as _) }
    }
    #[doc = "LTC PKHA A 23 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_23(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x085cusize) as _) }
    }
    #[doc = "LTC PKHA A1 8 Register."]
    #[inline(always)]
    pub const fn ltc0_pka1_8(self) -> crate::common::Reg<regs::Ltc0Pka18, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0860usize) as _) }
    }
    #[doc = "LTC PKHA A 24 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_24(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0860usize) as _) }
    }
    #[doc = "LTC PKHA A1 9 Register."]
    #[inline(always)]
    pub const fn ltc0_pka1_9(self) -> crate::common::Reg<regs::Ltc0Pka19, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0864usize) as _) }
    }
    #[doc = "LTC PKHA A 25 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_25(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0864usize) as _) }
    }
    #[doc = "LTC PKHA A1 10 Register."]
    #[inline(always)]
    pub const fn ltc0_pka1_10(self) -> crate::common::Reg<regs::Ltc0Pka110, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0868usize) as _) }
    }
    #[doc = "LTC PKHA A 26 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_26(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0868usize) as _) }
    }
    #[doc = "LTC PKHA A1 11 Register."]
    #[inline(always)]
    pub const fn ltc0_pka1_11(self) -> crate::common::Reg<regs::Ltc0Pka111, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x086cusize) as _) }
    }
    #[doc = "LTC PKHA A 27 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_27(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x086cusize) as _) }
    }
    #[doc = "LTC PKHA A1 12 Register."]
    #[inline(always)]
    pub const fn ltc0_pka1_12(self) -> crate::common::Reg<regs::Ltc0Pka112, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0870usize) as _) }
    }
    #[doc = "LTC PKHA A 28 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_28(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0870usize) as _) }
    }
    #[doc = "LTC PKHA A1 13 Register."]
    #[inline(always)]
    pub const fn ltc0_pka1_13(self) -> crate::common::Reg<regs::Ltc0Pka113, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0874usize) as _) }
    }
    #[doc = "LTC PKHA A 29 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_29(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0874usize) as _) }
    }
    #[doc = "LTC PKHA A1 14 Register."]
    #[inline(always)]
    pub const fn ltc0_pka1_14(self) -> crate::common::Reg<regs::Ltc0Pka114, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0878usize) as _) }
    }
    #[doc = "LTC PKHA A 30 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_30(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0878usize) as _) }
    }
    #[doc = "LTC PKHA A1 15 Register."]
    #[inline(always)]
    pub const fn ltc0_pka1_15(self) -> crate::common::Reg<regs::Ltc0Pka115, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x087cusize) as _) }
    }
    #[doc = "LTC PKHA A 31 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_31(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x087cusize) as _) }
    }
    #[doc = "LTC PKHA A2 0 Register."]
    #[inline(always)]
    pub const fn ltc0_pka2_0(self) -> crate::common::Reg<regs::Ltc0Pka20, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0880usize) as _) }
    }
    #[doc = "LTC PKHA A 32 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_32(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0880usize) as _) }
    }
    #[doc = "LTC PKHA A2 1 Register."]
    #[inline(always)]
    pub const fn ltc0_pka2_1(self) -> crate::common::Reg<regs::Ltc0Pka21, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0884usize) as _) }
    }
    #[doc = "LTC PKHA A 33 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_33(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0884usize) as _) }
    }
    #[doc = "LTC PKHA A2 2 Register."]
    #[inline(always)]
    pub const fn ltc0_pka2_2(self) -> crate::common::Reg<regs::Ltc0Pka22, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0888usize) as _) }
    }
    #[doc = "LTC PKHA A 34 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_34(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0888usize) as _) }
    }
    #[doc = "LTC PKHA A2 3 Register."]
    #[inline(always)]
    pub const fn ltc0_pka2_3(self) -> crate::common::Reg<regs::Ltc0Pka23, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x088cusize) as _) }
    }
    #[doc = "LTC PKHA A 35 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_35(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x088cusize) as _) }
    }
    #[doc = "LTC PKHA A2 4 Register."]
    #[inline(always)]
    pub const fn ltc0_pka2_4(self) -> crate::common::Reg<regs::Ltc0Pka24, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0890usize) as _) }
    }
    #[doc = "LTC PKHA A 36 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_36(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0890usize) as _) }
    }
    #[doc = "LTC PKHA A2 5 Register."]
    #[inline(always)]
    pub const fn ltc0_pka2_5(self) -> crate::common::Reg<regs::Ltc0Pka25, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0894usize) as _) }
    }
    #[doc = "LTC PKHA A 37 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_37(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0894usize) as _) }
    }
    #[doc = "LTC PKHA A2 6 Register."]
    #[inline(always)]
    pub const fn ltc0_pka2_6(self) -> crate::common::Reg<regs::Ltc0Pka26, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0898usize) as _) }
    }
    #[doc = "LTC PKHA A 38 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_38(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0898usize) as _) }
    }
    #[doc = "LTC PKHA A2 7 Register."]
    #[inline(always)]
    pub const fn ltc0_pka2_7(self) -> crate::common::Reg<regs::Ltc0Pka27, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x089cusize) as _) }
    }
    #[doc = "LTC PKHA A 39 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_39(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x089cusize) as _) }
    }
    #[doc = "LTC PKHA A2 8 Register."]
    #[inline(always)]
    pub const fn ltc0_pka2_8(self) -> crate::common::Reg<regs::Ltc0Pka28, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08a0usize) as _) }
    }
    #[doc = "LTC PKHA A 40 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_40(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08a0usize) as _) }
    }
    #[doc = "LTC PKHA A2 9 Register."]
    #[inline(always)]
    pub const fn ltc0_pka2_9(self) -> crate::common::Reg<regs::Ltc0Pka29, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08a4usize) as _) }
    }
    #[doc = "LTC PKHA A 41 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_41(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08a4usize) as _) }
    }
    #[doc = "LTC PKHA A2 10 Register."]
    #[inline(always)]
    pub const fn ltc0_pka2_10(self) -> crate::common::Reg<regs::Ltc0Pka210, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08a8usize) as _) }
    }
    #[doc = "LTC PKHA A 42 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_42(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08a8usize) as _) }
    }
    #[doc = "LTC PKHA A2 11 Register."]
    #[inline(always)]
    pub const fn ltc0_pka2_11(self) -> crate::common::Reg<regs::Ltc0Pka211, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08acusize) as _) }
    }
    #[doc = "LTC PKHA A 43 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_43(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08acusize) as _) }
    }
    #[doc = "LTC PKHA A2 12 Register."]
    #[inline(always)]
    pub const fn ltc0_pka2_12(self) -> crate::common::Reg<regs::Ltc0Pka212, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08b0usize) as _) }
    }
    #[doc = "LTC PKHA A 44 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_44(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08b0usize) as _) }
    }
    #[doc = "LTC PKHA A2 13 Register."]
    #[inline(always)]
    pub const fn ltc0_pka2_13(self) -> crate::common::Reg<regs::Ltc0Pka213, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08b4usize) as _) }
    }
    #[doc = "LTC PKHA A 45 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_45(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08b4usize) as _) }
    }
    #[doc = "LTC PKHA A2 14 Register."]
    #[inline(always)]
    pub const fn ltc0_pka2_14(self) -> crate::common::Reg<regs::Ltc0Pka214, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08b8usize) as _) }
    }
    #[doc = "LTC PKHA A 46 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_46(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08b8usize) as _) }
    }
    #[doc = "LTC PKHA A2 15 Register."]
    #[inline(always)]
    pub const fn ltc0_pka2_15(self) -> crate::common::Reg<regs::Ltc0Pka215, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08bcusize) as _) }
    }
    #[doc = "LTC PKHA A 47 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_47(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08bcusize) as _) }
    }
    #[doc = "LTC PKHA A3 0 Register."]
    #[inline(always)]
    pub const fn ltc0_pka3_0(self) -> crate::common::Reg<regs::Ltc0Pka30, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08c0usize) as _) }
    }
    #[doc = "LTC PKHA A 48 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_48(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08c0usize) as _) }
    }
    #[doc = "LTC PKHA A3 1 Register."]
    #[inline(always)]
    pub const fn ltc0_pka3_1(self) -> crate::common::Reg<regs::Ltc0Pka31, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08c4usize) as _) }
    }
    #[doc = "LTC PKHA A 49 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_49(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08c4usize) as _) }
    }
    #[doc = "LTC PKHA A3 2 Register."]
    #[inline(always)]
    pub const fn ltc0_pka3_2(self) -> crate::common::Reg<regs::Ltc0Pka32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08c8usize) as _) }
    }
    #[doc = "LTC PKHA A 50 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_50(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08c8usize) as _) }
    }
    #[doc = "LTC PKHA A3 3 Register."]
    #[inline(always)]
    pub const fn ltc0_pka3_3(self) -> crate::common::Reg<regs::Ltc0Pka33, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08ccusize) as _) }
    }
    #[doc = "LTC PKHA A 51 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_51(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08ccusize) as _) }
    }
    #[doc = "LTC PKHA A3 4 Register."]
    #[inline(always)]
    pub const fn ltc0_pka3_4(self) -> crate::common::Reg<regs::Ltc0Pka34, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08d0usize) as _) }
    }
    #[doc = "LTC PKHA A 52 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_52(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08d0usize) as _) }
    }
    #[doc = "LTC PKHA A3 5 Register."]
    #[inline(always)]
    pub const fn ltc0_pka3_5(self) -> crate::common::Reg<regs::Ltc0Pka35, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08d4usize) as _) }
    }
    #[doc = "LTC PKHA A 53 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_53(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08d4usize) as _) }
    }
    #[doc = "LTC PKHA A3 6 Register."]
    #[inline(always)]
    pub const fn ltc0_pka3_6(self) -> crate::common::Reg<regs::Ltc0Pka36, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08d8usize) as _) }
    }
    #[doc = "LTC PKHA A 54 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_54(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08d8usize) as _) }
    }
    #[doc = "LTC PKHA A3 7 Register."]
    #[inline(always)]
    pub const fn ltc0_pka3_7(self) -> crate::common::Reg<regs::Ltc0Pka37, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08dcusize) as _) }
    }
    #[doc = "LTC PKHA A 55 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_55(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08dcusize) as _) }
    }
    #[doc = "LTC PKHA A3 8 Register."]
    #[inline(always)]
    pub const fn ltc0_pka3_8(self) -> crate::common::Reg<regs::Ltc0Pka38, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08e0usize) as _) }
    }
    #[doc = "LTC PKHA A 56 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_56(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08e0usize) as _) }
    }
    #[doc = "LTC PKHA A3 9 Register."]
    #[inline(always)]
    pub const fn ltc0_pka3_9(self) -> crate::common::Reg<regs::Ltc0Pka39, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08e4usize) as _) }
    }
    #[doc = "LTC PKHA A 57 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_57(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08e4usize) as _) }
    }
    #[doc = "LTC PKHA A3 10 Register."]
    #[inline(always)]
    pub const fn ltc0_pka3_10(self) -> crate::common::Reg<regs::Ltc0Pka310, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08e8usize) as _) }
    }
    #[doc = "LTC PKHA A 58 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_58(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08e8usize) as _) }
    }
    #[doc = "LTC PKHA A3 11 Register."]
    #[inline(always)]
    pub const fn ltc0_pka3_11(self) -> crate::common::Reg<regs::Ltc0Pka311, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08ecusize) as _) }
    }
    #[doc = "LTC PKHA A 59 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_59(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08ecusize) as _) }
    }
    #[doc = "LTC PKHA A3 12 Register."]
    #[inline(always)]
    pub const fn ltc0_pka3_12(self) -> crate::common::Reg<regs::Ltc0Pka312, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08f0usize) as _) }
    }
    #[doc = "LTC PKHA A 60 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_60(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08f0usize) as _) }
    }
    #[doc = "LTC PKHA A3 13 Register."]
    #[inline(always)]
    pub const fn ltc0_pka3_13(self) -> crate::common::Reg<regs::Ltc0Pka313, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08f4usize) as _) }
    }
    #[doc = "LTC PKHA A 61 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_61(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08f4usize) as _) }
    }
    #[doc = "LTC PKHA A3 14 Register."]
    #[inline(always)]
    pub const fn ltc0_pka3_14(self) -> crate::common::Reg<regs::Ltc0Pka314, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08f8usize) as _) }
    }
    #[doc = "LTC PKHA A 62 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_62(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08f8usize) as _) }
    }
    #[doc = "LTC PKHA A3 15 Register."]
    #[inline(always)]
    pub const fn ltc0_pka3_15(self) -> crate::common::Reg<regs::Ltc0Pka315, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08fcusize) as _) }
    }
    #[doc = "LTC PKHA A 63 Register."]
    #[inline(always)]
    pub const fn ltc0_pka_63(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08fcusize) as _) }
    }
    #[doc = "LTC PKHA B0 0 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb0_0(self) -> crate::common::Reg<regs::Ltc0Pkb00, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a00usize) as _) }
    }
    #[doc = "LTC PKHA B 0 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_0(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a00usize) as _) }
    }
    #[doc = "LTC PKHA B0 1 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb0_1(self) -> crate::common::Reg<regs::Ltc0Pkb01, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a04usize) as _) }
    }
    #[doc = "LTC PKHA B 1 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_1(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a04usize) as _) }
    }
    #[doc = "LTC PKHA B0 2 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb0_2(self) -> crate::common::Reg<regs::Ltc0Pkb02, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a08usize) as _) }
    }
    #[doc = "LTC PKHA B 2 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_2(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a08usize) as _) }
    }
    #[doc = "LTC PKHA B0 3 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb0_3(self) -> crate::common::Reg<regs::Ltc0Pkb03, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a0cusize) as _) }
    }
    #[doc = "LTC PKHA B 3 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_3(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a0cusize) as _) }
    }
    #[doc = "LTC PKHA B0 4 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb0_4(self) -> crate::common::Reg<regs::Ltc0Pkb04, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a10usize) as _) }
    }
    #[doc = "LTC PKHA B 4 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_4(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a10usize) as _) }
    }
    #[doc = "LTC PKHA B0 5 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb0_5(self) -> crate::common::Reg<regs::Ltc0Pkb05, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a14usize) as _) }
    }
    #[doc = "LTC PKHA B 5 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_5(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a14usize) as _) }
    }
    #[doc = "LTC PKHA B0 6 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb0_6(self) -> crate::common::Reg<regs::Ltc0Pkb06, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a18usize) as _) }
    }
    #[doc = "LTC PKHA B 6 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_6(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a18usize) as _) }
    }
    #[doc = "LTC PKHA B0 7 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb0_7(self) -> crate::common::Reg<regs::Ltc0Pkb07, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a1cusize) as _) }
    }
    #[doc = "LTC PKHA B 7 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_7(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a1cusize) as _) }
    }
    #[doc = "LTC PKHA B0 8 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb0_8(self) -> crate::common::Reg<regs::Ltc0Pkb08, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a20usize) as _) }
    }
    #[doc = "LTC PKHA B 8 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_8(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a20usize) as _) }
    }
    #[doc = "LTC PKHA B0 9 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb0_9(self) -> crate::common::Reg<regs::Ltc0Pkb09, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a24usize) as _) }
    }
    #[doc = "LTC PKHA B 9 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_9(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a24usize) as _) }
    }
    #[doc = "LTC PKHA B0 10 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb0_10(self) -> crate::common::Reg<regs::Ltc0Pkb010, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a28usize) as _) }
    }
    #[doc = "LTC PKHA B 10 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_10(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a28usize) as _) }
    }
    #[doc = "LTC PKHA B0 11 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb0_11(self) -> crate::common::Reg<regs::Ltc0Pkb011, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a2cusize) as _) }
    }
    #[doc = "LTC PKHA B 11 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_11(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a2cusize) as _) }
    }
    #[doc = "LTC PKHA B0 12 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb0_12(self) -> crate::common::Reg<regs::Ltc0Pkb012, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a30usize) as _) }
    }
    #[doc = "LTC PKHA B 12 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_12(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a30usize) as _) }
    }
    #[doc = "LTC PKHA B0 13 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb0_13(self) -> crate::common::Reg<regs::Ltc0Pkb013, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a34usize) as _) }
    }
    #[doc = "LTC PKHA B 13 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_13(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a34usize) as _) }
    }
    #[doc = "LTC PKHA B0 14 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb0_14(self) -> crate::common::Reg<regs::Ltc0Pkb014, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a38usize) as _) }
    }
    #[doc = "LTC PKHA B 14 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_14(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a38usize) as _) }
    }
    #[doc = "LTC PKHA B0 15 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb0_15(self) -> crate::common::Reg<regs::Ltc0Pkb015, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a3cusize) as _) }
    }
    #[doc = "LTC PKHA B 15 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_15(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a3cusize) as _) }
    }
    #[doc = "LTC PKHA B1 0 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb1_0(self) -> crate::common::Reg<regs::Ltc0Pkb10, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a40usize) as _) }
    }
    #[doc = "LTC PKHA B 16 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_16(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a40usize) as _) }
    }
    #[doc = "LTC PKHA B1 1 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb1_1(self) -> crate::common::Reg<regs::Ltc0Pkb11, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a44usize) as _) }
    }
    #[doc = "LTC PKHA B 17 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_17(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a44usize) as _) }
    }
    #[doc = "LTC PKHA B1 2 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb1_2(self) -> crate::common::Reg<regs::Ltc0Pkb12, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a48usize) as _) }
    }
    #[doc = "LTC PKHA B 18 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_18(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a48usize) as _) }
    }
    #[doc = "LTC PKHA B1 3 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb1_3(self) -> crate::common::Reg<regs::Ltc0Pkb13, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a4cusize) as _) }
    }
    #[doc = "LTC PKHA B 19 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_19(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a4cusize) as _) }
    }
    #[doc = "LTC PKHA B1 4 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb1_4(self) -> crate::common::Reg<regs::Ltc0Pkb14, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a50usize) as _) }
    }
    #[doc = "LTC PKHA B 20 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_20(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a50usize) as _) }
    }
    #[doc = "LTC PKHA B1 5 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb1_5(self) -> crate::common::Reg<regs::Ltc0Pkb15, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a54usize) as _) }
    }
    #[doc = "LTC PKHA B 21 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_21(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a54usize) as _) }
    }
    #[doc = "LTC PKHA B1 6 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb1_6(self) -> crate::common::Reg<regs::Ltc0Pkb16, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a58usize) as _) }
    }
    #[doc = "LTC PKHA B 22 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_22(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a58usize) as _) }
    }
    #[doc = "LTC PKHA B1 7 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb1_7(self) -> crate::common::Reg<regs::Ltc0Pkb17, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a5cusize) as _) }
    }
    #[doc = "LTC PKHA B 23 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_23(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a5cusize) as _) }
    }
    #[doc = "LTC PKHA B1 8 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb1_8(self) -> crate::common::Reg<regs::Ltc0Pkb18, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a60usize) as _) }
    }
    #[doc = "LTC PKHA B 24 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_24(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a60usize) as _) }
    }
    #[doc = "LTC PKHA B1 9 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb1_9(self) -> crate::common::Reg<regs::Ltc0Pkb19, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a64usize) as _) }
    }
    #[doc = "LTC PKHA B 25 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_25(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a64usize) as _) }
    }
    #[doc = "LTC PKHA B1 10 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb1_10(self) -> crate::common::Reg<regs::Ltc0Pkb110, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a68usize) as _) }
    }
    #[doc = "LTC PKHA B 26 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_26(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a68usize) as _) }
    }
    #[doc = "LTC PKHA B1 11 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb1_11(self) -> crate::common::Reg<regs::Ltc0Pkb111, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a6cusize) as _) }
    }
    #[doc = "LTC PKHA B 27 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_27(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a6cusize) as _) }
    }
    #[doc = "LTC PKHA B1 12 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb1_12(self) -> crate::common::Reg<regs::Ltc0Pkb112, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a70usize) as _) }
    }
    #[doc = "LTC PKHA B 28 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_28(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a70usize) as _) }
    }
    #[doc = "LTC PKHA B1 13 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb1_13(self) -> crate::common::Reg<regs::Ltc0Pkb113, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a74usize) as _) }
    }
    #[doc = "LTC PKHA B 29 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_29(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a74usize) as _) }
    }
    #[doc = "LTC PKHA B1 14 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb1_14(self) -> crate::common::Reg<regs::Ltc0Pkb114, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a78usize) as _) }
    }
    #[doc = "LTC PKHA B 30 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_30(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a78usize) as _) }
    }
    #[doc = "LTC PKHA B1 15 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb1_15(self) -> crate::common::Reg<regs::Ltc0Pkb115, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a7cusize) as _) }
    }
    #[doc = "LTC PKHA B 31 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_31(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a7cusize) as _) }
    }
    #[doc = "LTC PKHA B2 0 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb2_0(self) -> crate::common::Reg<regs::Ltc0Pkb20, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a80usize) as _) }
    }
    #[doc = "LTC PKHA B 32 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_32(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a80usize) as _) }
    }
    #[doc = "LTC PKHA B2 1 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb2_1(self) -> crate::common::Reg<regs::Ltc0Pkb21, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a84usize) as _) }
    }
    #[doc = "LTC PKHA B 33 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_33(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a84usize) as _) }
    }
    #[doc = "LTC PKHA B2 2 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb2_2(self) -> crate::common::Reg<regs::Ltc0Pkb22, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a88usize) as _) }
    }
    #[doc = "LTC PKHA B 34 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_34(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a88usize) as _) }
    }
    #[doc = "LTC PKHA B2 3 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb2_3(self) -> crate::common::Reg<regs::Ltc0Pkb23, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a8cusize) as _) }
    }
    #[doc = "LTC PKHA B 35 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_35(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a8cusize) as _) }
    }
    #[doc = "LTC PKHA B2 4 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb2_4(self) -> crate::common::Reg<regs::Ltc0Pkb24, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a90usize) as _) }
    }
    #[doc = "LTC PKHA B 36 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_36(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a90usize) as _) }
    }
    #[doc = "LTC PKHA B2 5 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb2_5(self) -> crate::common::Reg<regs::Ltc0Pkb25, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a94usize) as _) }
    }
    #[doc = "LTC PKHA B 37 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_37(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a94usize) as _) }
    }
    #[doc = "LTC PKHA B2 6 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb2_6(self) -> crate::common::Reg<regs::Ltc0Pkb26, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a98usize) as _) }
    }
    #[doc = "LTC PKHA B 38 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_38(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a98usize) as _) }
    }
    #[doc = "LTC PKHA B2 7 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb2_7(self) -> crate::common::Reg<regs::Ltc0Pkb27, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a9cusize) as _) }
    }
    #[doc = "LTC PKHA B 39 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_39(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a9cusize) as _) }
    }
    #[doc = "LTC PKHA B2 8 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb2_8(self) -> crate::common::Reg<regs::Ltc0Pkb28, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0aa0usize) as _) }
    }
    #[doc = "LTC PKHA B 40 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_40(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0aa0usize) as _) }
    }
    #[doc = "LTC PKHA B2 9 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb2_9(self) -> crate::common::Reg<regs::Ltc0Pkb29, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0aa4usize) as _) }
    }
    #[doc = "LTC PKHA B 41 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_41(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0aa4usize) as _) }
    }
    #[doc = "LTC PKHA B2 10 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb2_10(self) -> crate::common::Reg<regs::Ltc0Pkb210, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0aa8usize) as _) }
    }
    #[doc = "LTC PKHA B 42 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_42(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0aa8usize) as _) }
    }
    #[doc = "LTC PKHA B2 11 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb2_11(self) -> crate::common::Reg<regs::Ltc0Pkb211, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0aacusize) as _) }
    }
    #[doc = "LTC PKHA B 43 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_43(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0aacusize) as _) }
    }
    #[doc = "LTC PKHA B2 12 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb2_12(self) -> crate::common::Reg<regs::Ltc0Pkb212, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ab0usize) as _) }
    }
    #[doc = "LTC PKHA B 44 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_44(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ab0usize) as _) }
    }
    #[doc = "LTC PKHA B2 13 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb2_13(self) -> crate::common::Reg<regs::Ltc0Pkb213, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ab4usize) as _) }
    }
    #[doc = "LTC PKHA B 45 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_45(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ab4usize) as _) }
    }
    #[doc = "LTC PKHA B2 14 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb2_14(self) -> crate::common::Reg<regs::Ltc0Pkb214, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ab8usize) as _) }
    }
    #[doc = "LTC PKHA B 46 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_46(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ab8usize) as _) }
    }
    #[doc = "LTC PKHA B2 15 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb2_15(self) -> crate::common::Reg<regs::Ltc0Pkb215, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0abcusize) as _) }
    }
    #[doc = "LTC PKHA B 47 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_47(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0abcusize) as _) }
    }
    #[doc = "LTC PKHA B3 0 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb3_0(self) -> crate::common::Reg<regs::Ltc0Pkb30, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ac0usize) as _) }
    }
    #[doc = "LTC PKHA B 48 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_48(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ac0usize) as _) }
    }
    #[doc = "LTC PKHA B3 1 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb3_1(self) -> crate::common::Reg<regs::Ltc0Pkb31, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ac4usize) as _) }
    }
    #[doc = "LTC PKHA B 49 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_49(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ac4usize) as _) }
    }
    #[doc = "LTC PKHA B3 2 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb3_2(self) -> crate::common::Reg<regs::Ltc0Pkb32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ac8usize) as _) }
    }
    #[doc = "LTC PKHA B 50 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_50(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ac8usize) as _) }
    }
    #[doc = "LTC PKHA B3 3 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb3_3(self) -> crate::common::Reg<regs::Ltc0Pkb33, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0accusize) as _) }
    }
    #[doc = "LTC PKHA B 51 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_51(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0accusize) as _) }
    }
    #[doc = "LTC PKHA B3 4 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb3_4(self) -> crate::common::Reg<regs::Ltc0Pkb34, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ad0usize) as _) }
    }
    #[doc = "LTC PKHA B 52 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_52(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ad0usize) as _) }
    }
    #[doc = "LTC PKHA B3 5 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb3_5(self) -> crate::common::Reg<regs::Ltc0Pkb35, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ad4usize) as _) }
    }
    #[doc = "LTC PKHA B 53 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_53(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ad4usize) as _) }
    }
    #[doc = "LTC PKHA B3 6 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb3_6(self) -> crate::common::Reg<regs::Ltc0Pkb36, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ad8usize) as _) }
    }
    #[doc = "LTC PKHA B 54 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_54(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ad8usize) as _) }
    }
    #[doc = "LTC PKHA B3 7 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb3_7(self) -> crate::common::Reg<regs::Ltc0Pkb37, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0adcusize) as _) }
    }
    #[doc = "LTC PKHA B 55 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_55(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0adcusize) as _) }
    }
    #[doc = "LTC PKHA B3 8 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb3_8(self) -> crate::common::Reg<regs::Ltc0Pkb38, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ae0usize) as _) }
    }
    #[doc = "LTC PKHA B 56 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_56(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ae0usize) as _) }
    }
    #[doc = "LTC PKHA B3 9 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb3_9(self) -> crate::common::Reg<regs::Ltc0Pkb39, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ae4usize) as _) }
    }
    #[doc = "LTC PKHA B 57 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_57(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ae4usize) as _) }
    }
    #[doc = "LTC PKHA B3 10 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb3_10(self) -> crate::common::Reg<regs::Ltc0Pkb310, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ae8usize) as _) }
    }
    #[doc = "LTC PKHA B 58 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_58(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ae8usize) as _) }
    }
    #[doc = "LTC PKHA B3 11 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb3_11(self) -> crate::common::Reg<regs::Ltc0Pkb311, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0aecusize) as _) }
    }
    #[doc = "LTC PKHA B 59 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_59(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0aecusize) as _) }
    }
    #[doc = "LTC PKHA B3 12 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb3_12(self) -> crate::common::Reg<regs::Ltc0Pkb312, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0af0usize) as _) }
    }
    #[doc = "LTC PKHA B 60 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_60(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0af0usize) as _) }
    }
    #[doc = "LTC PKHA B3 13 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb3_13(self) -> crate::common::Reg<regs::Ltc0Pkb313, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0af4usize) as _) }
    }
    #[doc = "LTC PKHA B 61 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_61(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0af4usize) as _) }
    }
    #[doc = "LTC PKHA B3 14 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb3_14(self) -> crate::common::Reg<regs::Ltc0Pkb314, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0af8usize) as _) }
    }
    #[doc = "LTC PKHA B 62 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_62(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0af8usize) as _) }
    }
    #[doc = "LTC PKHA B3 15 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb3_15(self) -> crate::common::Reg<regs::Ltc0Pkb315, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0afcusize) as _) }
    }
    #[doc = "LTC PKHA B 63 Register."]
    #[inline(always)]
    pub const fn ltc0_pkb_63(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0afcusize) as _) }
    }
    #[doc = "LTC PKHA N0 0 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn0_0(self) -> crate::common::Reg<regs::Ltc0Pkn00, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c00usize) as _) }
    }
    #[doc = "LTC PKHA N 0 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_0(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c00usize) as _) }
    }
    #[doc = "LTC PKHA N0 1 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn0_1(self) -> crate::common::Reg<regs::Ltc0Pkn01, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c04usize) as _) }
    }
    #[doc = "LTC PKHA N 1 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_1(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c04usize) as _) }
    }
    #[doc = "LTC PKHA N0 2 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn0_2(self) -> crate::common::Reg<regs::Ltc0Pkn02, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c08usize) as _) }
    }
    #[doc = "LTC PKHA N 2 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_2(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c08usize) as _) }
    }
    #[doc = "LTC PKHA N0 3 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn0_3(self) -> crate::common::Reg<regs::Ltc0Pkn03, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c0cusize) as _) }
    }
    #[doc = "LTC PKHA N 3 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_3(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c0cusize) as _) }
    }
    #[doc = "LTC PKHA N0 4 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn0_4(self) -> crate::common::Reg<regs::Ltc0Pkn04, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c10usize) as _) }
    }
    #[doc = "LTC PKHA N 4 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_4(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c10usize) as _) }
    }
    #[doc = "LTC PKHA N0 5 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn0_5(self) -> crate::common::Reg<regs::Ltc0Pkn05, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c14usize) as _) }
    }
    #[doc = "LTC PKHA N 5 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_5(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c14usize) as _) }
    }
    #[doc = "LTC PKHA N0 6 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn0_6(self) -> crate::common::Reg<regs::Ltc0Pkn06, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c18usize) as _) }
    }
    #[doc = "LTC PKHA N 6 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_6(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c18usize) as _) }
    }
    #[doc = "LTC PKHA N0 7 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn0_7(self) -> crate::common::Reg<regs::Ltc0Pkn07, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c1cusize) as _) }
    }
    #[doc = "LTC PKHA N 7 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_7(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c1cusize) as _) }
    }
    #[doc = "LTC PKHA N0 8 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn0_8(self) -> crate::common::Reg<regs::Ltc0Pkn08, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c20usize) as _) }
    }
    #[doc = "LTC PKHA N 8 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_8(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c20usize) as _) }
    }
    #[doc = "LTC PKHA N0 9 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn0_9(self) -> crate::common::Reg<regs::Ltc0Pkn09, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c24usize) as _) }
    }
    #[doc = "LTC PKHA N 9 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_9(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c24usize) as _) }
    }
    #[doc = "LTC PKHA N0 10 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn0_10(self) -> crate::common::Reg<regs::Ltc0Pkn010, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c28usize) as _) }
    }
    #[doc = "LTC PKHA N 10 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_10(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c28usize) as _) }
    }
    #[doc = "LTC PKHA N0 11 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn0_11(self) -> crate::common::Reg<regs::Ltc0Pkn011, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c2cusize) as _) }
    }
    #[doc = "LTC PKHA N 11 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_11(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c2cusize) as _) }
    }
    #[doc = "LTC PKHA N0 12 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn0_12(self) -> crate::common::Reg<regs::Ltc0Pkn012, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c30usize) as _) }
    }
    #[doc = "LTC PKHA N 12 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_12(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c30usize) as _) }
    }
    #[doc = "LTC PKHA N0 13 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn0_13(self) -> crate::common::Reg<regs::Ltc0Pkn013, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c34usize) as _) }
    }
    #[doc = "LTC PKHA N 13 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_13(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c34usize) as _) }
    }
    #[doc = "LTC PKHA N0 14 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn0_14(self) -> crate::common::Reg<regs::Ltc0Pkn014, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c38usize) as _) }
    }
    #[doc = "LTC PKHA N 14 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_14(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c38usize) as _) }
    }
    #[doc = "LTC PKHA N0 15 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn0_15(self) -> crate::common::Reg<regs::Ltc0Pkn015, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c3cusize) as _) }
    }
    #[doc = "LTC PKHA N 15 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_15(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c3cusize) as _) }
    }
    #[doc = "LTC PKHA N1 0 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn1_0(self) -> crate::common::Reg<regs::Ltc0Pkn10, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c40usize) as _) }
    }
    #[doc = "LTC PKHA N 16 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_16(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c40usize) as _) }
    }
    #[doc = "LTC PKHA N1 1 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn1_1(self) -> crate::common::Reg<regs::Ltc0Pkn11, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c44usize) as _) }
    }
    #[doc = "LTC PKHA N 17 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_17(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c44usize) as _) }
    }
    #[doc = "LTC PKHA N1 2 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn1_2(self) -> crate::common::Reg<regs::Ltc0Pkn12, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c48usize) as _) }
    }
    #[doc = "LTC PKHA N 18 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_18(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c48usize) as _) }
    }
    #[doc = "LTC PKHA N1 3 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn1_3(self) -> crate::common::Reg<regs::Ltc0Pkn13, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c4cusize) as _) }
    }
    #[doc = "LTC PKHA N 19 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_19(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c4cusize) as _) }
    }
    #[doc = "LTC PKHA N1 4 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn1_4(self) -> crate::common::Reg<regs::Ltc0Pkn14, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c50usize) as _) }
    }
    #[doc = "LTC PKHA N 20 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_20(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c50usize) as _) }
    }
    #[doc = "LTC PKHA N1 5 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn1_5(self) -> crate::common::Reg<regs::Ltc0Pkn15, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c54usize) as _) }
    }
    #[doc = "LTC PKHA N 21 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_21(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c54usize) as _) }
    }
    #[doc = "LTC PKHA N1 6 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn1_6(self) -> crate::common::Reg<regs::Ltc0Pkn16, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c58usize) as _) }
    }
    #[doc = "LTC PKHA N 22 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_22(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c58usize) as _) }
    }
    #[doc = "LTC PKHA N1 7 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn1_7(self) -> crate::common::Reg<regs::Ltc0Pkn17, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c5cusize) as _) }
    }
    #[doc = "LTC PKHA N 23 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_23(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c5cusize) as _) }
    }
    #[doc = "LTC PKHA N1 8 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn1_8(self) -> crate::common::Reg<regs::Ltc0Pkn18, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c60usize) as _) }
    }
    #[doc = "LTC PKHA N 24 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_24(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c60usize) as _) }
    }
    #[doc = "LTC PKHA N1 9 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn1_9(self) -> crate::common::Reg<regs::Ltc0Pkn19, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c64usize) as _) }
    }
    #[doc = "LTC PKHA N 25 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_25(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c64usize) as _) }
    }
    #[doc = "LTC PKHA N1 10 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn1_10(self) -> crate::common::Reg<regs::Ltc0Pkn110, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c68usize) as _) }
    }
    #[doc = "LTC PKHA N 26 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_26(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c68usize) as _) }
    }
    #[doc = "LTC PKHA N1 11 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn1_11(self) -> crate::common::Reg<regs::Ltc0Pkn111, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c6cusize) as _) }
    }
    #[doc = "LTC PKHA N 27 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_27(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c6cusize) as _) }
    }
    #[doc = "LTC PKHA N1 12 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn1_12(self) -> crate::common::Reg<regs::Ltc0Pkn112, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c70usize) as _) }
    }
    #[doc = "LTC PKHA N 28 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_28(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c70usize) as _) }
    }
    #[doc = "LTC PKHA N1 13 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn1_13(self) -> crate::common::Reg<regs::Ltc0Pkn113, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c74usize) as _) }
    }
    #[doc = "LTC PKHA N 29 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_29(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c74usize) as _) }
    }
    #[doc = "LTC PKHA N1 14 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn1_14(self) -> crate::common::Reg<regs::Ltc0Pkn114, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c78usize) as _) }
    }
    #[doc = "LTC PKHA N 30 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_30(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c78usize) as _) }
    }
    #[doc = "LTC PKHA N1 15 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn1_15(self) -> crate::common::Reg<regs::Ltc0Pkn115, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c7cusize) as _) }
    }
    #[doc = "LTC PKHA N 31 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_31(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c7cusize) as _) }
    }
    #[doc = "LTC PKHA N2 0 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn2_0(self) -> crate::common::Reg<regs::Ltc0Pkn20, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c80usize) as _) }
    }
    #[doc = "LTC PKHA N 32 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_32(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c80usize) as _) }
    }
    #[doc = "LTC PKHA N2 1 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn2_1(self) -> crate::common::Reg<regs::Ltc0Pkn21, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c84usize) as _) }
    }
    #[doc = "LTC PKHA N 33 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_33(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c84usize) as _) }
    }
    #[doc = "LTC PKHA N2 2 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn2_2(self) -> crate::common::Reg<regs::Ltc0Pkn22, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c88usize) as _) }
    }
    #[doc = "LTC PKHA N 34 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_34(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c88usize) as _) }
    }
    #[doc = "LTC PKHA N2 3 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn2_3(self) -> crate::common::Reg<regs::Ltc0Pkn23, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c8cusize) as _) }
    }
    #[doc = "LTC PKHA N 35 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_35(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c8cusize) as _) }
    }
    #[doc = "LTC PKHA N2 4 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn2_4(self) -> crate::common::Reg<regs::Ltc0Pkn24, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c90usize) as _) }
    }
    #[doc = "LTC PKHA N 36 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_36(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c90usize) as _) }
    }
    #[doc = "LTC PKHA N2 5 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn2_5(self) -> crate::common::Reg<regs::Ltc0Pkn25, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c94usize) as _) }
    }
    #[doc = "LTC PKHA N 37 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_37(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c94usize) as _) }
    }
    #[doc = "LTC PKHA N2 6 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn2_6(self) -> crate::common::Reg<regs::Ltc0Pkn26, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c98usize) as _) }
    }
    #[doc = "LTC PKHA N 38 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_38(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c98usize) as _) }
    }
    #[doc = "LTC PKHA N2 7 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn2_7(self) -> crate::common::Reg<regs::Ltc0Pkn27, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c9cusize) as _) }
    }
    #[doc = "LTC PKHA N 39 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_39(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c9cusize) as _) }
    }
    #[doc = "LTC PKHA N2 8 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn2_8(self) -> crate::common::Reg<regs::Ltc0Pkn28, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ca0usize) as _) }
    }
    #[doc = "LTC PKHA N 40 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_40(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ca0usize) as _) }
    }
    #[doc = "LTC PKHA N2 9 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn2_9(self) -> crate::common::Reg<regs::Ltc0Pkn29, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ca4usize) as _) }
    }
    #[doc = "LTC PKHA N 41 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_41(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ca4usize) as _) }
    }
    #[doc = "LTC PKHA N2 10 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn2_10(self) -> crate::common::Reg<regs::Ltc0Pkn210, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ca8usize) as _) }
    }
    #[doc = "LTC PKHA N 42 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_42(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ca8usize) as _) }
    }
    #[doc = "LTC PKHA N2 11 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn2_11(self) -> crate::common::Reg<regs::Ltc0Pkn211, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cacusize) as _) }
    }
    #[doc = "LTC PKHA N 43 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_43(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cacusize) as _) }
    }
    #[doc = "LTC PKHA N2 12 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn2_12(self) -> crate::common::Reg<regs::Ltc0Pkn212, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cb0usize) as _) }
    }
    #[doc = "LTC PKHA N 44 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_44(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cb0usize) as _) }
    }
    #[doc = "LTC PKHA N2 13 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn2_13(self) -> crate::common::Reg<regs::Ltc0Pkn213, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cb4usize) as _) }
    }
    #[doc = "LTC PKHA N 45 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_45(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cb4usize) as _) }
    }
    #[doc = "LTC PKHA N2 14 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn2_14(self) -> crate::common::Reg<regs::Ltc0Pkn214, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cb8usize) as _) }
    }
    #[doc = "LTC PKHA N 46 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_46(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cb8usize) as _) }
    }
    #[doc = "LTC PKHA N2 15 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn2_15(self) -> crate::common::Reg<regs::Ltc0Pkn215, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cbcusize) as _) }
    }
    #[doc = "LTC PKHA N 47 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_47(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cbcusize) as _) }
    }
    #[doc = "LTC PKHA N3 0 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn3_0(self) -> crate::common::Reg<regs::Ltc0Pkn30, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cc0usize) as _) }
    }
    #[doc = "LTC PKHA N 48 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_48(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cc0usize) as _) }
    }
    #[doc = "LTC PKHA N3 1 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn3_1(self) -> crate::common::Reg<regs::Ltc0Pkn31, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cc4usize) as _) }
    }
    #[doc = "LTC PKHA N 49 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_49(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cc4usize) as _) }
    }
    #[doc = "LTC PKHA N3 2 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn3_2(self) -> crate::common::Reg<regs::Ltc0Pkn32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cc8usize) as _) }
    }
    #[doc = "LTC PKHA N 50 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_50(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cc8usize) as _) }
    }
    #[doc = "LTC PKHA N3 3 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn3_3(self) -> crate::common::Reg<regs::Ltc0Pkn33, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cccusize) as _) }
    }
    #[doc = "LTC PKHA N 51 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_51(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cccusize) as _) }
    }
    #[doc = "LTC PKHA N3 4 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn3_4(self) -> crate::common::Reg<regs::Ltc0Pkn34, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cd0usize) as _) }
    }
    #[doc = "LTC PKHA N 52 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_52(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cd0usize) as _) }
    }
    #[doc = "LTC PKHA N3 5 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn3_5(self) -> crate::common::Reg<regs::Ltc0Pkn35, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cd4usize) as _) }
    }
    #[doc = "LTC PKHA N 53 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_53(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cd4usize) as _) }
    }
    #[doc = "LTC PKHA N3 6 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn3_6(self) -> crate::common::Reg<regs::Ltc0Pkn36, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cd8usize) as _) }
    }
    #[doc = "LTC PKHA N 54 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_54(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cd8usize) as _) }
    }
    #[doc = "LTC PKHA N3 7 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn3_7(self) -> crate::common::Reg<regs::Ltc0Pkn37, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cdcusize) as _) }
    }
    #[doc = "LTC PKHA N 55 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_55(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cdcusize) as _) }
    }
    #[doc = "LTC PKHA N3 8 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn3_8(self) -> crate::common::Reg<regs::Ltc0Pkn38, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ce0usize) as _) }
    }
    #[doc = "LTC PKHA N 56 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_56(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ce0usize) as _) }
    }
    #[doc = "LTC PKHA N3 9 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn3_9(self) -> crate::common::Reg<regs::Ltc0Pkn39, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ce4usize) as _) }
    }
    #[doc = "LTC PKHA N 57 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_57(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ce4usize) as _) }
    }
    #[doc = "LTC PKHA N3 10 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn3_10(self) -> crate::common::Reg<regs::Ltc0Pkn310, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ce8usize) as _) }
    }
    #[doc = "LTC PKHA N 58 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_58(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ce8usize) as _) }
    }
    #[doc = "LTC PKHA N3 11 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn3_11(self) -> crate::common::Reg<regs::Ltc0Pkn311, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cecusize) as _) }
    }
    #[doc = "LTC PKHA N 59 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_59(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cecusize) as _) }
    }
    #[doc = "LTC PKHA N3 12 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn3_12(self) -> crate::common::Reg<regs::Ltc0Pkn312, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cf0usize) as _) }
    }
    #[doc = "LTC PKHA N 60 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_60(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cf0usize) as _) }
    }
    #[doc = "LTC PKHA N3 13 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn3_13(self) -> crate::common::Reg<regs::Ltc0Pkn313, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cf4usize) as _) }
    }
    #[doc = "LTC PKHA N 61 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_61(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cf4usize) as _) }
    }
    #[doc = "LTC PKHA N3 14 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn3_14(self) -> crate::common::Reg<regs::Ltc0Pkn314, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cf8usize) as _) }
    }
    #[doc = "LTC PKHA N 62 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_62(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cf8usize) as _) }
    }
    #[doc = "LTC PKHA N3 15 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn3_15(self) -> crate::common::Reg<regs::Ltc0Pkn315, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cfcusize) as _) }
    }
    #[doc = "LTC PKHA N 63 Register."]
    #[inline(always)]
    pub const fn ltc0_pkn_63(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cfcusize) as _) }
    }
    #[doc = "LTC PKHA E0 0 Register."]
    #[inline(always)]
    pub const fn ltc0_pke0_0(self) -> crate::common::Reg<regs::Ltc0Pke00, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e00usize) as _) }
    }
    #[doc = "LTC PKHA E 0 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_0(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e00usize) as _) }
    }
    #[doc = "LTC PKHA E0 1 Register."]
    #[inline(always)]
    pub const fn ltc0_pke0_1(self) -> crate::common::Reg<regs::Ltc0Pke01, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e04usize) as _) }
    }
    #[doc = "LTC PKHA E 1 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_1(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e04usize) as _) }
    }
    #[doc = "LTC PKHA E0 2 Register."]
    #[inline(always)]
    pub const fn ltc0_pke0_2(self) -> crate::common::Reg<regs::Ltc0Pke02, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e08usize) as _) }
    }
    #[doc = "LTC PKHA E 2 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_2(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e08usize) as _) }
    }
    #[doc = "LTC PKHA E0 3 Register."]
    #[inline(always)]
    pub const fn ltc0_pke0_3(self) -> crate::common::Reg<regs::Ltc0Pke03, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e0cusize) as _) }
    }
    #[doc = "LTC PKHA E 3 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_3(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e0cusize) as _) }
    }
    #[doc = "LTC PKHA E0 4 Register."]
    #[inline(always)]
    pub const fn ltc0_pke0_4(self) -> crate::common::Reg<regs::Ltc0Pke04, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e10usize) as _) }
    }
    #[doc = "LTC PKHA E 4 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_4(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e10usize) as _) }
    }
    #[doc = "LTC PKHA E0 5 Register."]
    #[inline(always)]
    pub const fn ltc0_pke0_5(self) -> crate::common::Reg<regs::Ltc0Pke05, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e14usize) as _) }
    }
    #[doc = "LTC PKHA E 5 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_5(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e14usize) as _) }
    }
    #[doc = "LTC PKHA E0 6 Register."]
    #[inline(always)]
    pub const fn ltc0_pke0_6(self) -> crate::common::Reg<regs::Ltc0Pke06, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e18usize) as _) }
    }
    #[doc = "LTC PKHA E 6 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_6(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e18usize) as _) }
    }
    #[doc = "LTC PKHA E0 7 Register."]
    #[inline(always)]
    pub const fn ltc0_pke0_7(self) -> crate::common::Reg<regs::Ltc0Pke07, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e1cusize) as _) }
    }
    #[doc = "LTC PKHA E 7 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_7(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e1cusize) as _) }
    }
    #[doc = "LTC PKHA E0 8 Register."]
    #[inline(always)]
    pub const fn ltc0_pke0_8(self) -> crate::common::Reg<regs::Ltc0Pke08, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e20usize) as _) }
    }
    #[doc = "LTC PKHA E 8 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_8(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e20usize) as _) }
    }
    #[doc = "LTC PKHA E0 9 Register."]
    #[inline(always)]
    pub const fn ltc0_pke0_9(self) -> crate::common::Reg<regs::Ltc0Pke09, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e24usize) as _) }
    }
    #[doc = "LTC PKHA E 9 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_9(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e24usize) as _) }
    }
    #[doc = "LTC PKHA E0 10 Register."]
    #[inline(always)]
    pub const fn ltc0_pke0_10(self) -> crate::common::Reg<regs::Ltc0Pke010, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e28usize) as _) }
    }
    #[doc = "LTC PKHA E 10 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_10(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e28usize) as _) }
    }
    #[doc = "LTC PKHA E0 11 Register."]
    #[inline(always)]
    pub const fn ltc0_pke0_11(self) -> crate::common::Reg<regs::Ltc0Pke011, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e2cusize) as _) }
    }
    #[doc = "LTC PKHA E 11 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_11(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e2cusize) as _) }
    }
    #[doc = "LTC PKHA E0 12 Register."]
    #[inline(always)]
    pub const fn ltc0_pke0_12(self) -> crate::common::Reg<regs::Ltc0Pke012, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e30usize) as _) }
    }
    #[doc = "LTC PKHA E 12 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_12(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e30usize) as _) }
    }
    #[doc = "LTC PKHA E0 13 Register."]
    #[inline(always)]
    pub const fn ltc0_pke0_13(self) -> crate::common::Reg<regs::Ltc0Pke013, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e34usize) as _) }
    }
    #[doc = "LTC PKHA E 13 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_13(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e34usize) as _) }
    }
    #[doc = "LTC PKHA E0 14 Register."]
    #[inline(always)]
    pub const fn ltc0_pke0_14(self) -> crate::common::Reg<regs::Ltc0Pke014, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e38usize) as _) }
    }
    #[doc = "LTC PKHA E 14 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_14(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e38usize) as _) }
    }
    #[doc = "LTC PKHA E0 15 Register."]
    #[inline(always)]
    pub const fn ltc0_pke0_15(self) -> crate::common::Reg<regs::Ltc0Pke015, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e3cusize) as _) }
    }
    #[doc = "LTC PKHA E 15 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_15(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e3cusize) as _) }
    }
    #[doc = "LTC PKHA E1 0 Register."]
    #[inline(always)]
    pub const fn ltc0_pke1_0(self) -> crate::common::Reg<regs::Ltc0Pke10, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e40usize) as _) }
    }
    #[doc = "LTC PKHA E 16 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_16(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e40usize) as _) }
    }
    #[doc = "LTC PKHA E1 1 Register."]
    #[inline(always)]
    pub const fn ltc0_pke1_1(self) -> crate::common::Reg<regs::Ltc0Pke11, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e44usize) as _) }
    }
    #[doc = "LTC PKHA E 17 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_17(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e44usize) as _) }
    }
    #[doc = "LTC PKHA E1 2 Register."]
    #[inline(always)]
    pub const fn ltc0_pke1_2(self) -> crate::common::Reg<regs::Ltc0Pke12, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e48usize) as _) }
    }
    #[doc = "LTC PKHA E 18 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_18(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e48usize) as _) }
    }
    #[doc = "LTC PKHA E1 3 Register."]
    #[inline(always)]
    pub const fn ltc0_pke1_3(self) -> crate::common::Reg<regs::Ltc0Pke13, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e4cusize) as _) }
    }
    #[doc = "LTC PKHA E 19 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_19(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e4cusize) as _) }
    }
    #[doc = "LTC PKHA E1 4 Register."]
    #[inline(always)]
    pub const fn ltc0_pke1_4(self) -> crate::common::Reg<regs::Ltc0Pke14, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e50usize) as _) }
    }
    #[doc = "LTC PKHA E 20 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_20(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e50usize) as _) }
    }
    #[doc = "LTC PKHA E1 5 Register."]
    #[inline(always)]
    pub const fn ltc0_pke1_5(self) -> crate::common::Reg<regs::Ltc0Pke15, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e54usize) as _) }
    }
    #[doc = "LTC PKHA E 21 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_21(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e54usize) as _) }
    }
    #[doc = "LTC PKHA E1 6 Register."]
    #[inline(always)]
    pub const fn ltc0_pke1_6(self) -> crate::common::Reg<regs::Ltc0Pke16, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e58usize) as _) }
    }
    #[doc = "LTC PKHA E 22 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_22(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e58usize) as _) }
    }
    #[doc = "LTC PKHA E1 7 Register."]
    #[inline(always)]
    pub const fn ltc0_pke1_7(self) -> crate::common::Reg<regs::Ltc0Pke17, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e5cusize) as _) }
    }
    #[doc = "LTC PKHA E 23 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_23(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e5cusize) as _) }
    }
    #[doc = "LTC PKHA E1 8 Register."]
    #[inline(always)]
    pub const fn ltc0_pke1_8(self) -> crate::common::Reg<regs::Ltc0Pke18, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e60usize) as _) }
    }
    #[doc = "LTC PKHA E 24 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_24(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e60usize) as _) }
    }
    #[doc = "LTC PKHA E1 9 Register."]
    #[inline(always)]
    pub const fn ltc0_pke1_9(self) -> crate::common::Reg<regs::Ltc0Pke19, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e64usize) as _) }
    }
    #[doc = "LTC PKHA E 25 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_25(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e64usize) as _) }
    }
    #[doc = "LTC PKHA E1 10 Register."]
    #[inline(always)]
    pub const fn ltc0_pke1_10(self) -> crate::common::Reg<regs::Ltc0Pke110, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e68usize) as _) }
    }
    #[doc = "LTC PKHA E 26 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_26(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e68usize) as _) }
    }
    #[doc = "LTC PKHA E1 11 Register."]
    #[inline(always)]
    pub const fn ltc0_pke1_11(self) -> crate::common::Reg<regs::Ltc0Pke111, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e6cusize) as _) }
    }
    #[doc = "LTC PKHA E 27 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_27(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e6cusize) as _) }
    }
    #[doc = "LTC PKHA E1 12 Register."]
    #[inline(always)]
    pub const fn ltc0_pke1_12(self) -> crate::common::Reg<regs::Ltc0Pke112, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e70usize) as _) }
    }
    #[doc = "LTC PKHA E 28 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_28(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e70usize) as _) }
    }
    #[doc = "LTC PKHA E1 13 Register."]
    #[inline(always)]
    pub const fn ltc0_pke1_13(self) -> crate::common::Reg<regs::Ltc0Pke113, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e74usize) as _) }
    }
    #[doc = "LTC PKHA E 29 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_29(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e74usize) as _) }
    }
    #[doc = "LTC PKHA E1 14 Register."]
    #[inline(always)]
    pub const fn ltc0_pke1_14(self) -> crate::common::Reg<regs::Ltc0Pke114, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e78usize) as _) }
    }
    #[doc = "LTC PKHA E 30 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_30(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e78usize) as _) }
    }
    #[doc = "LTC PKHA E1 15 Register."]
    #[inline(always)]
    pub const fn ltc0_pke1_15(self) -> crate::common::Reg<regs::Ltc0Pke115, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e7cusize) as _) }
    }
    #[doc = "LTC PKHA E 31 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_31(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e7cusize) as _) }
    }
    #[doc = "LTC PKHA E2 0 Register."]
    #[inline(always)]
    pub const fn ltc0_pke2_0(self) -> crate::common::Reg<regs::Ltc0Pke20, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e80usize) as _) }
    }
    #[doc = "LTC PKHA E 32 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_32(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e80usize) as _) }
    }
    #[doc = "LTC PKHA E2 1 Register."]
    #[inline(always)]
    pub const fn ltc0_pke2_1(self) -> crate::common::Reg<regs::Ltc0Pke21, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e84usize) as _) }
    }
    #[doc = "LTC PKHA E 33 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_33(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e84usize) as _) }
    }
    #[doc = "LTC PKHA E2 2 Register."]
    #[inline(always)]
    pub const fn ltc0_pke2_2(self) -> crate::common::Reg<regs::Ltc0Pke22, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e88usize) as _) }
    }
    #[doc = "LTC PKHA E 34 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_34(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e88usize) as _) }
    }
    #[doc = "LTC PKHA E2 3 Register."]
    #[inline(always)]
    pub const fn ltc0_pke2_3(self) -> crate::common::Reg<regs::Ltc0Pke23, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e8cusize) as _) }
    }
    #[doc = "LTC PKHA E 35 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_35(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e8cusize) as _) }
    }
    #[doc = "LTC PKHA E2 4 Register."]
    #[inline(always)]
    pub const fn ltc0_pke2_4(self) -> crate::common::Reg<regs::Ltc0Pke24, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e90usize) as _) }
    }
    #[doc = "LTC PKHA E 36 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_36(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e90usize) as _) }
    }
    #[doc = "LTC PKHA E2 5 Register."]
    #[inline(always)]
    pub const fn ltc0_pke2_5(self) -> crate::common::Reg<regs::Ltc0Pke25, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e94usize) as _) }
    }
    #[doc = "LTC PKHA E 37 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_37(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e94usize) as _) }
    }
    #[doc = "LTC PKHA E2 6 Register."]
    #[inline(always)]
    pub const fn ltc0_pke2_6(self) -> crate::common::Reg<regs::Ltc0Pke26, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e98usize) as _) }
    }
    #[doc = "LTC PKHA E 38 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_38(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e98usize) as _) }
    }
    #[doc = "LTC PKHA E2 7 Register."]
    #[inline(always)]
    pub const fn ltc0_pke2_7(self) -> crate::common::Reg<regs::Ltc0Pke27, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e9cusize) as _) }
    }
    #[doc = "LTC PKHA E 39 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_39(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e9cusize) as _) }
    }
    #[doc = "LTC PKHA E2 8 Register."]
    #[inline(always)]
    pub const fn ltc0_pke2_8(self) -> crate::common::Reg<regs::Ltc0Pke28, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ea0usize) as _) }
    }
    #[doc = "LTC PKHA E 40 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_40(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ea0usize) as _) }
    }
    #[doc = "LTC PKHA E2 9 Register."]
    #[inline(always)]
    pub const fn ltc0_pke2_9(self) -> crate::common::Reg<regs::Ltc0Pke29, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ea4usize) as _) }
    }
    #[doc = "LTC PKHA E 41 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_41(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ea4usize) as _) }
    }
    #[doc = "LTC PKHA E2 10 Register."]
    #[inline(always)]
    pub const fn ltc0_pke2_10(self) -> crate::common::Reg<regs::Ltc0Pke210, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ea8usize) as _) }
    }
    #[doc = "LTC PKHA E 42 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_42(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ea8usize) as _) }
    }
    #[doc = "LTC PKHA E2 11 Register."]
    #[inline(always)]
    pub const fn ltc0_pke2_11(self) -> crate::common::Reg<regs::Ltc0Pke211, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0eacusize) as _) }
    }
    #[doc = "LTC PKHA E 43 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_43(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0eacusize) as _) }
    }
    #[doc = "LTC PKHA E2 12 Register."]
    #[inline(always)]
    pub const fn ltc0_pke2_12(self) -> crate::common::Reg<regs::Ltc0Pke212, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0eb0usize) as _) }
    }
    #[doc = "LTC PKHA E 44 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_44(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0eb0usize) as _) }
    }
    #[doc = "LTC PKHA E2 13 Register."]
    #[inline(always)]
    pub const fn ltc0_pke2_13(self) -> crate::common::Reg<regs::Ltc0Pke213, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0eb4usize) as _) }
    }
    #[doc = "LTC PKHA E 45 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_45(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0eb4usize) as _) }
    }
    #[doc = "LTC PKHA E2 14 Register."]
    #[inline(always)]
    pub const fn ltc0_pke2_14(self) -> crate::common::Reg<regs::Ltc0Pke214, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0eb8usize) as _) }
    }
    #[doc = "LTC PKHA E 46 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_46(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0eb8usize) as _) }
    }
    #[doc = "LTC PKHA E2 15 Register."]
    #[inline(always)]
    pub const fn ltc0_pke2_15(self) -> crate::common::Reg<regs::Ltc0Pke215, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ebcusize) as _) }
    }
    #[doc = "LTC PKHA E 47 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_47(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ebcusize) as _) }
    }
    #[doc = "LTC PKHA E3 0 Register."]
    #[inline(always)]
    pub const fn ltc0_pke3_0(self) -> crate::common::Reg<regs::Ltc0Pke30, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ec0usize) as _) }
    }
    #[doc = "LTC PKHA E 48 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_48(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ec0usize) as _) }
    }
    #[doc = "LTC PKHA E3 1 Register."]
    #[inline(always)]
    pub const fn ltc0_pke3_1(self) -> crate::common::Reg<regs::Ltc0Pke31, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ec4usize) as _) }
    }
    #[doc = "LTC PKHA E 49 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_49(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ec4usize) as _) }
    }
    #[doc = "LTC PKHA E3 2 Register."]
    #[inline(always)]
    pub const fn ltc0_pke3_2(self) -> crate::common::Reg<regs::Ltc0Pke32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ec8usize) as _) }
    }
    #[doc = "LTC PKHA E 50 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_50(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ec8usize) as _) }
    }
    #[doc = "LTC PKHA E3 3 Register."]
    #[inline(always)]
    pub const fn ltc0_pke3_3(self) -> crate::common::Reg<regs::Ltc0Pke33, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0eccusize) as _) }
    }
    #[doc = "LTC PKHA E 51 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_51(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0eccusize) as _) }
    }
    #[doc = "LTC PKHA E3 4 Register."]
    #[inline(always)]
    pub const fn ltc0_pke3_4(self) -> crate::common::Reg<regs::Ltc0Pke34, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ed0usize) as _) }
    }
    #[doc = "LTC PKHA E 52 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_52(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ed0usize) as _) }
    }
    #[doc = "LTC PKHA E3 5 Register."]
    #[inline(always)]
    pub const fn ltc0_pke3_5(self) -> crate::common::Reg<regs::Ltc0Pke35, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ed4usize) as _) }
    }
    #[doc = "LTC PKHA E 53 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_53(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ed4usize) as _) }
    }
    #[doc = "LTC PKHA E3 6 Register."]
    #[inline(always)]
    pub const fn ltc0_pke3_6(self) -> crate::common::Reg<regs::Ltc0Pke36, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ed8usize) as _) }
    }
    #[doc = "LTC PKHA E 54 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_54(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ed8usize) as _) }
    }
    #[doc = "LTC PKHA E3 7 Register."]
    #[inline(always)]
    pub const fn ltc0_pke3_7(self) -> crate::common::Reg<regs::Ltc0Pke37, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0edcusize) as _) }
    }
    #[doc = "LTC PKHA E 55 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_55(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0edcusize) as _) }
    }
    #[doc = "LTC PKHA E3 8 Register."]
    #[inline(always)]
    pub const fn ltc0_pke3_8(self) -> crate::common::Reg<regs::Ltc0Pke38, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ee0usize) as _) }
    }
    #[doc = "LTC PKHA E 56 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_56(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ee0usize) as _) }
    }
    #[doc = "LTC PKHA E3 9 Register."]
    #[inline(always)]
    pub const fn ltc0_pke3_9(self) -> crate::common::Reg<regs::Ltc0Pke39, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ee4usize) as _) }
    }
    #[doc = "LTC PKHA E 57 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_57(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ee4usize) as _) }
    }
    #[doc = "LTC PKHA E3 10 Register."]
    #[inline(always)]
    pub const fn ltc0_pke3_10(self) -> crate::common::Reg<regs::Ltc0Pke310, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ee8usize) as _) }
    }
    #[doc = "LTC PKHA E 58 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_58(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ee8usize) as _) }
    }
    #[doc = "LTC PKHA E3 11 Register."]
    #[inline(always)]
    pub const fn ltc0_pke3_11(self) -> crate::common::Reg<regs::Ltc0Pke311, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0eecusize) as _) }
    }
    #[doc = "LTC PKHA E 59 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_59(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0eecusize) as _) }
    }
    #[doc = "LTC PKHA E3 12 Register."]
    #[inline(always)]
    pub const fn ltc0_pke3_12(self) -> crate::common::Reg<regs::Ltc0Pke312, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ef0usize) as _) }
    }
    #[doc = "LTC PKHA E 60 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_60(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ef0usize) as _) }
    }
    #[doc = "LTC PKHA E3 13 Register."]
    #[inline(always)]
    pub const fn ltc0_pke3_13(self) -> crate::common::Reg<regs::Ltc0Pke313, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ef4usize) as _) }
    }
    #[doc = "LTC PKHA E 61 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_61(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ef4usize) as _) }
    }
    #[doc = "LTC PKHA E3 14 Register."]
    #[inline(always)]
    pub const fn ltc0_pke3_14(self) -> crate::common::Reg<regs::Ltc0Pke314, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ef8usize) as _) }
    }
    #[doc = "LTC PKHA E 62 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_62(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ef8usize) as _) }
    }
    #[doc = "LTC PKHA E3 15 Register."]
    #[inline(always)]
    pub const fn ltc0_pke3_15(self) -> crate::common::Reg<regs::Ltc0Pke315, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0efcusize) as _) }
    }
    #[doc = "LTC PKHA E 63 Register."]
    #[inline(always)]
    pub const fn ltc0_pke_63(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0efcusize) as _) }
    }
}
pub mod regs;
pub mod vals;
