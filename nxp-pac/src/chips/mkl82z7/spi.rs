#[doc = "Serial Peripheral Interface."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Spi {
    ptr: *mut u8,
}
unsafe impl Send for Spi {}
unsafe impl Sync for Spi {}
impl Spi {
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
    #[doc = "Transfer Count Register."]
    #[inline(always)]
    pub const fn tcr(self) -> crate::common::Reg<regs::Tcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Clock and Transfer Attributes Register (In Master Mode)."]
    #[inline(always)]
    pub const fn ctar(self, n: usize) -> crate::common::Reg<regs::Ctar, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize + n * 4usize) as _) }
    }
    #[doc = "Clock and Transfer Attributes Register (In Slave Mode)."]
    #[inline(always)]
    pub const fn ctar_slave(self) -> crate::common::Reg<regs::CtarSlave, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Status Register."]
    #[inline(always)]
    pub const fn sr(self) -> crate::common::Reg<regs::Sr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "DMA/Interrupt Request Select and Enable Register."]
    #[inline(always)]
    pub const fn rser(self) -> crate::common::Reg<regs::Rser, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "PUSH TX FIFO Register In Master Mode."]
    #[inline(always)]
    pub const fn pushr(self) -> crate::common::Reg<regs::Pushr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "PUSH TX FIFO Register In Slave Mode."]
    #[inline(always)]
    pub const fn pushr_slave(self) -> crate::common::Reg<regs::PushrSlave, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "POP RX FIFO Register."]
    #[inline(always)]
    pub const fn popr(self) -> crate::common::Reg<regs::Popr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "Transmit FIFO Registers."]
    #[inline(always)]
    pub const fn txfr(self, n: usize) -> crate::common::Reg<regs::Txfr, crate::common::R> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize + n * 4usize) as _) }
    }
    #[doc = "Receive FIFO Registers."]
    #[inline(always)]
    pub const fn rxfr(self, n: usize) -> crate::common::Reg<regs::Rxfr, crate::common::R> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x7cusize + n * 4usize) as _) }
    }
}
pub mod regs;
pub mod vals;
