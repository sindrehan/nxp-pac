#[doc = "TRNG0."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng {
    ptr: *mut u8,
}
unsafe impl Send for Trng {}
unsafe impl Sync for Trng {}
impl Trng {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "TRNG0 Miscellaneous Control Register."]
    #[inline(always)]
    pub const fn trng0_mctl(self) -> crate::common::Reg<regs::Trng0Mctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "TRNG0 Statistical Check Miscellaneous Register."]
    #[inline(always)]
    pub const fn trng0_scmisc(self) -> crate::common::Reg<regs::Trng0Scmisc, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "TRNG0 Poker Range Register."]
    #[inline(always)]
    pub const fn trng0_pkrrng(self) -> crate::common::Reg<regs::Trng0Pkrrng, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "TRNG0 Poker Maximum Limit Register."]
    #[inline(always)]
    pub const fn trng0_pkrmax(self) -> crate::common::Reg<regs::Trng0Pkrmax, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "TRNG0 Poker Square Calculation Result Register."]
    #[inline(always)]
    pub const fn trng0_pkrsq(self) -> crate::common::Reg<regs::Trng0Pkrsq, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "TRNG0 Seed Control Register."]
    #[inline(always)]
    pub const fn trng0_sdctl(self) -> crate::common::Reg<regs::Trng0Sdctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "TRNG0 Sparse Bit Limit Register."]
    #[inline(always)]
    pub const fn trng0_sblim(self) -> crate::common::Reg<regs::Trng0Sblim, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "TRNG0 Total Samples Register."]
    #[inline(always)]
    pub const fn trng0_totsam(self) -> crate::common::Reg<regs::Trng0Totsam, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "TRNG0 Frequency Count Minimum Limit Register."]
    #[inline(always)]
    pub const fn trng0_frqmin(self) -> crate::common::Reg<regs::Trng0Frqmin, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "TRNG0 Frequency Count Register."]
    #[inline(always)]
    pub const fn trng0_frqcnt(self) -> crate::common::Reg<regs::Trng0Frqcnt, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "TRNG0 Frequency Count Maximum Limit Register."]
    #[inline(always)]
    pub const fn trng0_frqmax(self) -> crate::common::Reg<regs::Trng0Frqmax, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "TRNG0 Statistical Check Monobit Count Register."]
    #[inline(always)]
    pub const fn trng0_scmc(self) -> crate::common::Reg<regs::Trng0Scmc, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "TRNG0 Statistical Check Monobit Limit Register."]
    #[inline(always)]
    pub const fn trng0_scml(self) -> crate::common::Reg<regs::Trng0Scml, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "TRNG0 Statistical Check Run Length 1 Count Register."]
    #[inline(always)]
    pub const fn trng0_scr1c(self) -> crate::common::Reg<regs::Trng0Scr1c, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "TRNG0 Statistical Check Run Length 1 Limit Register."]
    #[inline(always)]
    pub const fn trng0_scr1l(self) -> crate::common::Reg<regs::Trng0Scr1l, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "TRNG0 Statistical Check Run Length 2 Count Register."]
    #[inline(always)]
    pub const fn trng0_scr2c(self) -> crate::common::Reg<regs::Trng0Scr2c, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "TRNG0 Statistical Check Run Length 2 Limit Register."]
    #[inline(always)]
    pub const fn trng0_scr2l(self) -> crate::common::Reg<regs::Trng0Scr2l, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "TRNG0 Statistical Check Run Length 3 Count Register."]
    #[inline(always)]
    pub const fn trng0_scr3c(self) -> crate::common::Reg<regs::Trng0Scr3c, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "TRNG0 Statistical Check Run Length 3 Limit Register."]
    #[inline(always)]
    pub const fn trng0_scr3l(self) -> crate::common::Reg<regs::Trng0Scr3l, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "TRNG0 Statistical Check Run Length 4 Count Register."]
    #[inline(always)]
    pub const fn trng0_scr4c(self) -> crate::common::Reg<regs::Trng0Scr4c, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "TRNG0 Statistical Check Run Length 4 Limit Register."]
    #[inline(always)]
    pub const fn trng0_scr4l(self) -> crate::common::Reg<regs::Trng0Scr4l, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "TRNG0 Statistical Check Run Length 5 Count Register."]
    #[inline(always)]
    pub const fn trng0_scr5c(self) -> crate::common::Reg<regs::Trng0Scr5c, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "TRNG0 Statistical Check Run Length 5 Limit Register."]
    #[inline(always)]
    pub const fn trng0_scr5l(self) -> crate::common::Reg<regs::Trng0Scr5l, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "TRNG0 Statistical Check Run Length 6+ Count Register."]
    #[inline(always)]
    pub const fn trng0_scr6pc(self) -> crate::common::Reg<regs::Trng0Scr6pc, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "TRNG0 Statistical Check Run Length 6+ Limit Register."]
    #[inline(always)]
    pub const fn trng0_scr6pl(self) -> crate::common::Reg<regs::Trng0Scr6pl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "TRNG0 Status Register."]
    #[inline(always)]
    pub const fn trng0_status(self) -> crate::common::Reg<regs::Trng0Status, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
    #[doc = "RNG TRNG Entropy Read Register."]
    #[inline(always)]
    pub const fn trng0_ent0(self) -> crate::common::Reg<regs::Trng0Ent0, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "RNG TRNG Entropy Read Register."]
    #[inline(always)]
    pub const fn trng0_ent1(self) -> crate::common::Reg<regs::Trng0Ent1, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "RNG TRNG Entropy Read Register."]
    #[inline(always)]
    pub const fn trng0_ent2(self) -> crate::common::Reg<regs::Trng0Ent2, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x48usize) as _) }
    }
    #[doc = "RNG TRNG Entropy Read Register."]
    #[inline(always)]
    pub const fn trng0_ent3(self) -> crate::common::Reg<regs::Trng0Ent3, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x4cusize) as _) }
    }
    #[doc = "RNG TRNG Entropy Read Register."]
    #[inline(always)]
    pub const fn trng0_ent4(self) -> crate::common::Reg<regs::Trng0Ent4, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize) as _) }
    }
    #[doc = "RNG TRNG Entropy Read Register."]
    #[inline(always)]
    pub const fn trng0_ent5(self) -> crate::common::Reg<regs::Trng0Ent5, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x54usize) as _) }
    }
    #[doc = "RNG TRNG Entropy Read Register."]
    #[inline(always)]
    pub const fn trng0_ent6(self) -> crate::common::Reg<regs::Trng0Ent6, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x58usize) as _) }
    }
    #[doc = "RNG TRNG Entropy Read Register."]
    #[inline(always)]
    pub const fn trng0_ent7(self) -> crate::common::Reg<regs::Trng0Ent7, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x5cusize) as _) }
    }
    #[doc = "RNG TRNG Entropy Read Register."]
    #[inline(always)]
    pub const fn trng0_ent8(self) -> crate::common::Reg<regs::Trng0Ent8, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x60usize) as _) }
    }
    #[doc = "RNG TRNG Entropy Read Register."]
    #[inline(always)]
    pub const fn trng0_ent9(self) -> crate::common::Reg<regs::Trng0Ent9, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x64usize) as _) }
    }
    #[doc = "RNG TRNG Entropy Read Register."]
    #[inline(always)]
    pub const fn trng0_ent10(self) -> crate::common::Reg<regs::Trng0Ent10, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x68usize) as _) }
    }
    #[doc = "RNG TRNG Entropy Read Register."]
    #[inline(always)]
    pub const fn trng0_ent11(self) -> crate::common::Reg<regs::Trng0Ent11, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x6cusize) as _) }
    }
    #[doc = "RNG TRNG Entropy Read Register."]
    #[inline(always)]
    pub const fn trng0_ent12(self) -> crate::common::Reg<regs::Trng0Ent12, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x70usize) as _) }
    }
    #[doc = "RNG TRNG Entropy Read Register."]
    #[inline(always)]
    pub const fn trng0_ent13(self) -> crate::common::Reg<regs::Trng0Ent13, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x74usize) as _) }
    }
    #[doc = "RNG TRNG Entropy Read Register."]
    #[inline(always)]
    pub const fn trng0_ent14(self) -> crate::common::Reg<regs::Trng0Ent14, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x78usize) as _) }
    }
    #[doc = "RNG TRNG Entropy Read Register."]
    #[inline(always)]
    pub const fn trng0_ent15(self) -> crate::common::Reg<regs::Trng0Ent15, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x7cusize) as _) }
    }
    #[doc = "TRNG0 Statistical Check Poker Count 1 and 0 Register."]
    #[inline(always)]
    pub const fn trng0_pkrcnt10(self) -> crate::common::Reg<regs::Trng0Pkrcnt10, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x80usize) as _) }
    }
    #[doc = "TRNG0 Statistical Check Poker Count 3 and 2 Register."]
    #[inline(always)]
    pub const fn trng0_pkrcnt32(self) -> crate::common::Reg<regs::Trng0Pkrcnt32, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x84usize) as _) }
    }
    #[doc = "TRNG0 Statistical Check Poker Count 5 and 4 Register."]
    #[inline(always)]
    pub const fn trng0_pkrcnt54(self) -> crate::common::Reg<regs::Trng0Pkrcnt54, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x88usize) as _) }
    }
    #[doc = "TRNG0 Statistical Check Poker Count 7 and 6 Register."]
    #[inline(always)]
    pub const fn trng0_pkrcnt76(self) -> crate::common::Reg<regs::Trng0Pkrcnt76, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x8cusize) as _) }
    }
    #[doc = "TRNG0 Statistical Check Poker Count 9 and 8 Register."]
    #[inline(always)]
    pub const fn trng0_pkrcnt98(self) -> crate::common::Reg<regs::Trng0Pkrcnt98, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x90usize) as _) }
    }
    #[doc = "TRNG0 Statistical Check Poker Count B and A Register."]
    #[inline(always)]
    pub const fn trng0_pkrcntba(self) -> crate::common::Reg<regs::Trng0Pkrcntba, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x94usize) as _) }
    }
    #[doc = "TRNG0 Statistical Check Poker Count D and C Register."]
    #[inline(always)]
    pub const fn trng0_pkrcntdc(self) -> crate::common::Reg<regs::Trng0Pkrcntdc, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x98usize) as _) }
    }
    #[doc = "TRNG0 Statistical Check Poker Count F and E Register."]
    #[inline(always)]
    pub const fn trng0_pkrcntfe(self) -> crate::common::Reg<regs::Trng0Pkrcntfe, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x9cusize) as _) }
    }
    #[doc = "TRNG0 Security Configuration Register."]
    #[inline(always)]
    pub const fn trng0_sec_cfg(self) -> crate::common::Reg<regs::Trng0SecCfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xa0usize) as _) }
    }
    #[doc = "TRNG0 Interrupt Control Register."]
    #[inline(always)]
    pub const fn trng0_int_ctrl(self) -> crate::common::Reg<regs::Trng0IntCtrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xa4usize) as _) }
    }
    #[doc = "TRNG0 Mask Register."]
    #[inline(always)]
    pub const fn trng0_int_mask(self) -> crate::common::Reg<regs::Trng0IntMask, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xa8usize) as _) }
    }
    #[doc = "TRNG0 Interrupt Status Register."]
    #[inline(always)]
    pub const fn trng0_int_status(
        self,
    ) -> crate::common::Reg<regs::Trng0IntStatus, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xacusize) as _) }
    }
    #[doc = "TRNG0 Version ID Register (MS)."]
    #[inline(always)]
    pub const fn trng0_vid1(self) -> crate::common::Reg<regs::Trng0Vid1, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xf0usize) as _) }
    }
    #[doc = "TRNG0 Version ID Register (LS)."]
    #[inline(always)]
    pub const fn trng0_vid2(self) -> crate::common::Reg<regs::Trng0Vid2, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xf4usize) as _) }
    }
}
pub mod regs;
pub mod vals;
