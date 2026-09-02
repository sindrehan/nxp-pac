#[doc = "Enhanced direct memory access controller."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dma {
    ptr: *mut u8,
}
unsafe impl Send for Dma {}
unsafe impl Sync for Dma {}
impl Dma {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Control Register."]
    #[inline(always)]
    pub const fn cr(self) -> crate::common::Reg<regs::Cr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Error Status Register."]
    #[inline(always)]
    pub const fn es(self) -> crate::common::Reg<regs::Es, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Enable Request Register."]
    #[inline(always)]
    pub const fn erq(self) -> crate::common::Reg<regs::Erq, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Enable Error Interrupt Register."]
    #[inline(always)]
    pub const fn eei(self) -> crate::common::Reg<regs::Eei, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Clear Enable Error Interrupt Register."]
    #[inline(always)]
    pub const fn ceei(self) -> crate::common::Reg<regs::Ceei, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "Set Enable Error Interrupt Register."]
    #[inline(always)]
    pub const fn seei(self) -> crate::common::Reg<regs::Seei, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x19usize) as _) }
    }
    #[doc = "Clear Enable Request Register."]
    #[inline(always)]
    pub const fn cerq(self) -> crate::common::Reg<regs::Cerq, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1ausize) as _) }
    }
    #[doc = "Set Enable Request Register."]
    #[inline(always)]
    pub const fn serq(self) -> crate::common::Reg<regs::Serq, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1busize) as _) }
    }
    #[doc = "Clear DONE Status Bit Register."]
    #[inline(always)]
    pub const fn cdne(self) -> crate::common::Reg<regs::Cdne, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "Set START Bit Register."]
    #[inline(always)]
    pub const fn ssrt(self) -> crate::common::Reg<regs::Ssrt, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1dusize) as _) }
    }
    #[doc = "Clear Error Register."]
    #[inline(always)]
    pub const fn cerr(self) -> crate::common::Reg<regs::Cerr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1eusize) as _) }
    }
    #[doc = "Clear Interrupt Request Register."]
    #[inline(always)]
    pub const fn cint(self) -> crate::common::Reg<regs::Cint, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1fusize) as _) }
    }
    #[doc = "Interrupt Request Register."]
    #[inline(always)]
    pub const fn int(self) -> crate::common::Reg<regs::Int, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "Error Register."]
    #[inline(always)]
    pub const fn err(self) -> crate::common::Reg<regs::Err, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "Hardware Request Status Register."]
    #[inline(always)]
    pub const fn hrs(self) -> crate::common::Reg<regs::Hrs, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "Enable Asynchronous Request in Stop Register."]
    #[inline(always)]
    pub const fn ears(self) -> crate::common::Reg<regs::Ears, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "Channel n Priority Register."]
    #[inline(always)]
    pub const fn dchpri(self, n: usize) -> crate::common::Reg<regs::Dchpri, crate::common::RW> {
        assert!(n < 8usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0100usize + n * 1usize) as _)
        }
    }
    #[doc = "TCD Source Address."]
    #[inline(always)]
    pub const fn tcd_saddr(
        self,
        n: usize,
    ) -> crate::common::Reg<regs::TcdSaddr, crate::common::RW> {
        assert!(n < 8usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1000usize + n * 32usize) as _)
        }
    }
    #[doc = "TCD Signed Source Address Offset."]
    #[inline(always)]
    pub const fn tcd_soff(self, n: usize) -> crate::common::Reg<regs::TcdSoff, crate::common::RW> {
        assert!(n < 8usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1004usize + n * 32usize) as _)
        }
    }
    #[doc = "TCD Transfer Attributes."]
    #[inline(always)]
    pub const fn tcd_attr(self, n: usize) -> crate::common::Reg<regs::TcdAttr, crate::common::RW> {
        assert!(n < 8usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1006usize + n * 32usize) as _)
        }
    }
    #[doc = "TCD Minor Byte Count (Minor Loop Mapping Disabled)."]
    #[inline(always)]
    pub const fn tcd_nbytes_mlno(
        self,
        n: usize,
    ) -> crate::common::Reg<regs::TcdNbytesMlno, crate::common::RW> {
        assert!(n < 8usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1008usize + n * 32usize) as _)
        }
    }
    #[doc = "TCD Signed Minor Loop Offset (Minor Loop Mapping Enabled and Offset Disabled)."]
    #[inline(always)]
    pub const fn tcd_nbytes_mloffno(
        self,
        n: usize,
    ) -> crate::common::Reg<regs::TcdNbytesMloffno, crate::common::RW> {
        assert!(n < 8usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1008usize + n * 32usize) as _)
        }
    }
    #[doc = "TCD Signed Minor Loop Offset (Minor Loop Mapping and Offset Enabled)."]
    #[inline(always)]
    pub const fn tcd_nbytes_mloffyes(
        self,
        n: usize,
    ) -> crate::common::Reg<regs::TcdNbytesMloffyes, crate::common::RW> {
        assert!(n < 8usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1008usize + n * 32usize) as _)
        }
    }
    #[doc = "TCD Last Source Address Adjustment."]
    #[inline(always)]
    pub const fn tcd_slast(
        self,
        n: usize,
    ) -> crate::common::Reg<regs::TcdSlast, crate::common::RW> {
        assert!(n < 8usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x100cusize + n * 32usize) as _)
        }
    }
    #[doc = "TCD Destination Address."]
    #[inline(always)]
    pub const fn tcd_daddr(
        self,
        n: usize,
    ) -> crate::common::Reg<regs::TcdDaddr, crate::common::RW> {
        assert!(n < 8usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1010usize + n * 32usize) as _)
        }
    }
    #[doc = "TCD Signed Destination Address Offset."]
    #[inline(always)]
    pub const fn tcd_doff(self, n: usize) -> crate::common::Reg<regs::TcdDoff, crate::common::RW> {
        assert!(n < 8usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1014usize + n * 32usize) as _)
        }
    }
    #[doc = "TCD Current Minor Loop Link, Major Loop Count (Channel Linking Disabled)."]
    #[inline(always)]
    pub const fn tcd_citer_elinkno(
        self,
        n: usize,
    ) -> crate::common::Reg<regs::TcdCiterElinkno, crate::common::RW> {
        assert!(n < 8usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1016usize + n * 32usize) as _)
        }
    }
    #[doc = "TCD Current Minor Loop Link, Major Loop Count (Channel Linking Enabled)."]
    #[inline(always)]
    pub const fn tcd_citer_elinkyes(
        self,
        n: usize,
    ) -> crate::common::Reg<regs::TcdCiterElinkyes, crate::common::RW> {
        assert!(n < 8usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1016usize + n * 32usize) as _)
        }
    }
    #[doc = "TCD Last Destination Address Adjustment/Scatter Gather Address."]
    #[inline(always)]
    pub const fn tcd_dlastsga(
        self,
        n: usize,
    ) -> crate::common::Reg<regs::TcdDlastsga, crate::common::RW> {
        assert!(n < 8usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1018usize + n * 32usize) as _)
        }
    }
    #[doc = "TCD Control and Status."]
    #[inline(always)]
    pub const fn tcd_csr(self, n: usize) -> crate::common::Reg<regs::TcdCsr, crate::common::RW> {
        assert!(n < 8usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x101cusize + n * 32usize) as _)
        }
    }
    #[doc = "TCD Beginning Minor Loop Link, Major Loop Count (Channel Linking Disabled)."]
    #[inline(always)]
    pub const fn tcd_biter_elinkno(
        self,
        n: usize,
    ) -> crate::common::Reg<regs::TcdBiterElinkno, crate::common::RW> {
        assert!(n < 8usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x101eusize + n * 32usize) as _)
        }
    }
    #[doc = "TCD Beginning Minor Loop Link, Major Loop Count (Channel Linking Enabled)."]
    #[inline(always)]
    pub const fn tcd_biter_elinkyes(
        self,
        n: usize,
    ) -> crate::common::Reg<regs::TcdBiterElinkyes, crate::common::RW> {
        assert!(n < 8usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x101eusize + n * 32usize) as _)
        }
    }
}
pub mod regs;
pub mod vals;
