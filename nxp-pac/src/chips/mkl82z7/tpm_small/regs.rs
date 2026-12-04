#[doc = "Counter."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cnt(pub u32);
impl Cnt {
    #[doc = "Counter value."]
    #[must_use]
    #[inline(always)]
    pub const fn count(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Counter value."]
    #[inline(always)]
    pub const fn set_count(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
}
impl Default for Cnt {
    #[inline(always)]
    fn default() -> Cnt {
        Cnt(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Cnt {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Cnt").field("count", &self.count()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Cnt {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Cnt {{ count: {=u16:?} }}", self.count())
    }
}
#[doc = "Combine Channel Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Combine(pub u32);
impl Combine {
    #[doc = "Combine Channels 0 and 1."]
    #[must_use]
    #[inline(always)]
    pub const fn combine(&self, n: usize) -> bool {
        assert!(n < 3usize);
        let offs = 0usize + n * 8usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Combine Channels 0 and 1."]
    #[inline(always)]
    pub const fn set_combine(&mut self, n: usize, val: bool) {
        assert!(n < 3usize);
        let offs = 0usize + n * 8usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Combine Channel 0 and 1 Swap."]
    #[must_use]
    #[inline(always)]
    pub const fn comswap(&self, n: usize) -> bool {
        assert!(n < 3usize);
        let offs = 1usize + n * 8usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Combine Channel 0 and 1 Swap."]
    #[inline(always)]
    pub const fn set_comswap(&mut self, n: usize, val: bool) {
        assert!(n < 3usize);
        let offs = 1usize + n * 8usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Combine {
    #[inline(always)]
    fn default() -> Combine {
        Combine(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Combine {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Combine")
            .field("combine[0]", &self.combine(0usize))
            .field("combine[1]", &self.combine(1usize))
            .field("combine[2]", &self.combine(2usize))
            .field("comswap[0]", &self.comswap(0usize))
            .field("comswap[1]", &self.comswap(1usize))
            .field("comswap[2]", &self.comswap(2usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Combine {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Combine {{ combine[0]: {=bool:?}, combine[1]: {=bool:?}, combine[2]: {=bool:?}, comswap[0]: {=bool:?}, comswap[1]: {=bool:?}, comswap[2]: {=bool:?} }}",
            self.combine(0usize),
            self.combine(1usize),
            self.combine(2usize),
            self.comswap(0usize),
            self.comswap(1usize),
            self.comswap(2usize)
        )
    }
}
#[doc = "Configuration."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Conf(pub u32);
impl Conf {
    #[doc = "Doze Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn dozeen(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Doze Enable."]
    #[inline(always)]
    pub const fn set_dozeen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Debug Mode."]
    #[must_use]
    #[inline(always)]
    pub const fn dbgmode(&self) -> super::super::tpm::vals::Dbgmode {
        let val = (self.0 >> 6usize) & 0x03;
        super::super::tpm::vals::Dbgmode::from_bits(val as u8)
    }
    #[doc = "Debug Mode."]
    #[inline(always)]
    pub const fn set_dbgmode(&mut self, val: super::super::tpm::vals::Dbgmode) {
        self.0 = (self.0 & !(0x03 << 6usize)) | (((val.to_bits() as u32) & 0x03) << 6usize);
    }
    #[doc = "Global Time Base Synchronization."]
    #[must_use]
    #[inline(always)]
    pub const fn gtbsync(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Global Time Base Synchronization."]
    #[inline(always)]
    pub const fn set_gtbsync(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Global time base enable."]
    #[must_use]
    #[inline(always)]
    pub const fn gtbeen(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Global time base enable."]
    #[inline(always)]
    pub const fn set_gtbeen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Counter Start on Trigger."]
    #[must_use]
    #[inline(always)]
    pub const fn csot(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Counter Start on Trigger."]
    #[inline(always)]
    pub const fn set_csot(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Counter Stop On Overflow."]
    #[must_use]
    #[inline(always)]
    pub const fn csoo(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Counter Stop On Overflow."]
    #[inline(always)]
    pub const fn set_csoo(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Counter Reload On Trigger."]
    #[must_use]
    #[inline(always)]
    pub const fn crot(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "Counter Reload On Trigger."]
    #[inline(always)]
    pub const fn set_crot(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "Counter Pause On Trigger."]
    #[must_use]
    #[inline(always)]
    pub const fn cpot(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "Counter Pause On Trigger."]
    #[inline(always)]
    pub const fn set_cpot(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "Trigger Polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn trgpol(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "Trigger Polarity."]
    #[inline(always)]
    pub const fn set_trgpol(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "Trigger Source."]
    #[must_use]
    #[inline(always)]
    pub const fn trgsrc(&self) -> bool {
        let val = (self.0 >> 23usize) & 0x01;
        val != 0
    }
    #[doc = "Trigger Source."]
    #[inline(always)]
    pub const fn set_trgsrc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
    }
    #[doc = "Trigger Select."]
    #[must_use]
    #[inline(always)]
    pub const fn trgsel(&self) -> super::super::tpm::vals::Trgsel {
        let val = (self.0 >> 24usize) & 0x0f;
        super::super::tpm::vals::Trgsel::from_bits(val as u8)
    }
    #[doc = "Trigger Select."]
    #[inline(always)]
    pub const fn set_trgsel(&mut self, val: super::super::tpm::vals::Trgsel) {
        self.0 = (self.0 & !(0x0f << 24usize)) | (((val.to_bits() as u32) & 0x0f) << 24usize);
    }
}
impl Default for Conf {
    #[inline(always)]
    fn default() -> Conf {
        Conf(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Conf {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Conf")
            .field("dozeen", &self.dozeen())
            .field("dbgmode", &self.dbgmode())
            .field("gtbsync", &self.gtbsync())
            .field("gtbeen", &self.gtbeen())
            .field("csot", &self.csot())
            .field("csoo", &self.csoo())
            .field("crot", &self.crot())
            .field("cpot", &self.cpot())
            .field("trgpol", &self.trgpol())
            .field("trgsrc", &self.trgsrc())
            .field("trgsel", &self.trgsel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Conf {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Conf {{ dozeen: {=bool:?}, dbgmode: {:?}, gtbsync: {=bool:?}, gtbeen: {=bool:?}, csot: {=bool:?}, csoo: {=bool:?}, crot: {=bool:?}, cpot: {=bool:?}, trgpol: {=bool:?}, trgsrc: {=bool:?}, trgsel: {:?} }}",
            self.dozeen(),
            self.dbgmode(),
            self.gtbsync(),
            self.gtbeen(),
            self.csot(),
            self.csoo(),
            self.crot(),
            self.cpot(),
            self.trgpol(),
            self.trgsrc(),
            self.trgsel()
        )
    }
}
#[doc = "Channel (n) Status and Control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Csc(pub u32);
impl Csc {
    #[doc = "DMA Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn dma(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "DMA Enable."]
    #[inline(always)]
    pub const fn set_dma(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Edge or Level Select."]
    #[must_use]
    #[inline(always)]
    pub const fn elsa(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Edge or Level Select."]
    #[inline(always)]
    pub const fn set_elsa(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Edge or Level Select."]
    #[must_use]
    #[inline(always)]
    pub const fn elsb(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Edge or Level Select."]
    #[inline(always)]
    pub const fn set_elsb(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Channel Mode Select."]
    #[must_use]
    #[inline(always)]
    pub const fn msa(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Channel Mode Select."]
    #[inline(always)]
    pub const fn set_msa(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Channel Mode Select."]
    #[must_use]
    #[inline(always)]
    pub const fn msb(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Channel Mode Select."]
    #[inline(always)]
    pub const fn set_msb(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Channel Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn chie(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Channel Interrupt Enable."]
    #[inline(always)]
    pub const fn set_chie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Channel Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn chf(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Channel Flag."]
    #[inline(always)]
    pub const fn set_chf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
}
impl Default for Csc {
    #[inline(always)]
    fn default() -> Csc {
        Csc(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Csc {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Csc")
            .field("dma", &self.dma())
            .field("elsa", &self.elsa())
            .field("elsb", &self.elsb())
            .field("msa", &self.msa())
            .field("msb", &self.msb())
            .field("chie", &self.chie())
            .field("chf", &self.chf())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Csc {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Csc {{ dma: {=bool:?}, elsa: {=bool:?}, elsb: {=bool:?}, msa: {=bool:?}, msb: {=bool:?}, chie: {=bool:?}, chf: {=bool:?} }}",
            self.dma(),
            self.elsa(),
            self.elsb(),
            self.msa(),
            self.msb(),
            self.chie(),
            self.chf()
        )
    }
}
#[doc = "Channel (n) Value."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cv(pub u32);
impl Cv {
    #[doc = "Channel Value."]
    #[must_use]
    #[inline(always)]
    pub const fn val(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Channel Value."]
    #[inline(always)]
    pub const fn set_val(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
}
impl Default for Cv {
    #[inline(always)]
    fn default() -> Cv {
        Cv(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Cv {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Cv").field("val", &self.val()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Cv {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Cv {{ val: {=u16:?} }}", self.val())
    }
}
#[doc = "Filter Control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Filter(pub u32);
impl Filter {
    #[doc = "Channel 0 Filter Value."]
    #[must_use]
    #[inline(always)]
    pub const fn ch0fval(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Channel 0 Filter Value."]
    #[inline(always)]
    pub const fn set_ch0fval(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
    #[doc = "Channel 1 Filter Value."]
    #[must_use]
    #[inline(always)]
    pub const fn ch1fval(&self) -> u8 {
        let val = (self.0 >> 4usize) & 0x0f;
        val as u8
    }
    #[doc = "Channel 1 Filter Value."]
    #[inline(always)]
    pub const fn set_ch1fval(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
    }
    #[doc = "Channel 2 Filter Value."]
    #[must_use]
    #[inline(always)]
    pub const fn ch2fval(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0x0f;
        val as u8
    }
    #[doc = "Channel 2 Filter Value."]
    #[inline(always)]
    pub const fn set_ch2fval(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
    }
    #[doc = "Channel 3 Filter Value."]
    #[must_use]
    #[inline(always)]
    pub const fn ch3fval(&self) -> u8 {
        let val = (self.0 >> 12usize) & 0x0f;
        val as u8
    }
    #[doc = "Channel 3 Filter Value."]
    #[inline(always)]
    pub const fn set_ch3fval(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 12usize)) | (((val as u32) & 0x0f) << 12usize);
    }
    #[doc = "Channel 4 Filter Value."]
    #[must_use]
    #[inline(always)]
    pub const fn ch4fval(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x0f;
        val as u8
    }
    #[doc = "Channel 4 Filter Value."]
    #[inline(always)]
    pub const fn set_ch4fval(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 16usize)) | (((val as u32) & 0x0f) << 16usize);
    }
    #[doc = "Channel 5 Filter Value."]
    #[must_use]
    #[inline(always)]
    pub const fn ch5fval(&self) -> u8 {
        let val = (self.0 >> 20usize) & 0x0f;
        val as u8
    }
    #[doc = "Channel 5 Filter Value."]
    #[inline(always)]
    pub const fn set_ch5fval(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 20usize)) | (((val as u32) & 0x0f) << 20usize);
    }
}
impl Default for Filter {
    #[inline(always)]
    fn default() -> Filter {
        Filter(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Filter {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Filter")
            .field("ch0fval", &self.ch0fval())
            .field("ch1fval", &self.ch1fval())
            .field("ch2fval", &self.ch2fval())
            .field("ch3fval", &self.ch3fval())
            .field("ch4fval", &self.ch4fval())
            .field("ch5fval", &self.ch5fval())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Filter {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Filter {{ ch0fval: {=u8:?}, ch1fval: {=u8:?}, ch2fval: {=u8:?}, ch3fval: {=u8:?}, ch4fval: {=u8:?}, ch5fval: {=u8:?} }}",
            self.ch0fval(),
            self.ch1fval(),
            self.ch2fval(),
            self.ch3fval(),
            self.ch4fval(),
            self.ch5fval()
        )
    }
}
#[doc = "Modulo."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mod(pub u32);
impl Mod {
    #[doc = "Modulo value."]
    #[must_use]
    #[inline(always)]
    pub const fn mod_(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Modulo value."]
    #[inline(always)]
    pub const fn set_mod_(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
}
impl Default for Mod {
    #[inline(always)]
    fn default() -> Mod {
        Mod(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Mod {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Mod").field("mod_", &self.mod_()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Mod {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Mod {{ mod_: {=u16:?} }}", self.mod_())
    }
}
#[doc = "Channel Polarity."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pol(pub u32);
impl Pol {
    #[doc = "Channel 0 Polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn pol(&self, n: usize) -> bool {
        assert!(n < 6usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Channel 0 Polarity."]
    #[inline(always)]
    pub const fn set_pol(&mut self, n: usize, val: bool) {
        assert!(n < 6usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Pol {
    #[inline(always)]
    fn default() -> Pol {
        Pol(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Pol {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pol")
            .field("pol[0]", &self.pol(0usize))
            .field("pol[1]", &self.pol(1usize))
            .field("pol[2]", &self.pol(2usize))
            .field("pol[3]", &self.pol(3usize))
            .field("pol[4]", &self.pol(4usize))
            .field("pol[5]", &self.pol(5usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pol {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pol {{ pol[0]: {=bool:?}, pol[1]: {=bool:?}, pol[2]: {=bool:?}, pol[3]: {=bool:?}, pol[4]: {=bool:?}, pol[5]: {=bool:?} }}",
            self.pol(0usize),
            self.pol(1usize),
            self.pol(2usize),
            self.pol(3usize),
            self.pol(4usize),
            self.pol(5usize)
        )
    }
}
#[doc = "Status and Control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sc(pub u32);
impl Sc {
    #[doc = "Prescale Factor Selection."]
    #[must_use]
    #[inline(always)]
    pub const fn ps(&self) -> super::super::tpm::vals::Ps {
        let val = (self.0 >> 0usize) & 0x07;
        super::super::tpm::vals::Ps::from_bits(val as u8)
    }
    #[doc = "Prescale Factor Selection."]
    #[inline(always)]
    pub const fn set_ps(&mut self, val: super::super::tpm::vals::Ps) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Clock Mode Selection."]
    #[must_use]
    #[inline(always)]
    pub const fn cmod(&self) -> super::super::tpm::vals::Cmod {
        let val = (self.0 >> 3usize) & 0x03;
        super::super::tpm::vals::Cmod::from_bits(val as u8)
    }
    #[doc = "Clock Mode Selection."]
    #[inline(always)]
    pub const fn set_cmod(&mut self, val: super::super::tpm::vals::Cmod) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Center-Aligned PWM Select."]
    #[must_use]
    #[inline(always)]
    pub const fn cpwms(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Center-Aligned PWM Select."]
    #[inline(always)]
    pub const fn set_cpwms(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Timer Overflow Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn toie(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Timer Overflow Interrupt Enable."]
    #[inline(always)]
    pub const fn set_toie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Timer Overflow Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn tof(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Timer Overflow Flag."]
    #[inline(always)]
    pub const fn set_tof(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "DMA Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn dma(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "DMA Enable."]
    #[inline(always)]
    pub const fn set_dma(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
}
impl Default for Sc {
    #[inline(always)]
    fn default() -> Sc {
        Sc(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Sc {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sc")
            .field("ps", &self.ps())
            .field("cmod", &self.cmod())
            .field("cpwms", &self.cpwms())
            .field("toie", &self.toie())
            .field("tof", &self.tof())
            .field("dma", &self.dma())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sc {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Sc {{ ps: {:?}, cmod: {:?}, cpwms: {=bool:?}, toie: {=bool:?}, tof: {=bool:?}, dma: {=bool:?} }}",
            self.ps(),
            self.cmod(),
            self.cpwms(),
            self.toie(),
            self.tof(),
            self.dma()
        )
    }
}
#[doc = "Capture and Compare Status."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Status(pub u32);
impl Status {
    #[doc = "Channel 0 Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn chf(&self, n: usize) -> bool {
        assert!(n < 6usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Channel 0 Flag."]
    #[inline(always)]
    pub const fn set_chf(&mut self, n: usize, val: bool) {
        assert!(n < 6usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Timer Overflow Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn tof(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Timer Overflow Flag."]
    #[inline(always)]
    pub const fn set_tof(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
}
impl Default for Status {
    #[inline(always)]
    fn default() -> Status {
        Status(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Status {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Status")
            .field("chf[0]", &self.chf(0usize))
            .field("chf[1]", &self.chf(1usize))
            .field("chf[2]", &self.chf(2usize))
            .field("chf[3]", &self.chf(3usize))
            .field("chf[4]", &self.chf(4usize))
            .field("chf[5]", &self.chf(5usize))
            .field("tof", &self.tof())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Status {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Status {{ chf[0]: {=bool:?}, chf[1]: {=bool:?}, chf[2]: {=bool:?}, chf[3]: {=bool:?}, chf[4]: {=bool:?}, chf[5]: {=bool:?}, tof: {=bool:?} }}",
            self.chf(0usize),
            self.chf(1usize),
            self.chf(2usize),
            self.chf(3usize),
            self.chf(4usize),
            self.chf(5usize),
            self.tof()
        )
    }
}
