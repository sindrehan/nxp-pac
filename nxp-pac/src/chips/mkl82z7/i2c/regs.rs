#[doc = "I2C Address Register 1."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct A1(pub u8);
impl A1 {
    #[doc = "Address."]
    #[must_use]
    #[inline(always)]
    pub const fn ad(&self) -> u8 {
        let val = (self.0 >> 1usize) & 0x7f;
        val as u8
    }
    #[doc = "Address."]
    #[inline(always)]
    pub const fn set_ad(&mut self, val: u8) {
        self.0 = (self.0 & !(0x7f << 1usize)) | (((val as u8) & 0x7f) << 1usize);
    }
}
impl Default for A1 {
    #[inline(always)]
    fn default() -> A1 {
        A1(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for A1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("A1").field("ad", &self.ad()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for A1 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "A1 {{ ad: {=u8:?} }}", self.ad())
    }
}
#[doc = "I2C Address Register 2."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct A2(pub u8);
impl A2 {
    #[doc = "SMBus Address."]
    #[must_use]
    #[inline(always)]
    pub const fn sad(&self) -> u8 {
        let val = (self.0 >> 1usize) & 0x7f;
        val as u8
    }
    #[doc = "SMBus Address."]
    #[inline(always)]
    pub const fn set_sad(&mut self, val: u8) {
        self.0 = (self.0 & !(0x7f << 1usize)) | (((val as u8) & 0x7f) << 1usize);
    }
}
impl Default for A2 {
    #[inline(always)]
    fn default() -> A2 {
        A2(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for A2 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("A2").field("sad", &self.sad()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for A2 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "A2 {{ sad: {=u8:?} }}", self.sad())
    }
}
#[doc = "I2C Control Register 1."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct C1(pub u8);
impl C1 {
    #[doc = "DMA Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn dmaen(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "DMA Enable."]
    #[inline(always)]
    pub const fn set_dmaen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "Wakeup Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn wuen(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Wakeup Enable."]
    #[inline(always)]
    pub const fn set_wuen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u8) & 0x01) << 1usize);
    }
    #[doc = "Repeat START."]
    #[must_use]
    #[inline(always)]
    pub const fn rsta(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Repeat START."]
    #[inline(always)]
    pub const fn set_rsta(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u8) & 0x01) << 2usize);
    }
    #[doc = "Transmit Acknowledge Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn txak(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Transmit Acknowledge Enable."]
    #[inline(always)]
    pub const fn set_txak(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u8) & 0x01) << 3usize);
    }
    #[doc = "Transmit Mode Select."]
    #[must_use]
    #[inline(always)]
    pub const fn tx(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Transmit Mode Select."]
    #[inline(always)]
    pub const fn set_tx(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u8) & 0x01) << 4usize);
    }
    #[doc = "Master Mode Select."]
    #[must_use]
    #[inline(always)]
    pub const fn mst(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Master Mode Select."]
    #[inline(always)]
    pub const fn set_mst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "I2C Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn iicie(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "I2C Interrupt Enable."]
    #[inline(always)]
    pub const fn set_iicie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
    #[doc = "I2C Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn iicen(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "I2C Enable."]
    #[inline(always)]
    pub const fn set_iicen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for C1 {
    #[inline(always)]
    fn default() -> C1 {
        C1(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for C1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("C1")
            .field("dmaen", &self.dmaen())
            .field("wuen", &self.wuen())
            .field("rsta", &self.rsta())
            .field("txak", &self.txak())
            .field("tx", &self.tx())
            .field("mst", &self.mst())
            .field("iicie", &self.iicie())
            .field("iicen", &self.iicen())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for C1 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "C1 {{ dmaen: {=bool:?}, wuen: {=bool:?}, rsta: {=bool:?}, txak: {=bool:?}, tx: {=bool:?}, mst: {=bool:?}, iicie: {=bool:?}, iicen: {=bool:?} }}",
            self.dmaen(),
            self.wuen(),
            self.rsta(),
            self.txak(),
            self.tx(),
            self.mst(),
            self.iicie(),
            self.iicen()
        )
    }
}
#[doc = "I2C Control Register 2."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct C2(pub u8);
impl C2 {
    #[doc = "Slave Address."]
    #[must_use]
    #[inline(always)]
    pub const fn ad(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x07;
        val as u8
    }
    #[doc = "Slave Address."]
    #[inline(always)]
    pub const fn set_ad(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u8) & 0x07) << 0usize);
    }
    #[doc = "Range Address Matching Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn rmen(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Range Address Matching Enable."]
    #[inline(always)]
    pub const fn set_rmen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u8) & 0x01) << 3usize);
    }
    #[doc = "Slave Baud Rate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn sbrc(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Slave Baud Rate Control."]
    #[inline(always)]
    pub const fn set_sbrc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u8) & 0x01) << 4usize);
    }
    #[doc = "High Drive Select."]
    #[must_use]
    #[inline(always)]
    pub const fn hdrs(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "High Drive Select."]
    #[inline(always)]
    pub const fn set_hdrs(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "Address Extension."]
    #[must_use]
    #[inline(always)]
    pub const fn adext(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Address Extension."]
    #[inline(always)]
    pub const fn set_adext(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
    #[doc = "General Call Address Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn gcaen(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "General Call Address Enable."]
    #[inline(always)]
    pub const fn set_gcaen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for C2 {
    #[inline(always)]
    fn default() -> C2 {
        C2(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for C2 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("C2")
            .field("ad", &self.ad())
            .field("rmen", &self.rmen())
            .field("sbrc", &self.sbrc())
            .field("hdrs", &self.hdrs())
            .field("adext", &self.adext())
            .field("gcaen", &self.gcaen())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for C2 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "C2 {{ ad: {=u8:?}, rmen: {=bool:?}, sbrc: {=bool:?}, hdrs: {=bool:?}, adext: {=bool:?}, gcaen: {=bool:?} }}",
            self.ad(),
            self.rmen(),
            self.sbrc(),
            self.hdrs(),
            self.adext(),
            self.gcaen()
        )
    }
}
#[doc = "I2C Data I/O register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct D(pub u8);
impl D {
    #[doc = "Data."]
    #[must_use]
    #[inline(always)]
    pub const fn data(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Data."]
    #[inline(always)]
    pub const fn set_data(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u8) & 0xff) << 0usize);
    }
}
impl Default for D {
    #[inline(always)]
    fn default() -> D {
        D(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for D {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("D").field("data", &self.data()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for D {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "D {{ data: {=u8:?} }}", self.data())
    }
}
#[doc = "I2C Frequency Divider register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct F(pub u8);
impl F {
    #[doc = "ClockRate."]
    #[must_use]
    #[inline(always)]
    pub const fn icr(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x3f;
        val as u8
    }
    #[doc = "ClockRate."]
    #[inline(always)]
    pub const fn set_icr(&mut self, val: u8) {
        self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u8) & 0x3f) << 0usize);
    }
    #[doc = "Multiplier Factor."]
    #[must_use]
    #[inline(always)]
    pub const fn mult(&self) -> super::vals::Mult {
        let val = (self.0 >> 6usize) & 0x03;
        super::vals::Mult::from_bits(val as u8)
    }
    #[doc = "Multiplier Factor."]
    #[inline(always)]
    pub const fn set_mult(&mut self, val: super::vals::Mult) {
        self.0 = (self.0 & !(0x03 << 6usize)) | (((val.to_bits() as u8) & 0x03) << 6usize);
    }
}
impl Default for F {
    #[inline(always)]
    fn default() -> F {
        F(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for F {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("F")
            .field("icr", &self.icr())
            .field("mult", &self.mult())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for F {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "F {{ icr: {=u8:?}, mult: {:?} }}",
            self.icr(),
            self.mult()
        )
    }
}
#[doc = "I2C Programmable Input Glitch Filter Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Flt(pub u8);
impl Flt {
    #[doc = "I2C Programmable Filter Factor."]
    #[must_use]
    #[inline(always)]
    pub const fn flt(&self) -> super::vals::Flt {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Flt::from_bits(val as u8)
    }
    #[doc = "I2C Programmable Filter Factor."]
    #[inline(always)]
    pub const fn set_flt(&mut self, val: super::vals::Flt) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u8) & 0x0f) << 0usize);
    }
    #[doc = "I2C Bus Start Detect Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn startf(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "I2C Bus Start Detect Flag."]
    #[inline(always)]
    pub const fn set_startf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u8) & 0x01) << 4usize);
    }
    #[doc = "I2C Bus Stop or Start Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn ssie(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "I2C Bus Stop or Start Interrupt Enable."]
    #[inline(always)]
    pub const fn set_ssie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "I2C Bus Stop Detect Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn stopf(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "I2C Bus Stop Detect Flag."]
    #[inline(always)]
    pub const fn set_stopf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
    #[doc = "Stop Hold Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn shen(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Stop Hold Enable."]
    #[inline(always)]
    pub const fn set_shen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for Flt {
    #[inline(always)]
    fn default() -> Flt {
        Flt(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Flt {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Flt")
            .field("flt", &self.flt())
            .field("startf", &self.startf())
            .field("ssie", &self.ssie())
            .field("stopf", &self.stopf())
            .field("shen", &self.shen())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Flt {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Flt {{ flt: {:?}, startf: {=bool:?}, ssie: {=bool:?}, stopf: {=bool:?}, shen: {=bool:?} }}",
            self.flt(),
            self.startf(),
            self.ssie(),
            self.stopf(),
            self.shen()
        )
    }
}
#[doc = "I2C Range Address register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ra(pub u8);
impl Ra {
    #[doc = "Range Slave Address."]
    #[must_use]
    #[inline(always)]
    pub const fn rad(&self) -> u8 {
        let val = (self.0 >> 1usize) & 0x7f;
        val as u8
    }
    #[doc = "Range Slave Address."]
    #[inline(always)]
    pub const fn set_rad(&mut self, val: u8) {
        self.0 = (self.0 & !(0x7f << 1usize)) | (((val as u8) & 0x7f) << 1usize);
    }
}
impl Default for Ra {
    #[inline(always)]
    fn default() -> Ra {
        Ra(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ra {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ra").field("rad", &self.rad()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ra {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ra {{ rad: {=u8:?} }}", self.rad())
    }
}
#[doc = "I2C Status register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct S(pub u8);
impl S {
    #[doc = "Receive Acknowledge."]
    #[must_use]
    #[inline(always)]
    pub const fn rxak(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Receive Acknowledge."]
    #[inline(always)]
    pub const fn set_rxak(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn iicif(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Interrupt Flag."]
    #[inline(always)]
    pub const fn set_iicif(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u8) & 0x01) << 1usize);
    }
    #[doc = "Slave Read/Write."]
    #[must_use]
    #[inline(always)]
    pub const fn srw(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Slave Read/Write."]
    #[inline(always)]
    pub const fn set_srw(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u8) & 0x01) << 2usize);
    }
    #[doc = "Range Address Match."]
    #[must_use]
    #[inline(always)]
    pub const fn ram(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Range Address Match."]
    #[inline(always)]
    pub const fn set_ram(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u8) & 0x01) << 3usize);
    }
    #[doc = "Arbitration Lost."]
    #[must_use]
    #[inline(always)]
    pub const fn arbl(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Arbitration Lost."]
    #[inline(always)]
    pub const fn set_arbl(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u8) & 0x01) << 4usize);
    }
    #[doc = "Bus Busy."]
    #[must_use]
    #[inline(always)]
    pub const fn busy(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Bus Busy."]
    #[inline(always)]
    pub const fn set_busy(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "Addressed As A Slave."]
    #[must_use]
    #[inline(always)]
    pub const fn iaas(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Addressed As A Slave."]
    #[inline(always)]
    pub const fn set_iaas(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
    #[doc = "Transfer Complete Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn tcf(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Transfer Complete Flag."]
    #[inline(always)]
    pub const fn set_tcf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for S {
    #[inline(always)]
    fn default() -> S {
        S(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for S {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("S")
            .field("rxak", &self.rxak())
            .field("iicif", &self.iicif())
            .field("srw", &self.srw())
            .field("ram", &self.ram())
            .field("arbl", &self.arbl())
            .field("busy", &self.busy())
            .field("iaas", &self.iaas())
            .field("tcf", &self.tcf())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for S {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "S {{ rxak: {=bool:?}, iicif: {=bool:?}, srw: {=bool:?}, ram: {=bool:?}, arbl: {=bool:?}, busy: {=bool:?}, iaas: {=bool:?}, tcf: {=bool:?} }}",
            self.rxak(),
            self.iicif(),
            self.srw(),
            self.ram(),
            self.arbl(),
            self.busy(),
            self.iaas(),
            self.tcf()
        )
    }
}
#[doc = "I2C Status register 2."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct S2(pub u8);
impl S2 {
    #[doc = "Empty flag."]
    #[must_use]
    #[inline(always)]
    pub const fn empty(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Empty flag."]
    #[inline(always)]
    pub const fn set_empty(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "Error flag."]
    #[must_use]
    #[inline(always)]
    pub const fn error(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Error flag."]
    #[inline(always)]
    pub const fn set_error(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u8) & 0x01) << 1usize);
    }
    #[doc = "Double Buffer Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn dfen(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Double Buffer Enable."]
    #[inline(always)]
    pub const fn set_dfen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u8) & 0x01) << 2usize);
    }
}
impl Default for S2 {
    #[inline(always)]
    fn default() -> S2 {
        S2(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for S2 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("S2")
            .field("empty", &self.empty())
            .field("error", &self.error())
            .field("dfen", &self.dfen())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for S2 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "S2 {{ empty: {=bool:?}, error: {=bool:?}, dfen: {=bool:?} }}",
            self.empty(),
            self.error(),
            self.dfen()
        )
    }
}
#[doc = "I2C SCL Low Timeout Register High."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Slth(pub u8);
impl Slth {
    #[doc = "SSLT\\[15:8\\]."]
    #[must_use]
    #[inline(always)]
    pub const fn sslt(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "SSLT\\[15:8\\]."]
    #[inline(always)]
    pub const fn set_sslt(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u8) & 0xff) << 0usize);
    }
}
impl Default for Slth {
    #[inline(always)]
    fn default() -> Slth {
        Slth(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Slth {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Slth").field("sslt", &self.sslt()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Slth {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Slth {{ sslt: {=u8:?} }}", self.sslt())
    }
}
#[doc = "I2C SCL Low Timeout Register Low."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sltl(pub u8);
impl Sltl {
    #[doc = "SSLT\\[7:0\\]."]
    #[must_use]
    #[inline(always)]
    pub const fn sslt(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "SSLT\\[7:0\\]."]
    #[inline(always)]
    pub const fn set_sslt(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u8) & 0xff) << 0usize);
    }
}
impl Default for Sltl {
    #[inline(always)]
    fn default() -> Sltl {
        Sltl(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Sltl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sltl").field("sslt", &self.sslt()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sltl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Sltl {{ sslt: {=u8:?} }}", self.sslt())
    }
}
#[doc = "I2C SMBus Control and Status register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Smb(pub u8);
impl Smb {
    #[doc = "SHTF2 Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn shtf2ie(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "SHTF2 Interrupt Enable."]
    #[inline(always)]
    pub const fn set_shtf2ie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "SCL High Timeout Flag 2."]
    #[must_use]
    #[inline(always)]
    pub const fn shtf2(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "SCL High Timeout Flag 2."]
    #[inline(always)]
    pub const fn set_shtf2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u8) & 0x01) << 1usize);
    }
    #[doc = "SCL High Timeout Flag 1."]
    #[must_use]
    #[inline(always)]
    pub const fn shtf1(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "SCL High Timeout Flag 1."]
    #[inline(always)]
    pub const fn set_shtf1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u8) & 0x01) << 2usize);
    }
    #[doc = "SCL Low Timeout Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn sltf(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "SCL Low Timeout Flag."]
    #[inline(always)]
    pub const fn set_sltf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u8) & 0x01) << 3usize);
    }
    #[doc = "Timeout Counter Clock Select."]
    #[must_use]
    #[inline(always)]
    pub const fn tcksel(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Timeout Counter Clock Select."]
    #[inline(always)]
    pub const fn set_tcksel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u8) & 0x01) << 4usize);
    }
    #[doc = "Second I2C Address Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn siicaen(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Second I2C Address Enable."]
    #[inline(always)]
    pub const fn set_siicaen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "SMBus Alert Response Address Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn alerten(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "SMBus Alert Response Address Enable."]
    #[inline(always)]
    pub const fn set_alerten(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
    #[doc = "Fast NACK/ACK Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn fack(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Fast NACK/ACK Enable."]
    #[inline(always)]
    pub const fn set_fack(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for Smb {
    #[inline(always)]
    fn default() -> Smb {
        Smb(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Smb {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Smb")
            .field("shtf2ie", &self.shtf2ie())
            .field("shtf2", &self.shtf2())
            .field("shtf1", &self.shtf1())
            .field("sltf", &self.sltf())
            .field("tcksel", &self.tcksel())
            .field("siicaen", &self.siicaen())
            .field("alerten", &self.alerten())
            .field("fack", &self.fack())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Smb {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Smb {{ shtf2ie: {=bool:?}, shtf2: {=bool:?}, shtf1: {=bool:?}, sltf: {=bool:?}, tcksel: {=bool:?}, siicaen: {=bool:?}, alerten: {=bool:?}, fack: {=bool:?} }}",
            self.shtf2ie(),
            self.shtf2(),
            self.shtf1(),
            self.sltf(),
            self.tcksel(),
            self.siicaen(),
            self.alerten(),
            self.fack()
        )
    }
}
