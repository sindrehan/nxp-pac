#[doc = "Clock and Transfer Attributes Register (In Master Mode)."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctar(pub u32);
impl Ctar {
    #[doc = "Baud Rate Scaler."]
    #[must_use]
    #[inline(always)]
    pub const fn br(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Baud Rate Scaler."]
    #[inline(always)]
    pub const fn set_br(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
    #[doc = "Delay After Transfer Scaler."]
    #[must_use]
    #[inline(always)]
    pub const fn dt(&self) -> u8 {
        let val = (self.0 >> 4usize) & 0x0f;
        val as u8
    }
    #[doc = "Delay After Transfer Scaler."]
    #[inline(always)]
    pub const fn set_dt(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
    }
    #[doc = "After SCK Delay Scaler."]
    #[must_use]
    #[inline(always)]
    pub const fn asc(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0x0f;
        val as u8
    }
    #[doc = "After SCK Delay Scaler."]
    #[inline(always)]
    pub const fn set_asc(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
    }
    #[doc = "PCS to SCK Delay Scaler."]
    #[must_use]
    #[inline(always)]
    pub const fn cssck(&self) -> u8 {
        let val = (self.0 >> 12usize) & 0x0f;
        val as u8
    }
    #[doc = "PCS to SCK Delay Scaler."]
    #[inline(always)]
    pub const fn set_cssck(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 12usize)) | (((val as u32) & 0x0f) << 12usize);
    }
    #[doc = "Baud Rate Prescaler."]
    #[must_use]
    #[inline(always)]
    pub const fn pbr(&self) -> super::vals::Pbr {
        let val = (self.0 >> 16usize) & 0x03;
        super::vals::Pbr::from_bits(val as u8)
    }
    #[doc = "Baud Rate Prescaler."]
    #[inline(always)]
    pub const fn set_pbr(&mut self, val: super::vals::Pbr) {
        self.0 = (self.0 & !(0x03 << 16usize)) | (((val.to_bits() as u32) & 0x03) << 16usize);
    }
    #[doc = "Delay after Transfer Prescaler."]
    #[must_use]
    #[inline(always)]
    pub const fn pdt(&self) -> super::vals::Pdt {
        let val = (self.0 >> 18usize) & 0x03;
        super::vals::Pdt::from_bits(val as u8)
    }
    #[doc = "Delay after Transfer Prescaler."]
    #[inline(always)]
    pub const fn set_pdt(&mut self, val: super::vals::Pdt) {
        self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
    }
    #[doc = "After SCK Delay Prescaler."]
    #[must_use]
    #[inline(always)]
    pub const fn pasc(&self) -> super::vals::Pasc {
        let val = (self.0 >> 20usize) & 0x03;
        super::vals::Pasc::from_bits(val as u8)
    }
    #[doc = "After SCK Delay Prescaler."]
    #[inline(always)]
    pub const fn set_pasc(&mut self, val: super::vals::Pasc) {
        self.0 = (self.0 & !(0x03 << 20usize)) | (((val.to_bits() as u32) & 0x03) << 20usize);
    }
    #[doc = "PCS to SCK Delay Prescaler."]
    #[must_use]
    #[inline(always)]
    pub const fn pcssck(&self) -> super::vals::Pcssck {
        let val = (self.0 >> 22usize) & 0x03;
        super::vals::Pcssck::from_bits(val as u8)
    }
    #[doc = "PCS to SCK Delay Prescaler."]
    #[inline(always)]
    pub const fn set_pcssck(&mut self, val: super::vals::Pcssck) {
        self.0 = (self.0 & !(0x03 << 22usize)) | (((val.to_bits() as u32) & 0x03) << 22usize);
    }
    #[doc = "LSB First."]
    #[must_use]
    #[inline(always)]
    pub const fn lsbfe(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "LSB First."]
    #[inline(always)]
    pub const fn set_lsbfe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "Clock Phase."]
    #[must_use]
    #[inline(always)]
    pub const fn cpha(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Clock Phase."]
    #[inline(always)]
    pub const fn set_cpha(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "Clock Polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn cpol(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Clock Polarity."]
    #[inline(always)]
    pub const fn set_cpol(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "Frame Size."]
    #[must_use]
    #[inline(always)]
    pub const fn fmsz(&self) -> u8 {
        let val = (self.0 >> 27usize) & 0x0f;
        val as u8
    }
    #[doc = "Frame Size."]
    #[inline(always)]
    pub const fn set_fmsz(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 27usize)) | (((val as u32) & 0x0f) << 27usize);
    }
    #[doc = "Double Baud Rate."]
    #[must_use]
    #[inline(always)]
    pub const fn dbr(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Double Baud Rate."]
    #[inline(always)]
    pub const fn set_dbr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Ctar {
    #[inline(always)]
    fn default() -> Ctar {
        Ctar(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ctar {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ctar")
            .field("br", &self.br())
            .field("dt", &self.dt())
            .field("asc", &self.asc())
            .field("cssck", &self.cssck())
            .field("pbr", &self.pbr())
            .field("pdt", &self.pdt())
            .field("pasc", &self.pasc())
            .field("pcssck", &self.pcssck())
            .field("lsbfe", &self.lsbfe())
            .field("cpha", &self.cpha())
            .field("cpol", &self.cpol())
            .field("fmsz", &self.fmsz())
            .field("dbr", &self.dbr())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ctar {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ctar {{ br: {=u8:?}, dt: {=u8:?}, asc: {=u8:?}, cssck: {=u8:?}, pbr: {:?}, pdt: {:?}, pasc: {:?}, pcssck: {:?}, lsbfe: {=bool:?}, cpha: {=bool:?}, cpol: {=bool:?}, fmsz: {=u8:?}, dbr: {=bool:?} }}",
            self.br(),
            self.dt(),
            self.asc(),
            self.cssck(),
            self.pbr(),
            self.pdt(),
            self.pasc(),
            self.pcssck(),
            self.lsbfe(),
            self.cpha(),
            self.cpol(),
            self.fmsz(),
            self.dbr()
        )
    }
}
#[doc = "Clock and Transfer Attributes Register (In Slave Mode)."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CtarSlave(pub u32);
impl CtarSlave {
    #[doc = "Clock Phase."]
    #[must_use]
    #[inline(always)]
    pub const fn cpha(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Clock Phase."]
    #[inline(always)]
    pub const fn set_cpha(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "Clock Polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn cpol(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Clock Polarity."]
    #[inline(always)]
    pub const fn set_cpol(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "Frame Size."]
    #[must_use]
    #[inline(always)]
    pub const fn fmsz(&self) -> u8 {
        let val = (self.0 >> 27usize) & 0x0f;
        val as u8
    }
    #[doc = "Frame Size."]
    #[inline(always)]
    pub const fn set_fmsz(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 27usize)) | (((val as u32) & 0x0f) << 27usize);
    }
}
impl Default for CtarSlave {
    #[inline(always)]
    fn default() -> CtarSlave {
        CtarSlave(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for CtarSlave {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CtarSlave")
            .field("cpha", &self.cpha())
            .field("cpol", &self.cpol())
            .field("fmsz", &self.fmsz())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for CtarSlave {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "CtarSlave {{ cpha: {=bool:?}, cpol: {=bool:?}, fmsz: {=u8:?} }}",
            self.cpha(),
            self.cpol(),
            self.fmsz()
        )
    }
}
#[doc = "Module Configuration Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mcr(pub u32);
impl Mcr {
    #[doc = "Halt."]
    #[must_use]
    #[inline(always)]
    pub const fn halt(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Halt."]
    #[inline(always)]
    pub const fn set_halt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Sample Point."]
    #[must_use]
    #[inline(always)]
    pub const fn smpl_pt(&self) -> super::vals::SmplPt {
        let val = (self.0 >> 8usize) & 0x03;
        super::vals::SmplPt::from_bits(val as u8)
    }
    #[doc = "Sample Point."]
    #[inline(always)]
    pub const fn set_smpl_pt(&mut self, val: super::vals::SmplPt) {
        self.0 = (self.0 & !(0x03 << 8usize)) | (((val.to_bits() as u32) & 0x03) << 8usize);
    }
    #[doc = "CLR_RXF."]
    #[must_use]
    #[inline(always)]
    pub const fn clr_rxf(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "CLR_RXF."]
    #[inline(always)]
    pub const fn set_clr_rxf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Clear TX FIFO."]
    #[must_use]
    #[inline(always)]
    pub const fn clr_txf(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "Clear TX FIFO."]
    #[inline(always)]
    pub const fn set_clr_txf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "Disable Receive FIFO."]
    #[must_use]
    #[inline(always)]
    pub const fn dis_rxf(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Disable Receive FIFO."]
    #[inline(always)]
    pub const fn set_dis_rxf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Disable Transmit FIFO."]
    #[must_use]
    #[inline(always)]
    pub const fn dis_txf(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Disable Transmit FIFO."]
    #[inline(always)]
    pub const fn set_dis_txf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Module Disable."]
    #[must_use]
    #[inline(always)]
    pub const fn mdis(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Module Disable."]
    #[inline(always)]
    pub const fn set_mdis(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Doze Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn doze(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Doze Enable."]
    #[inline(always)]
    pub const fn set_doze(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "Peripheral Chip Select x Inactive State."]
    #[must_use]
    #[inline(always)]
    pub const fn pcsis(&self) -> super::vals::Pcsis {
        let val = (self.0 >> 16usize) & 0x3f;
        super::vals::Pcsis::from_bits(val as u8)
    }
    #[doc = "Peripheral Chip Select x Inactive State."]
    #[inline(always)]
    pub const fn set_pcsis(&mut self, val: super::vals::Pcsis) {
        self.0 = (self.0 & !(0x3f << 16usize)) | (((val.to_bits() as u32) & 0x3f) << 16usize);
    }
    #[doc = "Receive FIFO Overflow Overwrite Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn rooe(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Receive FIFO Overflow Overwrite Enable."]
    #[inline(always)]
    pub const fn set_rooe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "Peripheral Chip Select Strobe Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn pcsse(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Peripheral Chip Select Strobe Enable."]
    #[inline(always)]
    pub const fn set_pcsse(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "Modified Transfer Format Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn mtfe(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Modified Transfer Format Enable."]
    #[inline(always)]
    pub const fn set_mtfe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "Freeze."]
    #[must_use]
    #[inline(always)]
    pub const fn frz(&self) -> bool {
        let val = (self.0 >> 27usize) & 0x01;
        val != 0
    }
    #[doc = "Freeze."]
    #[inline(always)]
    pub const fn set_frz(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
    }
    #[doc = "SPI Configuration."]
    #[must_use]
    #[inline(always)]
    pub const fn dconf(&self) -> super::vals::Dconf {
        let val = (self.0 >> 28usize) & 0x03;
        super::vals::Dconf::from_bits(val as u8)
    }
    #[doc = "SPI Configuration."]
    #[inline(always)]
    pub const fn set_dconf(&mut self, val: super::vals::Dconf) {
        self.0 = (self.0 & !(0x03 << 28usize)) | (((val.to_bits() as u32) & 0x03) << 28usize);
    }
    #[doc = "Continuous SCK Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn cont_scke(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Continuous SCK Enable."]
    #[inline(always)]
    pub const fn set_cont_scke(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "Master/Slave Mode Select."]
    #[must_use]
    #[inline(always)]
    pub const fn mstr(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Master/Slave Mode Select."]
    #[inline(always)]
    pub const fn set_mstr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Mcr {
    #[inline(always)]
    fn default() -> Mcr {
        Mcr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Mcr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Mcr")
            .field("halt", &self.halt())
            .field("smpl_pt", &self.smpl_pt())
            .field("clr_rxf", &self.clr_rxf())
            .field("clr_txf", &self.clr_txf())
            .field("dis_rxf", &self.dis_rxf())
            .field("dis_txf", &self.dis_txf())
            .field("mdis", &self.mdis())
            .field("doze", &self.doze())
            .field("pcsis", &self.pcsis())
            .field("rooe", &self.rooe())
            .field("pcsse", &self.pcsse())
            .field("mtfe", &self.mtfe())
            .field("frz", &self.frz())
            .field("dconf", &self.dconf())
            .field("cont_scke", &self.cont_scke())
            .field("mstr", &self.mstr())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Mcr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Mcr {{ halt: {=bool:?}, smpl_pt: {:?}, clr_rxf: {=bool:?}, clr_txf: {=bool:?}, dis_rxf: {=bool:?}, dis_txf: {=bool:?}, mdis: {=bool:?}, doze: {=bool:?}, pcsis: {:?}, rooe: {=bool:?}, pcsse: {=bool:?}, mtfe: {=bool:?}, frz: {=bool:?}, dconf: {:?}, cont_scke: {=bool:?}, mstr: {=bool:?} }}",
            self.halt(),
            self.smpl_pt(),
            self.clr_rxf(),
            self.clr_txf(),
            self.dis_rxf(),
            self.dis_txf(),
            self.mdis(),
            self.doze(),
            self.pcsis(),
            self.rooe(),
            self.pcsse(),
            self.mtfe(),
            self.frz(),
            self.dconf(),
            self.cont_scke(),
            self.mstr()
        )
    }
}
#[doc = "POP RX FIFO Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Popr(pub u32);
impl Popr {
    #[doc = "Received Data."]
    #[must_use]
    #[inline(always)]
    pub const fn rxdata(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Received Data."]
    #[inline(always)]
    pub const fn set_rxdata(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Popr {
    #[inline(always)]
    fn default() -> Popr {
        Popr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Popr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Popr")
            .field("rxdata", &self.rxdata())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Popr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Popr {{ rxdata: {=u32:?} }}", self.rxdata())
    }
}
#[doc = "PUSH TX FIFO Register In Master Mode."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pushr(pub u32);
impl Pushr {
    #[doc = "Transmit Data."]
    #[must_use]
    #[inline(always)]
    pub const fn txdata(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Transmit Data."]
    #[inline(always)]
    pub const fn set_txdata(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
    #[doc = "Select which PCS signals are to be asserted for the transfer."]
    #[must_use]
    #[inline(always)]
    pub const fn pcs(&self) -> super::vals::Pcs {
        let val = (self.0 >> 16usize) & 0x3f;
        super::vals::Pcs::from_bits(val as u8)
    }
    #[doc = "Select which PCS signals are to be asserted for the transfer."]
    #[inline(always)]
    pub const fn set_pcs(&mut self, val: super::vals::Pcs) {
        self.0 = (self.0 & !(0x3f << 16usize)) | (((val.to_bits() as u32) & 0x3f) << 16usize);
    }
    #[doc = "Clear Transfer Counter."]
    #[must_use]
    #[inline(always)]
    pub const fn ctcnt(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Clear Transfer Counter."]
    #[inline(always)]
    pub const fn set_ctcnt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "End Of Queue."]
    #[must_use]
    #[inline(always)]
    pub const fn eoq(&self) -> bool {
        let val = (self.0 >> 27usize) & 0x01;
        val != 0
    }
    #[doc = "End Of Queue."]
    #[inline(always)]
    pub const fn set_eoq(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
    }
    #[doc = "Clock and Transfer Attributes Select."]
    #[must_use]
    #[inline(always)]
    pub const fn ctas(&self) -> super::vals::Ctas {
        let val = (self.0 >> 28usize) & 0x07;
        super::vals::Ctas::from_bits(val as u8)
    }
    #[doc = "Clock and Transfer Attributes Select."]
    #[inline(always)]
    pub const fn set_ctas(&mut self, val: super::vals::Ctas) {
        self.0 = (self.0 & !(0x07 << 28usize)) | (((val.to_bits() as u32) & 0x07) << 28usize);
    }
    #[doc = "Continuous Peripheral Chip Select Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn cont(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Continuous Peripheral Chip Select Enable."]
    #[inline(always)]
    pub const fn set_cont(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Pushr {
    #[inline(always)]
    fn default() -> Pushr {
        Pushr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Pushr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pushr")
            .field("txdata", &self.txdata())
            .field("pcs", &self.pcs())
            .field("ctcnt", &self.ctcnt())
            .field("eoq", &self.eoq())
            .field("ctas", &self.ctas())
            .field("cont", &self.cont())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pushr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pushr {{ txdata: {=u16:?}, pcs: {:?}, ctcnt: {=bool:?}, eoq: {=bool:?}, ctas: {:?}, cont: {=bool:?} }}",
            self.txdata(),
            self.pcs(),
            self.ctcnt(),
            self.eoq(),
            self.ctas(),
            self.cont()
        )
    }
}
#[doc = "PUSH TX FIFO Register In Slave Mode."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PushrSlave(pub u32);
impl PushrSlave {
    #[doc = "Transmit Data."]
    #[must_use]
    #[inline(always)]
    pub const fn txdata(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Transmit Data."]
    #[inline(always)]
    pub const fn set_txdata(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
}
impl Default for PushrSlave {
    #[inline(always)]
    fn default() -> PushrSlave {
        PushrSlave(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for PushrSlave {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("PushrSlave")
            .field("txdata", &self.txdata())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for PushrSlave {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "PushrSlave {{ txdata: {=u16:?} }}", self.txdata())
    }
}
#[doc = "DMA/Interrupt Request Select and Enable Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rser(pub u32);
impl Rser {
    #[doc = "Receive FIFO Drain DMA or Interrupt Request Select."]
    #[must_use]
    #[inline(always)]
    pub const fn rfdf_dirs(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Receive FIFO Drain DMA or Interrupt Request Select."]
    #[inline(always)]
    pub const fn set_rfdf_dirs(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Receive FIFO Drain Request Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn rfdf_re(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Receive FIFO Drain Request Enable."]
    #[inline(always)]
    pub const fn set_rfdf_re(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Receive FIFO Overflow Request Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn rfof_re(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "Receive FIFO Overflow Request Enable."]
    #[inline(always)]
    pub const fn set_rfof_re(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "Transmit FIFO Fill DMA or Interrupt Request Select."]
    #[must_use]
    #[inline(always)]
    pub const fn tfff_dirs(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Transmit FIFO Fill DMA or Interrupt Request Select."]
    #[inline(always)]
    pub const fn set_tfff_dirs(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "Transmit FIFO Fill Request Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn tfff_re(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Transmit FIFO Fill Request Enable."]
    #[inline(always)]
    pub const fn set_tfff_re(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "Transmit FIFO Underflow Request Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn tfuf_re(&self) -> bool {
        let val = (self.0 >> 27usize) & 0x01;
        val != 0
    }
    #[doc = "Transmit FIFO Underflow Request Enable."]
    #[inline(always)]
    pub const fn set_tfuf_re(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
    }
    #[doc = "Finished Request Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn eoqf_re(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "Finished Request Enable."]
    #[inline(always)]
    pub const fn set_eoqf_re(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
    #[doc = "Transmission Complete Request Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn tcf_re(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Transmission Complete Request Enable."]
    #[inline(always)]
    pub const fn set_tcf_re(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Rser {
    #[inline(always)]
    fn default() -> Rser {
        Rser(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Rser {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Rser")
            .field("rfdf_dirs", &self.rfdf_dirs())
            .field("rfdf_re", &self.rfdf_re())
            .field("rfof_re", &self.rfof_re())
            .field("tfff_dirs", &self.tfff_dirs())
            .field("tfff_re", &self.tfff_re())
            .field("tfuf_re", &self.tfuf_re())
            .field("eoqf_re", &self.eoqf_re())
            .field("tcf_re", &self.tcf_re())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Rser {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Rser {{ rfdf_dirs: {=bool:?}, rfdf_re: {=bool:?}, rfof_re: {=bool:?}, tfff_dirs: {=bool:?}, tfff_re: {=bool:?}, tfuf_re: {=bool:?}, eoqf_re: {=bool:?}, tcf_re: {=bool:?} }}",
            self.rfdf_dirs(),
            self.rfdf_re(),
            self.rfof_re(),
            self.tfff_dirs(),
            self.tfff_re(),
            self.tfuf_re(),
            self.eoqf_re(),
            self.tcf_re()
        )
    }
}
#[doc = "Receive FIFO Registers."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rxfr(pub u32);
impl Rxfr {
    #[doc = "Receive Data."]
    #[must_use]
    #[inline(always)]
    pub const fn rxdata(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Receive Data."]
    #[inline(always)]
    pub const fn set_rxdata(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Rxfr {
    #[inline(always)]
    fn default() -> Rxfr {
        Rxfr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Rxfr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Rxfr")
            .field("rxdata", &self.rxdata())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Rxfr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Rxfr {{ rxdata: {=u32:?} }}", self.rxdata())
    }
}
#[doc = "Status Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sr(pub u32);
impl Sr {
    #[doc = "Pop Next Pointer."]
    #[must_use]
    #[inline(always)]
    pub const fn popnxtptr(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Pop Next Pointer."]
    #[inline(always)]
    pub const fn set_popnxtptr(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
    #[doc = "RX FIFO Counter."]
    #[must_use]
    #[inline(always)]
    pub const fn rxctr(&self) -> u8 {
        let val = (self.0 >> 4usize) & 0x0f;
        val as u8
    }
    #[doc = "RX FIFO Counter."]
    #[inline(always)]
    pub const fn set_rxctr(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
    }
    #[doc = "Transmit Next Pointer."]
    #[must_use]
    #[inline(always)]
    pub const fn txnxtptr(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0x0f;
        val as u8
    }
    #[doc = "Transmit Next Pointer."]
    #[inline(always)]
    pub const fn set_txnxtptr(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
    }
    #[doc = "TX FIFO Counter."]
    #[must_use]
    #[inline(always)]
    pub const fn txctr(&self) -> u8 {
        let val = (self.0 >> 12usize) & 0x0f;
        val as u8
    }
    #[doc = "TX FIFO Counter."]
    #[inline(always)]
    pub const fn set_txctr(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 12usize)) | (((val as u32) & 0x0f) << 12usize);
    }
    #[doc = "Receive FIFO Drain Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn rfdf(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Receive FIFO Drain Flag."]
    #[inline(always)]
    pub const fn set_rfdf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Receive FIFO Overflow Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn rfof(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "Receive FIFO Overflow Flag."]
    #[inline(always)]
    pub const fn set_rfof(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "Transmit FIFO Fill Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn tfff(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Transmit FIFO Fill Flag."]
    #[inline(always)]
    pub const fn set_tfff(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "Transmit FIFO Underflow Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn tfuf(&self) -> bool {
        let val = (self.0 >> 27usize) & 0x01;
        val != 0
    }
    #[doc = "Transmit FIFO Underflow Flag."]
    #[inline(always)]
    pub const fn set_tfuf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
    }
    #[doc = "End of Queue Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn eoqf(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "End of Queue Flag."]
    #[inline(always)]
    pub const fn set_eoqf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
    #[doc = "TX and RX Status."]
    #[must_use]
    #[inline(always)]
    pub const fn txrxs(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "TX and RX Status."]
    #[inline(always)]
    pub const fn set_txrxs(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "Transfer Complete Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn tcf(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Transfer Complete Flag."]
    #[inline(always)]
    pub const fn set_tcf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Sr {
    #[inline(always)]
    fn default() -> Sr {
        Sr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Sr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sr")
            .field("popnxtptr", &self.popnxtptr())
            .field("rxctr", &self.rxctr())
            .field("txnxtptr", &self.txnxtptr())
            .field("txctr", &self.txctr())
            .field("rfdf", &self.rfdf())
            .field("rfof", &self.rfof())
            .field("tfff", &self.tfff())
            .field("tfuf", &self.tfuf())
            .field("eoqf", &self.eoqf())
            .field("txrxs", &self.txrxs())
            .field("tcf", &self.tcf())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Sr {{ popnxtptr: {=u8:?}, rxctr: {=u8:?}, txnxtptr: {=u8:?}, txctr: {=u8:?}, rfdf: {=bool:?}, rfof: {=bool:?}, tfff: {=bool:?}, tfuf: {=bool:?}, eoqf: {=bool:?}, txrxs: {=bool:?}, tcf: {=bool:?} }}",
            self.popnxtptr(),
            self.rxctr(),
            self.txnxtptr(),
            self.txctr(),
            self.rfdf(),
            self.rfof(),
            self.tfff(),
            self.tfuf(),
            self.eoqf(),
            self.txrxs(),
            self.tcf()
        )
    }
}
#[doc = "Transfer Count Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tcr(pub u32);
impl Tcr {
    #[doc = "SPI Transfer Counter."]
    #[must_use]
    #[inline(always)]
    pub const fn spi_tcnt(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0xffff;
        val as u16
    }
    #[doc = "SPI Transfer Counter."]
    #[inline(always)]
    pub const fn set_spi_tcnt(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
    }
}
impl Default for Tcr {
    #[inline(always)]
    fn default() -> Tcr {
        Tcr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Tcr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Tcr")
            .field("spi_tcnt", &self.spi_tcnt())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Tcr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Tcr {{ spi_tcnt: {=u16:?} }}", self.spi_tcnt())
    }
}
#[doc = "Transmit FIFO Registers."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Txfr(pub u32);
impl Txfr {
    #[doc = "Transmit Data."]
    #[must_use]
    #[inline(always)]
    pub const fn txdata(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Transmit Data."]
    #[inline(always)]
    pub const fn set_txdata(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
    #[doc = "Transmit Command or Transmit Data."]
    #[must_use]
    #[inline(always)]
    pub const fn txcmd_txdata(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0xffff;
        val as u16
    }
    #[doc = "Transmit Command or Transmit Data."]
    #[inline(always)]
    pub const fn set_txcmd_txdata(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
    }
}
impl Default for Txfr {
    #[inline(always)]
    fn default() -> Txfr {
        Txfr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Txfr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Txfr")
            .field("txdata", &self.txdata())
            .field("txcmd_txdata", &self.txcmd_txdata())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Txfr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Txfr {{ txdata: {=u16:?}, txcmd_txdata: {=u16:?} }}",
            self.txdata(),
            self.txcmd_txdata()
        )
    }
}
