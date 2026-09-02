#[doc = "System ROM."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rom {
    ptr: *mut u8,
}
unsafe impl Send for Rom {}
unsafe impl Sync for Rom {}
impl Rom {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Entry."]
    #[inline(always)]
    pub const fn entry(self, n: usize) -> crate::common::Reg<regs::Entry, crate::common::R> {
        assert!(n < 3usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize + n * 4usize) as _) }
    }
    #[doc = "End of Table Marker Register."]
    #[inline(always)]
    pub const fn tablemark(self) -> crate::common::Reg<regs::Tablemark, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "System Access Register."]
    #[inline(always)]
    pub const fn sysaccess(self) -> crate::common::Reg<regs::Sysaccess, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0fccusize) as _) }
    }
    #[doc = "Peripheral ID Register."]
    #[inline(always)]
    pub const fn periphid(self, n: usize) -> crate::common::Reg<regs::Periphid, crate::common::R> {
        assert!(n < 8usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0fd0usize + n * 4usize) as _)
        }
    }
    #[doc = "Component ID Register."]
    #[inline(always)]
    pub const fn compid(self, n: usize) -> crate::common::Reg<regs::Compid, crate::common::R> {
        assert!(n < 4usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ff0usize + n * 4usize) as _)
        }
    }
}
pub mod regs;
