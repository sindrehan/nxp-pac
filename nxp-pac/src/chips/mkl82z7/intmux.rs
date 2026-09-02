#[doc = "Interrupt Multiplexer."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Intmux {
    ptr: *mut u8,
}
unsafe impl Send for Intmux {}
unsafe impl Sync for Intmux {}
impl Intmux {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Channel n Control Status Register."]
    #[inline(always)]
    pub const fn ch_csr(self, n: usize) -> crate::common::Reg<regs::ChCsr, crate::common::RW> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize + n * 64usize) as _) }
    }
    #[doc = "Channel n Vector Number Register."]
    #[inline(always)]
    pub const fn ch_vec(self, n: usize) -> crate::common::Reg<regs::ChVec, crate::common::R> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize + n * 64usize) as _) }
    }
    #[doc = "Channel n Interrupt Enable Register."]
    #[inline(always)]
    pub const fn ch_ier_31_0(
        self,
        n: usize,
    ) -> crate::common::Reg<regs::ChIer310, crate::common::RW> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize + n * 64usize) as _) }
    }
    #[doc = "Channel n Interrupt Pending Register."]
    #[inline(always)]
    pub const fn ch_ipr_31_0(
        self,
        n: usize,
    ) -> crate::common::Reg<regs::ChIpr310, crate::common::R> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize + n * 64usize) as _) }
    }
}
pub mod regs;
pub mod vals;
