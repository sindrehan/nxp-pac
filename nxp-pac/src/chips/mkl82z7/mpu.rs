#[doc = "Memory protection unit."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mpu {
    ptr: *mut u8,
}
unsafe impl Send for Mpu {}
unsafe impl Sync for Mpu {}
impl Mpu {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Control/Error Status Register."]
    #[inline(always)]
    pub const fn cesr(self) -> crate::common::Reg<regs::Cesr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Error Address Register, slave port n."]
    #[inline(always)]
    pub const fn ear(self, n: usize) -> crate::common::Reg<regs::Ear, crate::common::R> {
        assert!(n < 5usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize + n * 8usize) as _) }
    }
    #[doc = "Error Detail Register, slave port n."]
    #[inline(always)]
    pub const fn edr(self, n: usize) -> crate::common::Reg<regs::Edr, crate::common::R> {
        assert!(n < 5usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize + n * 8usize) as _) }
    }
    #[doc = "Region Descriptor n, Word 0."]
    #[inline(always)]
    pub const fn rgd_word0(
        self,
        n: usize,
    ) -> crate::common::Reg<regs::RgdWord0, crate::common::RW> {
        assert!(n < 8usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0400usize + n * 16usize) as _)
        }
    }
    #[doc = "Region Descriptor n, Word 1."]
    #[inline(always)]
    pub const fn rgd_word1(
        self,
        n: usize,
    ) -> crate::common::Reg<regs::RgdWord1, crate::common::RW> {
        assert!(n < 8usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0404usize + n * 16usize) as _)
        }
    }
    #[doc = "Region Descriptor n, Word 2."]
    #[inline(always)]
    pub const fn rgd_word2(
        self,
        n: usize,
    ) -> crate::common::Reg<regs::RgdWord2, crate::common::RW> {
        assert!(n < 8usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0408usize + n * 16usize) as _)
        }
    }
    #[doc = "Region Descriptor n, Word 3."]
    #[inline(always)]
    pub const fn rgd_word3(
        self,
        n: usize,
    ) -> crate::common::Reg<regs::RgdWord3, crate::common::RW> {
        assert!(n < 8usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x040cusize + n * 16usize) as _)
        }
    }
    #[doc = "Region Descriptor Alternate Access Control n."]
    #[inline(always)]
    pub const fn rgdaac(self, n: usize) -> crate::common::Reg<regs::Rgdaac, crate::common::RW> {
        assert!(n < 8usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0800usize + n * 4usize) as _)
        }
    }
}
pub mod regs;
pub mod vals;
