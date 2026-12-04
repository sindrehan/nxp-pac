#[doc = "Peripheral Additional Info register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Addinfo(pub u8);
impl Addinfo {
    #[doc = "This bit is set if host mode is enabled."]
    #[must_use]
    #[inline(always)]
    pub const fn iehost(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "This bit is set if host mode is enabled."]
    #[inline(always)]
    pub const fn set_iehost(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
}
impl Default for Addinfo {
    #[inline(always)]
    fn default() -> Addinfo {
        Addinfo(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Addinfo {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Addinfo")
            .field("iehost", &self.iehost())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Addinfo {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Addinfo {{ iehost: {=bool:?} }}", self.iehost())
    }
}
#[doc = "Address register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Addr(pub u8);
impl Addr {
    #[doc = "USB Address."]
    #[must_use]
    #[inline(always)]
    pub const fn addr(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x7f;
        val as u8
    }
    #[doc = "USB Address."]
    #[inline(always)]
    pub const fn set_addr(&mut self, val: u8) {
        self.0 = (self.0 & !(0x7f << 0usize)) | (((val as u8) & 0x7f) << 0usize);
    }
    #[doc = "Low Speed Enable bit."]
    #[must_use]
    #[inline(always)]
    pub const fn lsen(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Low Speed Enable bit."]
    #[inline(always)]
    pub const fn set_lsen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for Addr {
    #[inline(always)]
    fn default() -> Addr {
        Addr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Addr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Addr")
            .field("addr", &self.addr())
            .field("lsen", &self.lsen())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Addr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Addr {{ addr: {=u8:?}, lsen: {=bool:?} }}",
            self.addr(),
            self.lsen()
        )
    }
}
#[doc = "BDT Page register 1."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Bdtpage1(pub u8);
impl Bdtpage1 {
    #[doc = "Provides address bits 15 through 9 of the BDT base address."]
    #[must_use]
    #[inline(always)]
    pub const fn bdtba(&self) -> u8 {
        let val = (self.0 >> 1usize) & 0x7f;
        val as u8
    }
    #[doc = "Provides address bits 15 through 9 of the BDT base address."]
    #[inline(always)]
    pub const fn set_bdtba(&mut self, val: u8) {
        self.0 = (self.0 & !(0x7f << 1usize)) | (((val as u8) & 0x7f) << 1usize);
    }
}
impl Default for Bdtpage1 {
    #[inline(always)]
    fn default() -> Bdtpage1 {
        Bdtpage1(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Bdtpage1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Bdtpage1")
            .field("bdtba", &self.bdtba())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Bdtpage1 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Bdtpage1 {{ bdtba: {=u8:?} }}", self.bdtba())
    }
}
#[doc = "BDT Page Register 2."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Bdtpage2(pub u8);
impl Bdtpage2 {
    #[doc = "Provides address bits 23 through 16 of the BDT base address that defines the location of Buffer Descriptor Table resides in system memory."]
    #[must_use]
    #[inline(always)]
    pub const fn bdtba(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Provides address bits 23 through 16 of the BDT base address that defines the location of Buffer Descriptor Table resides in system memory."]
    #[inline(always)]
    pub const fn set_bdtba(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u8) & 0xff) << 0usize);
    }
}
impl Default for Bdtpage2 {
    #[inline(always)]
    fn default() -> Bdtpage2 {
        Bdtpage2(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Bdtpage2 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Bdtpage2")
            .field("bdtba", &self.bdtba())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Bdtpage2 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Bdtpage2 {{ bdtba: {=u8:?} }}", self.bdtba())
    }
}
#[doc = "BDT Page Register 3."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Bdtpage3(pub u8);
impl Bdtpage3 {
    #[doc = "Provides address bits 31 through 24 of the BDT base address that defines the location of Buffer Descriptor Table resides in system memory."]
    #[must_use]
    #[inline(always)]
    pub const fn bdtba(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Provides address bits 31 through 24 of the BDT base address that defines the location of Buffer Descriptor Table resides in system memory."]
    #[inline(always)]
    pub const fn set_bdtba(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u8) & 0xff) << 0usize);
    }
}
impl Default for Bdtpage3 {
    #[inline(always)]
    fn default() -> Bdtpage3 {
        Bdtpage3(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Bdtpage3 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Bdtpage3")
            .field("bdtba", &self.bdtba())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Bdtpage3 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Bdtpage3 {{ bdtba: {=u8:?} }}", self.bdtba())
    }
}
#[doc = "USB Clock recovery control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkRecoverCtrl(pub u8);
impl ClkRecoverCtrl {
    #[doc = "Restart from IFR trim value."]
    #[must_use]
    #[inline(always)]
    pub const fn restart_ifrtrim_en(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Restart from IFR trim value."]
    #[inline(always)]
    pub const fn set_restart_ifrtrim_en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "Reset/resume to rough phase enable."]
    #[must_use]
    #[inline(always)]
    pub const fn reset_resume_rough_en(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Reset/resume to rough phase enable."]
    #[inline(always)]
    pub const fn set_reset_resume_rough_en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
    #[doc = "Crystal-less USB enable."]
    #[must_use]
    #[inline(always)]
    pub const fn clock_recover_en(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Crystal-less USB enable."]
    #[inline(always)]
    pub const fn set_clock_recover_en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for ClkRecoverCtrl {
    #[inline(always)]
    fn default() -> ClkRecoverCtrl {
        ClkRecoverCtrl(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for ClkRecoverCtrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("ClkRecoverCtrl")
            .field("restart_ifrtrim_en", &self.restart_ifrtrim_en())
            .field("reset_resume_rough_en", &self.reset_resume_rough_en())
            .field("clock_recover_en", &self.clock_recover_en())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for ClkRecoverCtrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "ClkRecoverCtrl {{ restart_ifrtrim_en: {=bool:?}, reset_resume_rough_en: {=bool:?}, clock_recover_en: {=bool:?} }}",
            self.restart_ifrtrim_en(),
            self.reset_resume_rough_en(),
            self.clock_recover_en()
        )
    }
}
#[doc = "Clock recovery combined interrupt enable."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkRecoverIntEn(pub u8);
impl ClkRecoverIntEn {
    #[doc = "Determines whether OVF_ERROR condition signal is used in generation of USB_CLK_RECOVERY_INT."]
    #[must_use]
    #[inline(always)]
    pub const fn ovf_error_en(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Determines whether OVF_ERROR condition signal is used in generation of USB_CLK_RECOVERY_INT."]
    #[inline(always)]
    pub const fn set_ovf_error_en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u8) & 0x01) << 4usize);
    }
}
impl Default for ClkRecoverIntEn {
    #[inline(always)]
    fn default() -> ClkRecoverIntEn {
        ClkRecoverIntEn(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for ClkRecoverIntEn {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("ClkRecoverIntEn")
            .field("ovf_error_en", &self.ovf_error_en())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for ClkRecoverIntEn {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "ClkRecoverIntEn {{ ovf_error_en: {=bool:?} }}",
            self.ovf_error_en()
        )
    }
}
#[doc = "Clock recovery separated interrupt status."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkRecoverIntStatus(pub u8);
impl ClkRecoverIntStatus {
    #[doc = "Indicates that the USB clock recovery algorithm has detected that the frequency trim adjustment needed for the IRC48M output clock is outside the available TRIM_FINE adjustment range for the IRC48M module."]
    #[must_use]
    #[inline(always)]
    pub const fn ovf_error(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Indicates that the USB clock recovery algorithm has detected that the frequency trim adjustment needed for the IRC48M output clock is outside the available TRIM_FINE adjustment range for the IRC48M module."]
    #[inline(always)]
    pub const fn set_ovf_error(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u8) & 0x01) << 4usize);
    }
}
impl Default for ClkRecoverIntStatus {
    #[inline(always)]
    fn default() -> ClkRecoverIntStatus {
        ClkRecoverIntStatus(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for ClkRecoverIntStatus {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("ClkRecoverIntStatus")
            .field("ovf_error", &self.ovf_error())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for ClkRecoverIntStatus {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "ClkRecoverIntStatus {{ ovf_error: {=bool:?} }}",
            self.ovf_error()
        )
    }
}
#[doc = "IRC48M oscillator enable register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClkRecoverIrcEn(pub u8);
impl ClkRecoverIrcEn {
    #[doc = "IRC48M regulator enable This bit is used to enable the local analog regulator for IRC48M module."]
    #[must_use]
    #[inline(always)]
    pub const fn reg_en(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "IRC48M regulator enable This bit is used to enable the local analog regulator for IRC48M module."]
    #[inline(always)]
    pub const fn set_reg_en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "IRC48M enable This bit is used to enable the on-chip IRC48M module to generate clocks for crystal-less USB."]
    #[must_use]
    #[inline(always)]
    pub const fn irc_en(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "IRC48M enable This bit is used to enable the on-chip IRC48M module to generate clocks for crystal-less USB."]
    #[inline(always)]
    pub const fn set_irc_en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u8) & 0x01) << 1usize);
    }
}
impl Default for ClkRecoverIrcEn {
    #[inline(always)]
    fn default() -> ClkRecoverIrcEn {
        ClkRecoverIrcEn(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for ClkRecoverIrcEn {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("ClkRecoverIrcEn")
            .field("reg_en", &self.reg_en())
            .field("irc_en", &self.irc_en())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for ClkRecoverIrcEn {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "ClkRecoverIrcEn {{ reg_en: {=bool:?}, irc_en: {=bool:?} }}",
            self.reg_en(),
            self.irc_en()
        )
    }
}
#[doc = "USB OTG Control register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Control(pub u8);
impl Control {
    #[doc = "Provides control of the DP Pullup in USBOTG, if USB is configured in non-OTG device mode."]
    #[must_use]
    #[inline(always)]
    pub const fn dppullupnonotg(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Provides control of the DP Pullup in USBOTG, if USB is configured in non-OTG device mode."]
    #[inline(always)]
    pub const fn set_dppullupnonotg(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u8) & 0x01) << 4usize);
    }
}
impl Default for Control {
    #[inline(always)]
    fn default() -> Control {
        Control(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Control {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Control")
            .field("dppullupnonotg", &self.dppullupnonotg())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Control {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Control {{ dppullupnonotg: {=bool:?} }}",
            self.dppullupnonotg()
        )
    }
}
#[doc = "Control register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctl(pub u8);
impl Ctl {
    #[doc = "USB Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn usbensofen(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "USB Enable."]
    #[inline(always)]
    pub const fn set_usbensofen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "Setting this bit to 1 resets all the BDT ODD ping/pong fields to 0, which then specifies the EVEN BDT bank."]
    #[must_use]
    #[inline(always)]
    pub const fn oddrst(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Setting this bit to 1 resets all the BDT ODD ping/pong fields to 0, which then specifies the EVEN BDT bank."]
    #[inline(always)]
    pub const fn set_oddrst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u8) & 0x01) << 1usize);
    }
    #[doc = "When set to 1 this bit enables the USB Module to execute resume signaling."]
    #[must_use]
    #[inline(always)]
    pub const fn resume(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "When set to 1 this bit enables the USB Module to execute resume signaling."]
    #[inline(always)]
    pub const fn set_resume(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u8) & 0x01) << 2usize);
    }
    #[doc = "When set to 1, this bit enables the USB Module to operate in Host mode."]
    #[must_use]
    #[inline(always)]
    pub const fn hostmodeen(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "When set to 1, this bit enables the USB Module to operate in Host mode."]
    #[inline(always)]
    pub const fn set_hostmodeen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u8) & 0x01) << 3usize);
    }
    #[doc = "Setting this bit enables the USB Module to generate USB reset signaling."]
    #[must_use]
    #[inline(always)]
    pub const fn reset(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Setting this bit enables the USB Module to generate USB reset signaling."]
    #[inline(always)]
    pub const fn set_reset(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u8) & 0x01) << 4usize);
    }
    #[doc = "In Host mode, TOKEN_BUSY is set when the USB module is busy executing a USB token."]
    #[must_use]
    #[inline(always)]
    pub const fn txsuspendtokenbusy(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "In Host mode, TOKEN_BUSY is set when the USB module is busy executing a USB token."]
    #[inline(always)]
    pub const fn set_txsuspendtokenbusy(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "Live USB Single Ended Zero signal."]
    #[must_use]
    #[inline(always)]
    pub const fn se0(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Live USB Single Ended Zero signal."]
    #[inline(always)]
    pub const fn set_se0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
    #[doc = "Live USB differential receiver JSTATE signal."]
    #[must_use]
    #[inline(always)]
    pub const fn jstate(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Live USB differential receiver JSTATE signal."]
    #[inline(always)]
    pub const fn set_jstate(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for Ctl {
    #[inline(always)]
    fn default() -> Ctl {
        Ctl(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ctl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ctl")
            .field("usbensofen", &self.usbensofen())
            .field("oddrst", &self.oddrst())
            .field("resume", &self.resume())
            .field("hostmodeen", &self.hostmodeen())
            .field("reset", &self.reset())
            .field("txsuspendtokenbusy", &self.txsuspendtokenbusy())
            .field("se0", &self.se0())
            .field("jstate", &self.jstate())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ctl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ctl {{ usbensofen: {=bool:?}, oddrst: {=bool:?}, resume: {=bool:?}, hostmodeen: {=bool:?}, reset: {=bool:?}, txsuspendtokenbusy: {=bool:?}, se0: {=bool:?}, jstate: {=bool:?} }}",
            self.usbensofen(),
            self.oddrst(),
            self.resume(),
            self.hostmodeen(),
            self.reset(),
            self.txsuspendtokenbusy(),
            self.se0(),
            self.jstate()
        )
    }
}
#[doc = "Endpoint Control register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Endpt(pub u8);
impl Endpt {
    #[doc = "When set this bit enables an endpoint to perform handshaking during a transaction to this endpoint."]
    #[must_use]
    #[inline(always)]
    pub const fn ephshk(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "When set this bit enables an endpoint to perform handshaking during a transaction to this endpoint."]
    #[inline(always)]
    pub const fn set_ephshk(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "When set, this bit indicates that the endpoint is stalled."]
    #[must_use]
    #[inline(always)]
    pub const fn epstall(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "When set, this bit indicates that the endpoint is stalled."]
    #[inline(always)]
    pub const fn set_epstall(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u8) & 0x01) << 1usize);
    }
    #[doc = "This bit, when set, enables the endpoint for TX transfers. See."]
    #[must_use]
    #[inline(always)]
    pub const fn eptxen(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "This bit, when set, enables the endpoint for TX transfers. See."]
    #[inline(always)]
    pub const fn set_eptxen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u8) & 0x01) << 2usize);
    }
    #[doc = "This bit, when set, enables the endpoint for RX transfers. See."]
    #[must_use]
    #[inline(always)]
    pub const fn eprxen(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "This bit, when set, enables the endpoint for RX transfers. See."]
    #[inline(always)]
    pub const fn set_eprxen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u8) & 0x01) << 3usize);
    }
    #[doc = "This bit, when set, disables control (SETUP) transfers."]
    #[must_use]
    #[inline(always)]
    pub const fn epctldis(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "This bit, when set, disables control (SETUP) transfers."]
    #[inline(always)]
    pub const fn set_epctldis(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u8) & 0x01) << 4usize);
    }
    #[doc = "This is a Host mode only bit and is present in the control register for endpoint 0 (ENDPT0) only."]
    #[must_use]
    #[inline(always)]
    pub const fn retrydis(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "This is a Host mode only bit and is present in the control register for endpoint 0 (ENDPT0) only."]
    #[inline(always)]
    pub const fn set_retrydis(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
    #[doc = "Host without a hub This is a Host mode only field and is present in the control register for endpoint 0 (ENDPT0) only."]
    #[must_use]
    #[inline(always)]
    pub const fn hostwohub(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Host without a hub This is a Host mode only field and is present in the control register for endpoint 0 (ENDPT0) only."]
    #[inline(always)]
    pub const fn set_hostwohub(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for Endpt {
    #[inline(always)]
    fn default() -> Endpt {
        Endpt(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Endpt {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Endpt")
            .field("ephshk", &self.ephshk())
            .field("epstall", &self.epstall())
            .field("eptxen", &self.eptxen())
            .field("eprxen", &self.eprxen())
            .field("epctldis", &self.epctldis())
            .field("retrydis", &self.retrydis())
            .field("hostwohub", &self.hostwohub())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Endpt {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Endpt {{ ephshk: {=bool:?}, epstall: {=bool:?}, eptxen: {=bool:?}, eprxen: {=bool:?}, epctldis: {=bool:?}, retrydis: {=bool:?}, hostwohub: {=bool:?} }}",
            self.ephshk(),
            self.epstall(),
            self.eptxen(),
            self.eprxen(),
            self.epctldis(),
            self.retrydis(),
            self.hostwohub()
        )
    }
}
#[doc = "Error Interrupt Enable register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Erren(pub u8);
impl Erren {
    #[doc = "PIDERR Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn piderren(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "PIDERR Interrupt Enable."]
    #[inline(always)]
    pub const fn set_piderren(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "CRC5/EOF Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn crc5eofen(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "CRC5/EOF Interrupt Enable."]
    #[inline(always)]
    pub const fn set_crc5eofen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u8) & 0x01) << 1usize);
    }
    #[doc = "CRC16 Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn crc16en(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "CRC16 Interrupt Enable."]
    #[inline(always)]
    pub const fn set_crc16en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u8) & 0x01) << 2usize);
    }
    #[doc = "DFN8 Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn dfn8en(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "DFN8 Interrupt Enable."]
    #[inline(always)]
    pub const fn set_dfn8en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u8) & 0x01) << 3usize);
    }
    #[doc = "BTOERR Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn btoerren(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "BTOERR Interrupt Enable."]
    #[inline(always)]
    pub const fn set_btoerren(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u8) & 0x01) << 4usize);
    }
    #[doc = "DMAERR Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn dmaerren(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "DMAERR Interrupt Enable."]
    #[inline(always)]
    pub const fn set_dmaerren(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "OWNERR Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn ownerren(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "OWNERR Interrupt Enable."]
    #[inline(always)]
    pub const fn set_ownerren(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
    #[doc = "BTSERR Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn btserren(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "BTSERR Interrupt Enable."]
    #[inline(always)]
    pub const fn set_btserren(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for Erren {
    #[inline(always)]
    fn default() -> Erren {
        Erren(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Erren {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Erren")
            .field("piderren", &self.piderren())
            .field("crc5eofen", &self.crc5eofen())
            .field("crc16en", &self.crc16en())
            .field("dfn8en", &self.dfn8en())
            .field("btoerren", &self.btoerren())
            .field("dmaerren", &self.dmaerren())
            .field("ownerren", &self.ownerren())
            .field("btserren", &self.btserren())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Erren {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Erren {{ piderren: {=bool:?}, crc5eofen: {=bool:?}, crc16en: {=bool:?}, dfn8en: {=bool:?}, btoerren: {=bool:?}, dmaerren: {=bool:?}, ownerren: {=bool:?}, btserren: {=bool:?} }}",
            self.piderren(),
            self.crc5eofen(),
            self.crc16en(),
            self.dfn8en(),
            self.btoerren(),
            self.dmaerren(),
            self.ownerren(),
            self.btserren()
        )
    }
}
#[doc = "Error Interrupt Status register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Errstat(pub u8);
impl Errstat {
    #[doc = "This bit is set when the PID check field fails."]
    #[must_use]
    #[inline(always)]
    pub const fn piderr(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "This bit is set when the PID check field fails."]
    #[inline(always)]
    pub const fn set_piderr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "This error interrupt has two functions."]
    #[must_use]
    #[inline(always)]
    pub const fn crc5eof(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "This error interrupt has two functions."]
    #[inline(always)]
    pub const fn set_crc5eof(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u8) & 0x01) << 1usize);
    }
    #[doc = "This bit is set when a data packet is rejected due to a CRC16 error."]
    #[must_use]
    #[inline(always)]
    pub const fn crc16(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "This bit is set when a data packet is rejected due to a CRC16 error."]
    #[inline(always)]
    pub const fn set_crc16(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u8) & 0x01) << 2usize);
    }
    #[doc = "This bit is set if the data field received was not 8 bits in length."]
    #[must_use]
    #[inline(always)]
    pub const fn dfn8(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "This bit is set if the data field received was not 8 bits in length."]
    #[inline(always)]
    pub const fn set_dfn8(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u8) & 0x01) << 3usize);
    }
    #[doc = "This bit is set when a bus turnaround timeout error occurs."]
    #[must_use]
    #[inline(always)]
    pub const fn btoerr(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "This bit is set when a bus turnaround timeout error occurs."]
    #[inline(always)]
    pub const fn set_btoerr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u8) & 0x01) << 4usize);
    }
    #[doc = "This bit is set if the USB Module has requested a DMA access to read a new BDT but has not been given the bus before it needs to receive or transmit data."]
    #[must_use]
    #[inline(always)]
    pub const fn dmaerr(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "This bit is set if the USB Module has requested a DMA access to read a new BDT but has not been given the bus before it needs to receive or transmit data."]
    #[inline(always)]
    pub const fn set_dmaerr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "This field is valid when the USB Module is operating in peripheral mode (CTL\\[HOSTMODEEN\\]=0)."]
    #[must_use]
    #[inline(always)]
    pub const fn ownerr(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "This field is valid when the USB Module is operating in peripheral mode (CTL\\[HOSTMODEEN\\]=0)."]
    #[inline(always)]
    pub const fn set_ownerr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
    #[doc = "This bit is set when a bit stuff error is detected."]
    #[must_use]
    #[inline(always)]
    pub const fn btserr(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "This bit is set when a bit stuff error is detected."]
    #[inline(always)]
    pub const fn set_btserr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for Errstat {
    #[inline(always)]
    fn default() -> Errstat {
        Errstat(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Errstat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Errstat")
            .field("piderr", &self.piderr())
            .field("crc5eof", &self.crc5eof())
            .field("crc16", &self.crc16())
            .field("dfn8", &self.dfn8())
            .field("btoerr", &self.btoerr())
            .field("dmaerr", &self.dmaerr())
            .field("ownerr", &self.ownerr())
            .field("btserr", &self.btserr())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Errstat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Errstat {{ piderr: {=bool:?}, crc5eof: {=bool:?}, crc16: {=bool:?}, dfn8: {=bool:?}, btoerr: {=bool:?}, dmaerr: {=bool:?}, ownerr: {=bool:?}, btserr: {=bool:?} }}",
            self.piderr(),
            self.crc5eof(),
            self.crc16(),
            self.dfn8(),
            self.btoerr(),
            self.dmaerr(),
            self.ownerr(),
            self.btserr()
        )
    }
}
#[doc = "Frame Number register High."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Frmnumh(pub u8);
impl Frmnumh {
    #[doc = "This 3-bit field and the 8-bit field in the Frame Number Register Low are used to compute the address where the current Buffer Descriptor Table (BDT) resides in system memory."]
    #[must_use]
    #[inline(always)]
    pub const fn frm(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x07;
        val as u8
    }
    #[doc = "This 3-bit field and the 8-bit field in the Frame Number Register Low are used to compute the address where the current Buffer Descriptor Table (BDT) resides in system memory."]
    #[inline(always)]
    pub const fn set_frm(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u8) & 0x07) << 0usize);
    }
}
impl Default for Frmnumh {
    #[inline(always)]
    fn default() -> Frmnumh {
        Frmnumh(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Frmnumh {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Frmnumh").field("frm", &self.frm()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Frmnumh {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Frmnumh {{ frm: {=u8:?} }}", self.frm())
    }
}
#[doc = "Frame Number register Low."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Frmnuml(pub u8);
impl Frmnuml {
    #[doc = "This 8-bit field and the 3-bit field in the Frame Number Register High are used to compute the address where the current Buffer Descriptor Table (BDT) resides in system memory."]
    #[must_use]
    #[inline(always)]
    pub const fn frm(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "This 8-bit field and the 3-bit field in the Frame Number Register High are used to compute the address where the current Buffer Descriptor Table (BDT) resides in system memory."]
    #[inline(always)]
    pub const fn set_frm(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u8) & 0xff) << 0usize);
    }
}
impl Default for Frmnuml {
    #[inline(always)]
    fn default() -> Frmnuml {
        Frmnuml(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Frmnuml {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Frmnuml").field("frm", &self.frm()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Frmnuml {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Frmnuml {{ frm: {=u8:?} }}", self.frm())
    }
}
#[doc = "Peripheral ID Complement register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Idcomp(pub u8);
impl Idcomp {
    #[doc = "Ones' complement of PERID\\[ID\\] bits."]
    #[must_use]
    #[inline(always)]
    pub const fn nid(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x3f;
        val as u8
    }
    #[doc = "Ones' complement of PERID\\[ID\\] bits."]
    #[inline(always)]
    pub const fn set_nid(&mut self, val: u8) {
        self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u8) & 0x3f) << 0usize);
    }
}
impl Default for Idcomp {
    #[inline(always)]
    fn default() -> Idcomp {
        Idcomp(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Idcomp {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Idcomp").field("nid", &self.nid()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Idcomp {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Idcomp {{ nid: {=u8:?} }}", self.nid())
    }
}
#[doc = "Interrupt Enable register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Inten(pub u8);
impl Inten {
    #[doc = "USBRST Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn usbrsten(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "USBRST Interrupt Enable."]
    #[inline(always)]
    pub const fn set_usbrsten(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "ERROR Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn erroren(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "ERROR Interrupt Enable."]
    #[inline(always)]
    pub const fn set_erroren(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u8) & 0x01) << 1usize);
    }
    #[doc = "SOFTOK Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn softoken(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "SOFTOK Interrupt Enable."]
    #[inline(always)]
    pub const fn set_softoken(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u8) & 0x01) << 2usize);
    }
    #[doc = "TOKDNE Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn tokdneen(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "TOKDNE Interrupt Enable."]
    #[inline(always)]
    pub const fn set_tokdneen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u8) & 0x01) << 3usize);
    }
    #[doc = "SLEEP Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn sleepen(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "SLEEP Interrupt Enable."]
    #[inline(always)]
    pub const fn set_sleepen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u8) & 0x01) << 4usize);
    }
    #[doc = "RESUME Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn resumeen(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "RESUME Interrupt Enable."]
    #[inline(always)]
    pub const fn set_resumeen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "ATTACH Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn attachen(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "ATTACH Interrupt Enable."]
    #[inline(always)]
    pub const fn set_attachen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
    #[doc = "STALL Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn stallen(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "STALL Interrupt Enable."]
    #[inline(always)]
    pub const fn set_stallen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for Inten {
    #[inline(always)]
    fn default() -> Inten {
        Inten(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Inten {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Inten")
            .field("usbrsten", &self.usbrsten())
            .field("erroren", &self.erroren())
            .field("softoken", &self.softoken())
            .field("tokdneen", &self.tokdneen())
            .field("sleepen", &self.sleepen())
            .field("resumeen", &self.resumeen())
            .field("attachen", &self.attachen())
            .field("stallen", &self.stallen())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Inten {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Inten {{ usbrsten: {=bool:?}, erroren: {=bool:?}, softoken: {=bool:?}, tokdneen: {=bool:?}, sleepen: {=bool:?}, resumeen: {=bool:?}, attachen: {=bool:?}, stallen: {=bool:?} }}",
            self.usbrsten(),
            self.erroren(),
            self.softoken(),
            self.tokdneen(),
            self.sleepen(),
            self.resumeen(),
            self.attachen(),
            self.stallen()
        )
    }
}
#[doc = "Interrupt Status register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Istat(pub u8);
impl Istat {
    #[doc = "This bit is set when the USB Module has decoded a valid USB reset."]
    #[must_use]
    #[inline(always)]
    pub const fn usbrst(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "This bit is set when the USB Module has decoded a valid USB reset."]
    #[inline(always)]
    pub const fn set_usbrst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "This bit is set when any of the error conditions within Error Interrupt Status (ERRSTAT) register occur."]
    #[must_use]
    #[inline(always)]
    pub const fn error(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "This bit is set when any of the error conditions within Error Interrupt Status (ERRSTAT) register occur."]
    #[inline(always)]
    pub const fn set_error(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u8) & 0x01) << 1usize);
    }
    #[doc = "This bit is set when the USB Module receives a Start Of Frame (SOF) token."]
    #[must_use]
    #[inline(always)]
    pub const fn softok(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "This bit is set when the USB Module receives a Start Of Frame (SOF) token."]
    #[inline(always)]
    pub const fn set_softok(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u8) & 0x01) << 2usize);
    }
    #[doc = "This bit is set when the current token being processed has completed."]
    #[must_use]
    #[inline(always)]
    pub const fn tokdne(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "This bit is set when the current token being processed has completed."]
    #[inline(always)]
    pub const fn set_tokdne(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u8) & 0x01) << 3usize);
    }
    #[doc = "This bit is set when the USB Module detects a constant idle on the USB bus for 3 ms."]
    #[must_use]
    #[inline(always)]
    pub const fn sleep(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "This bit is set when the USB Module detects a constant idle on the USB bus for 3 ms."]
    #[inline(always)]
    pub const fn set_sleep(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u8) & 0x01) << 4usize);
    }
    #[doc = "This bit is set when a K-state is observed on the DP/DM signals for 2."]
    #[must_use]
    #[inline(always)]
    pub const fn resume(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "This bit is set when a K-state is observed on the DP/DM signals for 2."]
    #[inline(always)]
    pub const fn set_resume(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "Attach Interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn attach(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Attach Interrupt."]
    #[inline(always)]
    pub const fn set_attach(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
    #[doc = "Stall Interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn stall(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Stall Interrupt."]
    #[inline(always)]
    pub const fn set_stall(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for Istat {
    #[inline(always)]
    fn default() -> Istat {
        Istat(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Istat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Istat")
            .field("usbrst", &self.usbrst())
            .field("error", &self.error())
            .field("softok", &self.softok())
            .field("tokdne", &self.tokdne())
            .field("sleep", &self.sleep())
            .field("resume", &self.resume())
            .field("attach", &self.attach())
            .field("stall", &self.stall())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Istat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Istat {{ usbrst: {=bool:?}, error: {=bool:?}, softok: {=bool:?}, tokdne: {=bool:?}, sleep: {=bool:?}, resume: {=bool:?}, attach: {=bool:?}, stall: {=bool:?} }}",
            self.usbrst(),
            self.error(),
            self.softok(),
            self.tokdne(),
            self.sleep(),
            self.resume(),
            self.attach(),
            self.stall()
        )
    }
}
#[doc = "Keep Alive mode control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct KeepAliveCtrl(pub u8);
impl KeepAliveCtrl {
    #[doc = "Global enable for USB_KEEP_ALIVE mode."]
    #[must_use]
    #[inline(always)]
    pub const fn keep_alive_en(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Global enable for USB_KEEP_ALIVE mode."]
    #[inline(always)]
    pub const fn set_keep_alive_en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "When set to 1, during KEEP_ALIVE mode, if received token is not SETUP, the OWN bit of current BD will be forced to 0, so usb core will respond with NAK."]
    #[must_use]
    #[inline(always)]
    pub const fn own_overrd_en(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "When set to 1, during KEEP_ALIVE mode, if received token is not SETUP, the OWN bit of current BD will be forced to 0, so usb core will respond with NAK."]
    #[inline(always)]
    pub const fn set_own_overrd_en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u8) & 0x01) << 1usize);
    }
    #[doc = "During KEEP_ALIVE mode, a bus access by the USB controller to a memory location outside the USB SRAM will cause the bus access to stall until KEEP_ALIVE mode is exited."]
    #[must_use]
    #[inline(always)]
    pub const fn wake_req_en(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "During KEEP_ALIVE mode, a bus access by the USB controller to a memory location outside the USB SRAM will cause the bus access to stall until KEEP_ALIVE mode is exited."]
    #[inline(always)]
    pub const fn set_wake_req_en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u8) & 0x01) << 3usize);
    }
    #[doc = "Wakeup Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn wake_int_en(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Wakeup Interrupt Enable."]
    #[inline(always)]
    pub const fn set_wake_int_en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u8) & 0x01) << 4usize);
    }
    #[doc = "Wakeup Interrupt Status."]
    #[must_use]
    #[inline(always)]
    pub const fn wake_int_sts(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Wakeup Interrupt Status."]
    #[inline(always)]
    pub const fn set_wake_int_sts(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for KeepAliveCtrl {
    #[inline(always)]
    fn default() -> KeepAliveCtrl {
        KeepAliveCtrl(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for KeepAliveCtrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("KeepAliveCtrl")
            .field("keep_alive_en", &self.keep_alive_en())
            .field("own_overrd_en", &self.own_overrd_en())
            .field("wake_req_en", &self.wake_req_en())
            .field("wake_int_en", &self.wake_int_en())
            .field("wake_int_sts", &self.wake_int_sts())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for KeepAliveCtrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "KeepAliveCtrl {{ keep_alive_en: {=bool:?}, own_overrd_en: {=bool:?}, wake_req_en: {=bool:?}, wake_int_en: {=bool:?}, wake_int_sts: {=bool:?} }}",
            self.keep_alive_en(),
            self.own_overrd_en(),
            self.wake_req_en(),
            self.wake_int_en(),
            self.wake_int_sts()
        )
    }
}
#[doc = "Keep Alive mode wakeup control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct KeepAliveWkctrl(pub u8);
impl KeepAliveWkctrl {
    #[doc = "Software configure it to which token can wakeup usb during KEEP_ALIVE mode."]
    #[must_use]
    #[inline(always)]
    pub const fn wake_on_this(&self) -> super::vals::WakeOnThis {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::WakeOnThis::from_bits(val as u8)
    }
    #[doc = "Software configure it to which token can wakeup usb during KEEP_ALIVE mode."]
    #[inline(always)]
    pub const fn set_wake_on_this(&mut self, val: super::vals::WakeOnThis) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u8) & 0x0f) << 0usize);
    }
    #[doc = "Indicates which endpoint causes the wakeup interrupt. Reset to 0, software read only."]
    #[must_use]
    #[inline(always)]
    pub const fn wake_endpt(&self) -> u8 {
        let val = (self.0 >> 4usize) & 0x0f;
        val as u8
    }
    #[doc = "Indicates which endpoint causes the wakeup interrupt. Reset to 0, software read only."]
    #[inline(always)]
    pub const fn set_wake_endpt(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u8) & 0x0f) << 4usize);
    }
}
impl Default for KeepAliveWkctrl {
    #[inline(always)]
    fn default() -> KeepAliveWkctrl {
        KeepAliveWkctrl(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for KeepAliveWkctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("KeepAliveWkctrl")
            .field("wake_on_this", &self.wake_on_this())
            .field("wake_endpt", &self.wake_endpt())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for KeepAliveWkctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "KeepAliveWkctrl {{ wake_on_this: {:?}, wake_endpt: {=u8:?} }}",
            self.wake_on_this(),
            self.wake_endpt()
        )
    }
}
#[doc = "Miscellaneous Control register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Miscctrl(pub u8);
impl Miscctrl {
    #[doc = "Dynamic SOF Threshold Compare mode."]
    #[must_use]
    #[inline(always)]
    pub const fn sofdynthld(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Dynamic SOF Threshold Compare mode."]
    #[inline(always)]
    pub const fn set_sofdynthld(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "SOF_TOK Interrupt Generation Mode Select."]
    #[must_use]
    #[inline(always)]
    pub const fn sofbusset(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "SOF_TOK Interrupt Generation Mode Select."]
    #[inline(always)]
    pub const fn set_sofbusset(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u8) & 0x01) << 1usize);
    }
    #[doc = "OWN Error Detect for ISO IN / ISO OUT Disable."]
    #[must_use]
    #[inline(always)]
    pub const fn ownerrisodis(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "OWN Error Detect for ISO IN / ISO OUT Disable."]
    #[inline(always)]
    pub const fn set_ownerrisodis(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u8) & 0x01) << 2usize);
    }
    #[doc = "VREGIN Rising Edge Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn vredg_en(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "VREGIN Rising Edge Interrupt Enable."]
    #[inline(always)]
    pub const fn set_vredg_en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u8) & 0x01) << 3usize);
    }
    #[doc = "VREGIN Falling Edge Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn vfedg_en(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "VREGIN Falling Edge Interrupt Enable."]
    #[inline(always)]
    pub const fn set_vfedg_en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u8) & 0x01) << 4usize);
    }
    #[doc = "USB Peripheral mode Stall Adjust Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn stl_adj_en(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "USB Peripheral mode Stall Adjust Enable."]
    #[inline(always)]
    pub const fn set_stl_adj_en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for Miscctrl {
    #[inline(always)]
    fn default() -> Miscctrl {
        Miscctrl(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Miscctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Miscctrl")
            .field("sofdynthld", &self.sofdynthld())
            .field("sofbusset", &self.sofbusset())
            .field("ownerrisodis", &self.ownerrisodis())
            .field("vredg_en", &self.vredg_en())
            .field("vfedg_en", &self.vfedg_en())
            .field("stl_adj_en", &self.stl_adj_en())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Miscctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Miscctrl {{ sofdynthld: {=bool:?}, sofbusset: {=bool:?}, ownerrisodis: {=bool:?}, vredg_en: {=bool:?}, vfedg_en: {=bool:?}, stl_adj_en: {=bool:?} }}",
            self.sofdynthld(),
            self.sofbusset(),
            self.ownerrisodis(),
            self.vredg_en(),
            self.vfedg_en(),
            self.stl_adj_en()
        )
    }
}
#[doc = "USB OTG Observe register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Observe(pub u8);
impl Observe {
    #[doc = "Provides observability of the D- Pulldown enable at the USB transceiver."]
    #[must_use]
    #[inline(always)]
    pub const fn dmpd(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Provides observability of the D- Pulldown enable at the USB transceiver."]
    #[inline(always)]
    pub const fn set_dmpd(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u8) & 0x01) << 4usize);
    }
    #[doc = "Provides observability of the D+ Pulldown enable at the USB transceiver."]
    #[must_use]
    #[inline(always)]
    pub const fn dppd(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Provides observability of the D+ Pulldown enable at the USB transceiver."]
    #[inline(always)]
    pub const fn set_dppd(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
    #[doc = "Provides observability of the D+ Pullup enable at the USB transceiver."]
    #[must_use]
    #[inline(always)]
    pub const fn dppu(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Provides observability of the D+ Pullup enable at the USB transceiver."]
    #[inline(always)]
    pub const fn set_dppu(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for Observe {
    #[inline(always)]
    fn default() -> Observe {
        Observe(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Observe {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Observe")
            .field("dmpd", &self.dmpd())
            .field("dppd", &self.dppd())
            .field("dppu", &self.dppu())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Observe {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Observe {{ dmpd: {=bool:?}, dppd: {=bool:?}, dppu: {=bool:?} }}",
            self.dmpd(),
            self.dppd(),
            self.dppu()
        )
    }
}
#[doc = "OTG Control register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Otgctl(pub u8);
impl Otgctl {
    #[doc = "On-The-Go pullup/pulldown resistor enable."]
    #[must_use]
    #[inline(always)]
    pub const fn otgen(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "On-The-Go pullup/pulldown resistor enable."]
    #[inline(always)]
    pub const fn set_otgen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u8) & 0x01) << 2usize);
    }
    #[doc = "D- Data Line pull-down resistor enable."]
    #[must_use]
    #[inline(always)]
    pub const fn dmlow(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "D- Data Line pull-down resistor enable."]
    #[inline(always)]
    pub const fn set_dmlow(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u8) & 0x01) << 4usize);
    }
    #[doc = "D+ Data Line pull-down resistor enable."]
    #[must_use]
    #[inline(always)]
    pub const fn dplow(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "D+ Data Line pull-down resistor enable."]
    #[inline(always)]
    pub const fn set_dplow(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "D+ Data Line pullup resistor enable."]
    #[must_use]
    #[inline(always)]
    pub const fn dphigh(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "D+ Data Line pullup resistor enable."]
    #[inline(always)]
    pub const fn set_dphigh(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for Otgctl {
    #[inline(always)]
    fn default() -> Otgctl {
        Otgctl(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Otgctl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Otgctl")
            .field("otgen", &self.otgen())
            .field("dmlow", &self.dmlow())
            .field("dplow", &self.dplow())
            .field("dphigh", &self.dphigh())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Otgctl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Otgctl {{ otgen: {=bool:?}, dmlow: {=bool:?}, dplow: {=bool:?}, dphigh: {=bool:?} }}",
            self.otgen(),
            self.dmlow(),
            self.dplow(),
            self.dphigh()
        )
    }
}
#[doc = "OTG Interrupt Control register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Otgicr(pub u8);
impl Otgicr {
    #[doc = "Line State Change Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn linestateen(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Line State Change Interrupt Enable."]
    #[inline(always)]
    pub const fn set_linestateen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "One Millisecond Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn onemsecen(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "One Millisecond Interrupt Enable."]
    #[inline(always)]
    pub const fn set_onemsecen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
}
impl Default for Otgicr {
    #[inline(always)]
    fn default() -> Otgicr {
        Otgicr(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Otgicr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Otgicr")
            .field("linestateen", &self.linestateen())
            .field("onemsecen", &self.onemsecen())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Otgicr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Otgicr {{ linestateen: {=bool:?}, onemsecen: {=bool:?} }}",
            self.linestateen(),
            self.onemsecen()
        )
    }
}
#[doc = "OTG Interrupt Status register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Otgistat(pub u8);
impl Otgistat {
    #[doc = "This interrupt is set when the USB line state (CTL\\[SE0\\] and CTL\\[JSTATE\\] bits) are stable without change for 1 millisecond, and the value of the line state is different from the last time when the line state was stable."]
    #[must_use]
    #[inline(always)]
    pub const fn line_state_chg(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "This interrupt is set when the USB line state (CTL\\[SE0\\] and CTL\\[JSTATE\\] bits) are stable without change for 1 millisecond, and the value of the line state is different from the last time when the line state was stable."]
    #[inline(always)]
    pub const fn set_line_state_chg(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "This bit is set when the 1 millisecond timer expires."]
    #[must_use]
    #[inline(always)]
    pub const fn onemsec(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "This bit is set when the 1 millisecond timer expires."]
    #[inline(always)]
    pub const fn set_onemsec(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
}
impl Default for Otgistat {
    #[inline(always)]
    fn default() -> Otgistat {
        Otgistat(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Otgistat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Otgistat")
            .field("line_state_chg", &self.line_state_chg())
            .field("onemsec", &self.onemsec())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Otgistat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Otgistat {{ line_state_chg: {=bool:?}, onemsec: {=bool:?} }}",
            self.line_state_chg(),
            self.onemsec()
        )
    }
}
#[doc = "OTG Status register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Otgstat(pub u8);
impl Otgstat {
    #[doc = "Indicates that the internal signals that control the LINE_STATE_CHG field of OTGISTAT are stable for at least 1 ms."]
    #[must_use]
    #[inline(always)]
    pub const fn linestatestable(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Indicates that the internal signals that control the LINE_STATE_CHG field of OTGISTAT are stable for at least 1 ms."]
    #[inline(always)]
    pub const fn set_linestatestable(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "This bit is reserved for the 1ms count, but it is not useful to software."]
    #[must_use]
    #[inline(always)]
    pub const fn onemsecen(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "This bit is reserved for the 1ms count, but it is not useful to software."]
    #[inline(always)]
    pub const fn set_onemsecen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
}
impl Default for Otgstat {
    #[inline(always)]
    fn default() -> Otgstat {
        Otgstat(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Otgstat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Otgstat")
            .field("linestatestable", &self.linestatestable())
            .field("onemsecen", &self.onemsecen())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Otgstat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Otgstat {{ linestatestable: {=bool:?}, onemsecen: {=bool:?} }}",
            self.linestatestable(),
            self.onemsecen()
        )
    }
}
#[doc = "Peripheral ID register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Perid(pub u8);
impl Perid {
    #[doc = "Peripheral Identification."]
    #[must_use]
    #[inline(always)]
    pub const fn id(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x3f;
        val as u8
    }
    #[doc = "Peripheral Identification."]
    #[inline(always)]
    pub const fn set_id(&mut self, val: u8) {
        self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u8) & 0x3f) << 0usize);
    }
}
impl Default for Perid {
    #[inline(always)]
    fn default() -> Perid {
        Perid(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Perid {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Perid").field("id", &self.id()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Perid {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Perid {{ id: {=u8:?} }}", self.id())
    }
}
#[doc = "Peripheral Revision register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rev(pub u8);
impl Rev {
    #[doc = "Revision."]
    #[must_use]
    #[inline(always)]
    pub const fn rev(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Revision."]
    #[inline(always)]
    pub const fn set_rev(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u8) & 0xff) << 0usize);
    }
}
impl Default for Rev {
    #[inline(always)]
    fn default() -> Rev {
        Rev(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Rev {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Rev").field("rev", &self.rev()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Rev {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Rev {{ rev: {=u8:?} }}", self.rev())
    }
}
#[doc = "SOF Threshold register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Softhld(pub u8);
impl Softhld {
    #[doc = "Represents the SOF count threshold in byte times when SOFDYNTHLD=0 or 8 byte times when SOFDYNTHLD=1."]
    #[must_use]
    #[inline(always)]
    pub const fn cnt(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Represents the SOF count threshold in byte times when SOFDYNTHLD=0 or 8 byte times when SOFDYNTHLD=1."]
    #[inline(always)]
    pub const fn set_cnt(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u8) & 0xff) << 0usize);
    }
}
impl Default for Softhld {
    #[inline(always)]
    fn default() -> Softhld {
        Softhld(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Softhld {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Softhld").field("cnt", &self.cnt()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Softhld {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Softhld {{ cnt: {=u8:?} }}", self.cnt())
    }
}
#[doc = "Peripheral mode stall disable for endpoints 15 to 8 in IN direction."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct StallIhDis(pub u8);
impl StallIhDis {
    #[doc = "Disable endpoint 8 IN direction."]
    #[must_use]
    #[inline(always)]
    pub const fn stall_i_dis8(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Disable endpoint 8 IN direction."]
    #[inline(always)]
    pub const fn set_stall_i_dis8(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "Disable endpoint 9 IN direction."]
    #[must_use]
    #[inline(always)]
    pub const fn stall_i_dis9(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Disable endpoint 9 IN direction."]
    #[inline(always)]
    pub const fn set_stall_i_dis9(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u8) & 0x01) << 1usize);
    }
    #[doc = "Disable endpoint 10 IN direction."]
    #[must_use]
    #[inline(always)]
    pub const fn stall_i_dis10(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Disable endpoint 10 IN direction."]
    #[inline(always)]
    pub const fn set_stall_i_dis10(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u8) & 0x01) << 2usize);
    }
    #[doc = "Disable endpoint 11 IN direction."]
    #[must_use]
    #[inline(always)]
    pub const fn stall_i_dis11(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Disable endpoint 11 IN direction."]
    #[inline(always)]
    pub const fn set_stall_i_dis11(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u8) & 0x01) << 3usize);
    }
    #[doc = "Disable endpoint 12 IN direction."]
    #[must_use]
    #[inline(always)]
    pub const fn stall_i_dis12(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Disable endpoint 12 IN direction."]
    #[inline(always)]
    pub const fn set_stall_i_dis12(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u8) & 0x01) << 4usize);
    }
    #[doc = "Disable endpoint 13 IN direction."]
    #[must_use]
    #[inline(always)]
    pub const fn stall_i_dis13(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Disable endpoint 13 IN direction."]
    #[inline(always)]
    pub const fn set_stall_i_dis13(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "Disable endpoint 14 IN direction."]
    #[must_use]
    #[inline(always)]
    pub const fn stall_i_dis14(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Disable endpoint 14 IN direction."]
    #[inline(always)]
    pub const fn set_stall_i_dis14(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
    #[doc = "Disable endpoint 15 IN direction."]
    #[must_use]
    #[inline(always)]
    pub const fn stall_i_dis15(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Disable endpoint 15 IN direction."]
    #[inline(always)]
    pub const fn set_stall_i_dis15(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for StallIhDis {
    #[inline(always)]
    fn default() -> StallIhDis {
        StallIhDis(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for StallIhDis {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("StallIhDis")
            .field("stall_i_dis8", &self.stall_i_dis8())
            .field("stall_i_dis9", &self.stall_i_dis9())
            .field("stall_i_dis10", &self.stall_i_dis10())
            .field("stall_i_dis11", &self.stall_i_dis11())
            .field("stall_i_dis12", &self.stall_i_dis12())
            .field("stall_i_dis13", &self.stall_i_dis13())
            .field("stall_i_dis14", &self.stall_i_dis14())
            .field("stall_i_dis15", &self.stall_i_dis15())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for StallIhDis {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "StallIhDis {{ stall_i_dis8: {=bool:?}, stall_i_dis9: {=bool:?}, stall_i_dis10: {=bool:?}, stall_i_dis11: {=bool:?}, stall_i_dis12: {=bool:?}, stall_i_dis13: {=bool:?}, stall_i_dis14: {=bool:?}, stall_i_dis15: {=bool:?} }}",
            self.stall_i_dis8(),
            self.stall_i_dis9(),
            self.stall_i_dis10(),
            self.stall_i_dis11(),
            self.stall_i_dis12(),
            self.stall_i_dis13(),
            self.stall_i_dis14(),
            self.stall_i_dis15()
        )
    }
}
#[doc = "Peripheral mode stall disable for endpoints 7 to 0 in IN direction."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct StallIlDis(pub u8);
impl StallIlDis {
    #[doc = "Disable endpoint 0 IN direction."]
    #[must_use]
    #[inline(always)]
    pub const fn stall_i_dis0(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Disable endpoint 0 IN direction."]
    #[inline(always)]
    pub const fn set_stall_i_dis0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "Disable endpoint 1 IN direction."]
    #[must_use]
    #[inline(always)]
    pub const fn stall_i_dis1(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Disable endpoint 1 IN direction."]
    #[inline(always)]
    pub const fn set_stall_i_dis1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u8) & 0x01) << 1usize);
    }
    #[doc = "Disable endpoint 2 IN direction."]
    #[must_use]
    #[inline(always)]
    pub const fn stall_i_dis2(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Disable endpoint 2 IN direction."]
    #[inline(always)]
    pub const fn set_stall_i_dis2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u8) & 0x01) << 2usize);
    }
    #[doc = "Disable endpoint 3 IN direction."]
    #[must_use]
    #[inline(always)]
    pub const fn stall_i_dis3(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Disable endpoint 3 IN direction."]
    #[inline(always)]
    pub const fn set_stall_i_dis3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u8) & 0x01) << 3usize);
    }
    #[doc = "Disable endpoint 4 IN direction."]
    #[must_use]
    #[inline(always)]
    pub const fn stall_i_dis4(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Disable endpoint 4 IN direction."]
    #[inline(always)]
    pub const fn set_stall_i_dis4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u8) & 0x01) << 4usize);
    }
    #[doc = "Disable endpoint 5 IN direction."]
    #[must_use]
    #[inline(always)]
    pub const fn stall_i_dis5(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Disable endpoint 5 IN direction."]
    #[inline(always)]
    pub const fn set_stall_i_dis5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "Disable endpoint 6 IN direction."]
    #[must_use]
    #[inline(always)]
    pub const fn stall_i_dis6(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Disable endpoint 6 IN direction."]
    #[inline(always)]
    pub const fn set_stall_i_dis6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
    #[doc = "Disable endpoint 7 IN direction."]
    #[must_use]
    #[inline(always)]
    pub const fn stall_i_dis7(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Disable endpoint 7 IN direction."]
    #[inline(always)]
    pub const fn set_stall_i_dis7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for StallIlDis {
    #[inline(always)]
    fn default() -> StallIlDis {
        StallIlDis(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for StallIlDis {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("StallIlDis")
            .field("stall_i_dis0", &self.stall_i_dis0())
            .field("stall_i_dis1", &self.stall_i_dis1())
            .field("stall_i_dis2", &self.stall_i_dis2())
            .field("stall_i_dis3", &self.stall_i_dis3())
            .field("stall_i_dis4", &self.stall_i_dis4())
            .field("stall_i_dis5", &self.stall_i_dis5())
            .field("stall_i_dis6", &self.stall_i_dis6())
            .field("stall_i_dis7", &self.stall_i_dis7())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for StallIlDis {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "StallIlDis {{ stall_i_dis0: {=bool:?}, stall_i_dis1: {=bool:?}, stall_i_dis2: {=bool:?}, stall_i_dis3: {=bool:?}, stall_i_dis4: {=bool:?}, stall_i_dis5: {=bool:?}, stall_i_dis6: {=bool:?}, stall_i_dis7: {=bool:?} }}",
            self.stall_i_dis0(),
            self.stall_i_dis1(),
            self.stall_i_dis2(),
            self.stall_i_dis3(),
            self.stall_i_dis4(),
            self.stall_i_dis5(),
            self.stall_i_dis6(),
            self.stall_i_dis7()
        )
    }
}
#[doc = "Peripheral mode stall disable for endpoints 15 to 8 in OUT direction."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct StallOhDis(pub u8);
impl StallOhDis {
    #[doc = "Disable endpoint 8 OUT direction."]
    #[must_use]
    #[inline(always)]
    pub const fn stall_o_dis8(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Disable endpoint 8 OUT direction."]
    #[inline(always)]
    pub const fn set_stall_o_dis8(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "Disable endpoint 9 OUT direction."]
    #[must_use]
    #[inline(always)]
    pub const fn stall_o_dis9(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Disable endpoint 9 OUT direction."]
    #[inline(always)]
    pub const fn set_stall_o_dis9(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u8) & 0x01) << 1usize);
    }
    #[doc = "Disable endpoint 10 OUT direction."]
    #[must_use]
    #[inline(always)]
    pub const fn stall_o_dis10(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Disable endpoint 10 OUT direction."]
    #[inline(always)]
    pub const fn set_stall_o_dis10(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u8) & 0x01) << 2usize);
    }
    #[doc = "Disable endpoint 11 OUT direction."]
    #[must_use]
    #[inline(always)]
    pub const fn stall_o_dis11(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Disable endpoint 11 OUT direction."]
    #[inline(always)]
    pub const fn set_stall_o_dis11(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u8) & 0x01) << 3usize);
    }
    #[doc = "Disable endpoint 12 OUT direction."]
    #[must_use]
    #[inline(always)]
    pub const fn stall_o_dis12(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Disable endpoint 12 OUT direction."]
    #[inline(always)]
    pub const fn set_stall_o_dis12(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u8) & 0x01) << 4usize);
    }
    #[doc = "Disable endpoint 13 OUT direction."]
    #[must_use]
    #[inline(always)]
    pub const fn stall_o_dis13(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Disable endpoint 13 OUT direction."]
    #[inline(always)]
    pub const fn set_stall_o_dis13(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "Disable endpoint 14 OUT direction."]
    #[must_use]
    #[inline(always)]
    pub const fn stall_o_dis14(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Disable endpoint 14 OUT direction."]
    #[inline(always)]
    pub const fn set_stall_o_dis14(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
    #[doc = "Disable endpoint 15 OUT direction."]
    #[must_use]
    #[inline(always)]
    pub const fn stall_o_dis15(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Disable endpoint 15 OUT direction."]
    #[inline(always)]
    pub const fn set_stall_o_dis15(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for StallOhDis {
    #[inline(always)]
    fn default() -> StallOhDis {
        StallOhDis(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for StallOhDis {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("StallOhDis")
            .field("stall_o_dis8", &self.stall_o_dis8())
            .field("stall_o_dis9", &self.stall_o_dis9())
            .field("stall_o_dis10", &self.stall_o_dis10())
            .field("stall_o_dis11", &self.stall_o_dis11())
            .field("stall_o_dis12", &self.stall_o_dis12())
            .field("stall_o_dis13", &self.stall_o_dis13())
            .field("stall_o_dis14", &self.stall_o_dis14())
            .field("stall_o_dis15", &self.stall_o_dis15())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for StallOhDis {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "StallOhDis {{ stall_o_dis8: {=bool:?}, stall_o_dis9: {=bool:?}, stall_o_dis10: {=bool:?}, stall_o_dis11: {=bool:?}, stall_o_dis12: {=bool:?}, stall_o_dis13: {=bool:?}, stall_o_dis14: {=bool:?}, stall_o_dis15: {=bool:?} }}",
            self.stall_o_dis8(),
            self.stall_o_dis9(),
            self.stall_o_dis10(),
            self.stall_o_dis11(),
            self.stall_o_dis12(),
            self.stall_o_dis13(),
            self.stall_o_dis14(),
            self.stall_o_dis15()
        )
    }
}
#[doc = "Peripheral mode stall disable for endpoints 7 to 0 in OUT direction."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct StallOlDis(pub u8);
impl StallOlDis {
    #[doc = "Disable endpoint 0 OUT direction."]
    #[must_use]
    #[inline(always)]
    pub const fn stall_o_dis0(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Disable endpoint 0 OUT direction."]
    #[inline(always)]
    pub const fn set_stall_o_dis0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "Disable endpoint 1 OUT direction."]
    #[must_use]
    #[inline(always)]
    pub const fn stall_o_dis1(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Disable endpoint 1 OUT direction."]
    #[inline(always)]
    pub const fn set_stall_o_dis1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u8) & 0x01) << 1usize);
    }
    #[doc = "Disable endpoint 2 OUT direction."]
    #[must_use]
    #[inline(always)]
    pub const fn stall_o_dis2(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Disable endpoint 2 OUT direction."]
    #[inline(always)]
    pub const fn set_stall_o_dis2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u8) & 0x01) << 2usize);
    }
    #[doc = "Disable endpoint 3 OUT direction."]
    #[must_use]
    #[inline(always)]
    pub const fn stall_o_dis3(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Disable endpoint 3 OUT direction."]
    #[inline(always)]
    pub const fn set_stall_o_dis3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u8) & 0x01) << 3usize);
    }
    #[doc = "Disable endpoint 4 OUT direction."]
    #[must_use]
    #[inline(always)]
    pub const fn stall_o_dis4(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Disable endpoint 4 OUT direction."]
    #[inline(always)]
    pub const fn set_stall_o_dis4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u8) & 0x01) << 4usize);
    }
    #[doc = "Disable endpoint 5 OUT direction."]
    #[must_use]
    #[inline(always)]
    pub const fn stall_o_dis5(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Disable endpoint 5 OUT direction."]
    #[inline(always)]
    pub const fn set_stall_o_dis5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "Disable endpoint 6 OUT direction."]
    #[must_use]
    #[inline(always)]
    pub const fn stall_o_dis6(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Disable endpoint 6 OUT direction."]
    #[inline(always)]
    pub const fn set_stall_o_dis6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
    #[doc = "Disable endpoint 7 OUT direction."]
    #[must_use]
    #[inline(always)]
    pub const fn stall_o_dis7(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Disable endpoint 7 OUT direction."]
    #[inline(always)]
    pub const fn set_stall_o_dis7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for StallOlDis {
    #[inline(always)]
    fn default() -> StallOlDis {
        StallOlDis(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for StallOlDis {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("StallOlDis")
            .field("stall_o_dis0", &self.stall_o_dis0())
            .field("stall_o_dis1", &self.stall_o_dis1())
            .field("stall_o_dis2", &self.stall_o_dis2())
            .field("stall_o_dis3", &self.stall_o_dis3())
            .field("stall_o_dis4", &self.stall_o_dis4())
            .field("stall_o_dis5", &self.stall_o_dis5())
            .field("stall_o_dis6", &self.stall_o_dis6())
            .field("stall_o_dis7", &self.stall_o_dis7())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for StallOlDis {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "StallOlDis {{ stall_o_dis0: {=bool:?}, stall_o_dis1: {=bool:?}, stall_o_dis2: {=bool:?}, stall_o_dis3: {=bool:?}, stall_o_dis4: {=bool:?}, stall_o_dis5: {=bool:?}, stall_o_dis6: {=bool:?}, stall_o_dis7: {=bool:?} }}",
            self.stall_o_dis0(),
            self.stall_o_dis1(),
            self.stall_o_dis2(),
            self.stall_o_dis3(),
            self.stall_o_dis4(),
            self.stall_o_dis5(),
            self.stall_o_dis6(),
            self.stall_o_dis7()
        )
    }
}
#[doc = "Status register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Stat(pub u8);
impl Stat {
    #[doc = "This bit is set if the last buffer descriptor updated was in the odd bank of the BDT."]
    #[must_use]
    #[inline(always)]
    pub const fn odd(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "This bit is set if the last buffer descriptor updated was in the odd bank of the BDT."]
    #[inline(always)]
    pub const fn set_odd(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u8) & 0x01) << 2usize);
    }
    #[doc = "Transmit Indicator."]
    #[must_use]
    #[inline(always)]
    pub const fn tx(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Transmit Indicator."]
    #[inline(always)]
    pub const fn set_tx(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u8) & 0x01) << 3usize);
    }
    #[doc = "This four-bit field encodes the endpoint address that received or transmitted the previous token."]
    #[must_use]
    #[inline(always)]
    pub const fn endp(&self) -> u8 {
        let val = (self.0 >> 4usize) & 0x0f;
        val as u8
    }
    #[doc = "This four-bit field encodes the endpoint address that received or transmitted the previous token."]
    #[inline(always)]
    pub const fn set_endp(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u8) & 0x0f) << 4usize);
    }
}
impl Default for Stat {
    #[inline(always)]
    fn default() -> Stat {
        Stat(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Stat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Stat")
            .field("odd", &self.odd())
            .field("tx", &self.tx())
            .field("endp", &self.endp())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Stat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Stat {{ odd: {=bool:?}, tx: {=bool:?}, endp: {=u8:?} }}",
            self.odd(),
            self.tx(),
            self.endp()
        )
    }
}
#[doc = "Token register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Token(pub u8);
impl Token {
    #[doc = "Holds the Endpoint address for the token command."]
    #[must_use]
    #[inline(always)]
    pub const fn tokenendpt(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Holds the Endpoint address for the token command."]
    #[inline(always)]
    pub const fn set_tokenendpt(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u8) & 0x0f) << 0usize);
    }
    #[doc = "Contains the token type executed by the USB module."]
    #[must_use]
    #[inline(always)]
    pub const fn tokenpid(&self) -> super::vals::Tokenpid {
        let val = (self.0 >> 4usize) & 0x0f;
        super::vals::Tokenpid::from_bits(val as u8)
    }
    #[doc = "Contains the token type executed by the USB module."]
    #[inline(always)]
    pub const fn set_tokenpid(&mut self, val: super::vals::Tokenpid) {
        self.0 = (self.0 & !(0x0f << 4usize)) | (((val.to_bits() as u8) & 0x0f) << 4usize);
    }
}
impl Default for Token {
    #[inline(always)]
    fn default() -> Token {
        Token(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Token {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Token")
            .field("tokenendpt", &self.tokenendpt())
            .field("tokenpid", &self.tokenpid())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Token {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Token {{ tokenendpt: {=u8:?}, tokenpid: {:?} }}",
            self.tokenendpt(),
            self.tokenpid()
        )
    }
}
#[doc = "USB Control register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Usbctrl(pub u8);
impl Usbctrl {
    #[doc = "Selects USB signals to be used as UART signals."]
    #[must_use]
    #[inline(always)]
    pub const fn uartsel(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Selects USB signals to be used as UART signals."]
    #[inline(always)]
    pub const fn set_uartsel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u8) & 0x01) << 4usize);
    }
    #[doc = "UART Signal Channel Select."]
    #[must_use]
    #[inline(always)]
    pub const fn uartchls(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "UART Signal Channel Select."]
    #[inline(always)]
    pub const fn set_uartchls(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "Enables the weak pulldowns on the USB transceiver."]
    #[must_use]
    #[inline(always)]
    pub const fn pde(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the weak pulldowns on the USB transceiver."]
    #[inline(always)]
    pub const fn set_pde(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u8) & 0x01) << 6usize);
    }
    #[doc = "Places the USB transceiver into the suspend state."]
    #[must_use]
    #[inline(always)]
    pub const fn susp(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Places the USB transceiver into the suspend state."]
    #[inline(always)]
    pub const fn set_susp(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for Usbctrl {
    #[inline(always)]
    fn default() -> Usbctrl {
        Usbctrl(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Usbctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Usbctrl")
            .field("uartsel", &self.uartsel())
            .field("uartchls", &self.uartchls())
            .field("pde", &self.pde())
            .field("susp", &self.susp())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Usbctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Usbctrl {{ uartsel: {=bool:?}, uartchls: {=bool:?}, pde: {=bool:?}, susp: {=bool:?} }}",
            self.uartsel(),
            self.uartchls(),
            self.pde(),
            self.susp()
        )
    }
}
#[doc = "Frame Adjust Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Usbfrmadjust(pub u8);
impl Usbfrmadjust {
    #[doc = "Frame Adjustment."]
    #[must_use]
    #[inline(always)]
    pub const fn adj(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Frame Adjustment."]
    #[inline(always)]
    pub const fn set_adj(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u8) & 0xff) << 0usize);
    }
}
impl Default for Usbfrmadjust {
    #[inline(always)]
    fn default() -> Usbfrmadjust {
        Usbfrmadjust(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Usbfrmadjust {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Usbfrmadjust")
            .field("adj", &self.adj())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Usbfrmadjust {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Usbfrmadjust {{ adj: {=u8:?} }}", self.adj())
    }
}
#[doc = "USB Transceiver Control register 0."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Usbtrc0(pub u8);
impl Usbtrc0 {
    #[doc = "USB Asynchronous Interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn usb_resume_int(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "USB Asynchronous Interrupt."]
    #[inline(always)]
    pub const fn set_usb_resume_int(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
    #[doc = "Synchronous USB Interrupt Detect."]
    #[must_use]
    #[inline(always)]
    pub const fn sync_det(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Synchronous USB Interrupt Detect."]
    #[inline(always)]
    pub const fn set_sync_det(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u8) & 0x01) << 1usize);
    }
    #[doc = "Combined USB Clock Recovery interrupt status."]
    #[must_use]
    #[inline(always)]
    pub const fn usb_clk_recovery_int(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Combined USB Clock Recovery interrupt status."]
    #[inline(always)]
    pub const fn set_usb_clk_recovery_int(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u8) & 0x01) << 2usize);
    }
    #[doc = "VREGIN Rising Edge Interrupt Detect."]
    #[must_use]
    #[inline(always)]
    pub const fn vredg_det(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "VREGIN Rising Edge Interrupt Detect."]
    #[inline(always)]
    pub const fn set_vredg_det(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u8) & 0x01) << 3usize);
    }
    #[doc = "VREGIN Falling Edge Interrupt Detect."]
    #[must_use]
    #[inline(always)]
    pub const fn vfedg_det(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "VREGIN Falling Edge Interrupt Detect."]
    #[inline(always)]
    pub const fn set_vfedg_det(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u8) & 0x01) << 4usize);
    }
    #[doc = "Asynchronous Resume Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn usbresmen(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Asynchronous Resume Interrupt Enable."]
    #[inline(always)]
    pub const fn set_usbresmen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "USB Reset."]
    #[must_use]
    #[inline(always)]
    pub const fn usbreset(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "USB Reset."]
    #[inline(always)]
    pub const fn set_usbreset(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for Usbtrc0 {
    #[inline(always)]
    fn default() -> Usbtrc0 {
        Usbtrc0(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Usbtrc0 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Usbtrc0")
            .field("usb_resume_int", &self.usb_resume_int())
            .field("sync_det", &self.sync_det())
            .field("usb_clk_recovery_int", &self.usb_clk_recovery_int())
            .field("vredg_det", &self.vredg_det())
            .field("vfedg_det", &self.vfedg_det())
            .field("usbresmen", &self.usbresmen())
            .field("usbreset", &self.usbreset())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Usbtrc0 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Usbtrc0 {{ usb_resume_int: {=bool:?}, sync_det: {=bool:?}, usb_clk_recovery_int: {=bool:?}, vredg_det: {=bool:?}, vfedg_det: {=bool:?}, usbresmen: {=bool:?}, usbreset: {=bool:?} }}",
            self.usb_resume_int(),
            self.sync_det(),
            self.usb_clk_recovery_int(),
            self.vredg_det(),
            self.vfedg_det(),
            self.usbresmen(),
            self.usbreset()
        )
    }
}
