#[doc = "QuadSPI."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Qspi {
    ptr: *mut u8,
}
unsafe impl Send for Qspi {}
unsafe impl Sync for Qspi {}
impl Qspi {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Module Configuration Register."]
    #[inline(always)]
    pub const fn mcr(self) -> crate::common::Reg<regs::Mcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "IP Configuration Register."]
    #[inline(always)]
    pub const fn ipcr(self) -> crate::common::Reg<regs::Ipcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Flash Configuration Register."]
    #[inline(always)]
    pub const fn flshcr(self) -> crate::common::Reg<regs::Flshcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Buffer0 Configuration Register."]
    #[inline(always)]
    pub const fn buf0cr(self) -> crate::common::Reg<regs::Buf0cr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Buffer1 Configuration Register."]
    #[inline(always)]
    pub const fn buf1cr(self) -> crate::common::Reg<regs::Buf1cr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Buffer2 Configuration Register."]
    #[inline(always)]
    pub const fn buf2cr(self) -> crate::common::Reg<regs::Buf2cr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "Buffer3 Configuration Register."]
    #[inline(always)]
    pub const fn buf3cr(self) -> crate::common::Reg<regs::Buf3cr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "Buffer Generic Configuration Register."]
    #[inline(always)]
    pub const fn bfgencr(self) -> crate::common::Reg<regs::Bfgencr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "SOC Configuration Register."]
    #[inline(always)]
    pub const fn soccr(self) -> crate::common::Reg<regs::Soccr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "Buffer0 Top Index Register."]
    #[inline(always)]
    pub const fn buf0ind(self) -> crate::common::Reg<regs::Buf0ind, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "Buffer1 Top Index Register."]
    #[inline(always)]
    pub const fn buf1ind(self) -> crate::common::Reg<regs::Buf1ind, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "Buffer2 Top Index Register."]
    #[inline(always)]
    pub const fn buf2ind(self) -> crate::common::Reg<regs::Buf2ind, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "Serial Flash Address Register."]
    #[inline(always)]
    pub const fn sfar(self) -> crate::common::Reg<regs::Sfar, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0100usize) as _) }
    }
    #[doc = "Serial Flash Address Configuration Register."]
    #[inline(always)]
    pub const fn sfacr(self) -> crate::common::Reg<regs::Sfacr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0104usize) as _) }
    }
    #[doc = "Sampling Register."]
    #[inline(always)]
    pub const fn smpr(self) -> crate::common::Reg<regs::Smpr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0108usize) as _) }
    }
    #[doc = "RX Buffer Status Register."]
    #[inline(always)]
    pub const fn rbsr(self) -> crate::common::Reg<regs::Rbsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x010cusize) as _) }
    }
    #[doc = "RX Buffer Control Register."]
    #[inline(always)]
    pub const fn rbct(self) -> crate::common::Reg<regs::Rbct, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0110usize) as _) }
    }
    #[doc = "TX Buffer Status Register."]
    #[inline(always)]
    pub const fn tbsr(self) -> crate::common::Reg<regs::Tbsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0150usize) as _) }
    }
    #[doc = "TX Buffer Data Register."]
    #[inline(always)]
    pub const fn tbdr(self) -> crate::common::Reg<regs::Tbdr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0154usize) as _) }
    }
    #[doc = "Tx Buffer Control Register."]
    #[inline(always)]
    pub const fn tbct(self) -> crate::common::Reg<regs::Tbct, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0158usize) as _) }
    }
    #[doc = "Status Register."]
    #[inline(always)]
    pub const fn sr(self) -> crate::common::Reg<regs::Sr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x015cusize) as _) }
    }
    #[doc = "Flag Register."]
    #[inline(always)]
    pub const fn fr(self) -> crate::common::Reg<regs::Fr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0160usize) as _) }
    }
    #[doc = "Interrupt and DMA Request Select and Enable Register."]
    #[inline(always)]
    pub const fn rser(self) -> crate::common::Reg<regs::Rser, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0164usize) as _) }
    }
    #[doc = "Sequence Suspend Status Register."]
    #[inline(always)]
    pub const fn spndst(self) -> crate::common::Reg<regs::Spndst, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0168usize) as _) }
    }
    #[doc = "Sequence Pointer Clear Register."]
    #[inline(always)]
    pub const fn sptrclr(self) -> crate::common::Reg<regs::Sptrclr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x016cusize) as _) }
    }
    #[doc = "Serial Flash A1 Top Address."]
    #[inline(always)]
    pub const fn sfa1ad(self) -> crate::common::Reg<regs::Sfa1ad, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0180usize) as _) }
    }
    #[doc = "Serial Flash A2 Top Address."]
    #[inline(always)]
    pub const fn sfa2ad(self) -> crate::common::Reg<regs::Sfa2ad, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0184usize) as _) }
    }
    #[doc = "Serial Flash B1Top Address."]
    #[inline(always)]
    pub const fn sfb1ad(self) -> crate::common::Reg<regs::Sfb1ad, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0188usize) as _) }
    }
    #[doc = "Serial Flash B2Top Address."]
    #[inline(always)]
    pub const fn sfb2ad(self) -> crate::common::Reg<regs::Sfb2ad, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x018cusize) as _) }
    }
    #[doc = "Data Learn Pattern Register."]
    #[inline(always)]
    pub const fn dlpr(self) -> crate::common::Reg<regs::Dlpr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0190usize) as _) }
    }
    #[doc = "RX Buffer Data Register."]
    #[inline(always)]
    pub const fn rbdr(self, n: usize) -> crate::common::Reg<regs::Rbdr, crate::common::R> {
        assert!(n < 16usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0200usize + n * 4usize) as _)
        }
    }
    #[doc = "LUT Key Register."]
    #[inline(always)]
    pub const fn lutkey(self) -> crate::common::Reg<regs::Lutkey, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0300usize) as _) }
    }
    #[doc = "LUT Lock Configuration Register."]
    #[inline(always)]
    pub const fn lckcr(self) -> crate::common::Reg<regs::Lckcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0304usize) as _) }
    }
    #[doc = "Look-up Table register."]
    #[inline(always)]
    pub const fn lut(self, n: usize) -> crate::common::Reg<regs::Lut, crate::common::RW> {
        assert!(n < 64usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0310usize + n * 4usize) as _)
        }
    }
}
pub mod regs;
pub mod vals;
