#[doc = "Watchdog Prescaler register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Presc(pub u16);
impl Presc {
    #[doc = "3-bit prescaler for the watchdog clock source."]
    #[must_use]
    #[inline(always)]
    pub const fn prescval(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0x07;
        val as u8
    }
    #[doc = "3-bit prescaler for the watchdog clock source."]
    #[inline(always)]
    pub const fn set_prescval(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 8usize)) | (((val as u16) & 0x07) << 8usize);
    }
}
impl Default for Presc {
    #[inline(always)]
    fn default() -> Presc {
        Presc(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Presc {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Presc")
            .field("prescval", &self.prescval())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Presc {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Presc {{ prescval: {=u8:?} }}", self.prescval())
    }
}
#[doc = "Watchdog Refresh register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Refresh(pub u16);
impl Refresh {
    #[doc = "Watchdog refresh register."]
    #[must_use]
    #[inline(always)]
    pub const fn wdogrefresh(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Watchdog refresh register."]
    #[inline(always)]
    pub const fn set_wdogrefresh(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u16) & 0xffff) << 0usize);
    }
}
impl Default for Refresh {
    #[inline(always)]
    fn default() -> Refresh {
        Refresh(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Refresh {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Refresh")
            .field("wdogrefresh", &self.wdogrefresh())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Refresh {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Refresh {{ wdogrefresh: {=u16:?} }}", self.wdogrefresh())
    }
}
#[doc = "Watchdog Reset Count register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rstcnt(pub u16);
impl Rstcnt {
    #[doc = "Counts the number of times the watchdog resets the system."]
    #[must_use]
    #[inline(always)]
    pub const fn rstcnt(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Counts the number of times the watchdog resets the system."]
    #[inline(always)]
    pub const fn set_rstcnt(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u16) & 0xffff) << 0usize);
    }
}
impl Default for Rstcnt {
    #[inline(always)]
    fn default() -> Rstcnt {
        Rstcnt(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Rstcnt {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Rstcnt")
            .field("rstcnt", &self.rstcnt())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Rstcnt {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Rstcnt {{ rstcnt: {=u16:?} }}", self.rstcnt())
    }
}
#[doc = "Watchdog Status and Control Register High."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Stctrlh(pub u16);
impl Stctrlh {
    #[doc = "Enables or disables the WDOG's operation."]
    #[must_use]
    #[inline(always)]
    pub const fn wdogen(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Enables or disables the WDOG's operation."]
    #[inline(always)]
    pub const fn set_wdogen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u16) & 0x01) << 0usize);
    }
    #[doc = "Selects clock source for the WDOG timer and other internal timing operations."]
    #[must_use]
    #[inline(always)]
    pub const fn clksrc(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Selects clock source for the WDOG timer and other internal timing operations."]
    #[inline(always)]
    pub const fn set_clksrc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u16) & 0x01) << 1usize);
    }
    #[doc = "Used to enable the debug breadcrumbs feature."]
    #[must_use]
    #[inline(always)]
    pub const fn irqrsten(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Used to enable the debug breadcrumbs feature."]
    #[inline(always)]
    pub const fn set_irqrsten(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u16) & 0x01) << 2usize);
    }
    #[doc = "Enables Windowing mode."]
    #[must_use]
    #[inline(always)]
    pub const fn winen(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Enables Windowing mode."]
    #[inline(always)]
    pub const fn set_winen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u16) & 0x01) << 3usize);
    }
    #[doc = "Enables updates to watchdog write-once registers, after the reset-triggered initial configuration window (WCT) closes, through unlock sequence."]
    #[must_use]
    #[inline(always)]
    pub const fn allowupdate(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Enables updates to watchdog write-once registers, after the reset-triggered initial configuration window (WCT) closes, through unlock sequence."]
    #[inline(always)]
    pub const fn set_allowupdate(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u16) & 0x01) << 4usize);
    }
    #[doc = "Enables or disables WDOG in Debug mode."]
    #[must_use]
    #[inline(always)]
    pub const fn dbgen(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Enables or disables WDOG in Debug mode."]
    #[inline(always)]
    pub const fn set_dbgen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u16) & 0x01) << 5usize);
    }
    #[doc = "Enables or disables WDOG in Stop mode."]
    #[must_use]
    #[inline(always)]
    pub const fn stopen(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Enables or disables WDOG in Stop mode."]
    #[inline(always)]
    pub const fn set_stopen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u16) & 0x01) << 6usize);
    }
    #[doc = "Enables or disables WDOG in Wait mode."]
    #[must_use]
    #[inline(always)]
    pub const fn waiten(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Enables or disables WDOG in Wait mode."]
    #[inline(always)]
    pub const fn set_waiten(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u16) & 0x01) << 7usize);
    }
    #[doc = "Puts the watchdog in the functional test mode."]
    #[must_use]
    #[inline(always)]
    pub const fn testwdog(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Puts the watchdog in the functional test mode."]
    #[inline(always)]
    pub const fn set_testwdog(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u16) & 0x01) << 10usize);
    }
    #[doc = "Effective only if TESTWDOG is set. Selects the test to be run on the watchdog timer."]
    #[must_use]
    #[inline(always)]
    pub const fn testsel(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "Effective only if TESTWDOG is set. Selects the test to be run on the watchdog timer."]
    #[inline(always)]
    pub const fn set_testsel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u16) & 0x01) << 11usize);
    }
    #[doc = "This 2-bit field selects the byte to be tested when the watchdog is in the byte test mode."]
    #[must_use]
    #[inline(always)]
    pub const fn bytesel(&self) -> super::vals::Bytesel {
        let val = (self.0 >> 12usize) & 0x03;
        super::vals::Bytesel::from_bits(val as u8)
    }
    #[doc = "This 2-bit field selects the byte to be tested when the watchdog is in the byte test mode."]
    #[inline(always)]
    pub const fn set_bytesel(&mut self, val: super::vals::Bytesel) {
        self.0 = (self.0 & !(0x03 << 12usize)) | (((val.to_bits() as u16) & 0x03) << 12usize);
    }
    #[doc = "Allows the WDOG's functional test mode to be disabled permanently."]
    #[must_use]
    #[inline(always)]
    pub const fn distestwdog(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Allows the WDOG's functional test mode to be disabled permanently."]
    #[inline(always)]
    pub const fn set_distestwdog(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u16) & 0x01) << 14usize);
    }
}
impl Default for Stctrlh {
    #[inline(always)]
    fn default() -> Stctrlh {
        Stctrlh(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Stctrlh {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Stctrlh")
            .field("wdogen", &self.wdogen())
            .field("clksrc", &self.clksrc())
            .field("irqrsten", &self.irqrsten())
            .field("winen", &self.winen())
            .field("allowupdate", &self.allowupdate())
            .field("dbgen", &self.dbgen())
            .field("stopen", &self.stopen())
            .field("waiten", &self.waiten())
            .field("testwdog", &self.testwdog())
            .field("testsel", &self.testsel())
            .field("bytesel", &self.bytesel())
            .field("distestwdog", &self.distestwdog())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Stctrlh {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Stctrlh {{ wdogen: {=bool:?}, clksrc: {=bool:?}, irqrsten: {=bool:?}, winen: {=bool:?}, allowupdate: {=bool:?}, dbgen: {=bool:?}, stopen: {=bool:?}, waiten: {=bool:?}, testwdog: {=bool:?}, testsel: {=bool:?}, bytesel: {:?}, distestwdog: {=bool:?} }}",
            self.wdogen(),
            self.clksrc(),
            self.irqrsten(),
            self.winen(),
            self.allowupdate(),
            self.dbgen(),
            self.stopen(),
            self.waiten(),
            self.testwdog(),
            self.testsel(),
            self.bytesel(),
            self.distestwdog()
        )
    }
}
#[doc = "Watchdog Status and Control Register Low."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Stctrll(pub u16);
impl Stctrll {
    #[doc = "Interrupt flag."]
    #[must_use]
    #[inline(always)]
    pub const fn intflg(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Interrupt flag."]
    #[inline(always)]
    pub const fn set_intflg(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u16) & 0x01) << 15usize);
    }
}
impl Default for Stctrll {
    #[inline(always)]
    fn default() -> Stctrll {
        Stctrll(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Stctrll {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Stctrll")
            .field("intflg", &self.intflg())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Stctrll {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Stctrll {{ intflg: {=bool:?} }}", self.intflg())
    }
}
#[doc = "Watchdog Timer Output Register High."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tmrouth(pub u16);
impl Tmrouth {
    #[doc = "Shows the value of the upper 16 bits of the watchdog timer."]
    #[must_use]
    #[inline(always)]
    pub const fn timerouthigh(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Shows the value of the upper 16 bits of the watchdog timer."]
    #[inline(always)]
    pub const fn set_timerouthigh(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u16) & 0xffff) << 0usize);
    }
}
impl Default for Tmrouth {
    #[inline(always)]
    fn default() -> Tmrouth {
        Tmrouth(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Tmrouth {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Tmrouth")
            .field("timerouthigh", &self.timerouthigh())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Tmrouth {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Tmrouth {{ timerouthigh: {=u16:?} }}",
            self.timerouthigh()
        )
    }
}
#[doc = "Watchdog Timer Output Register Low."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tmroutl(pub u16);
impl Tmroutl {
    #[doc = "Shows the value of the lower 16 bits of the watchdog timer."]
    #[must_use]
    #[inline(always)]
    pub const fn timeroutlow(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Shows the value of the lower 16 bits of the watchdog timer."]
    #[inline(always)]
    pub const fn set_timeroutlow(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u16) & 0xffff) << 0usize);
    }
}
impl Default for Tmroutl {
    #[inline(always)]
    fn default() -> Tmroutl {
        Tmroutl(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Tmroutl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Tmroutl")
            .field("timeroutlow", &self.timeroutlow())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Tmroutl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Tmroutl {{ timeroutlow: {=u16:?} }}", self.timeroutlow())
    }
}
#[doc = "Watchdog Time-out Value Register High."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tovalh(pub u16);
impl Tovalh {
    #[doc = "Defines the upper 16 bits of the 32-bit time-out value for the watchdog timer."]
    #[must_use]
    #[inline(always)]
    pub const fn tovalhigh(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Defines the upper 16 bits of the 32-bit time-out value for the watchdog timer."]
    #[inline(always)]
    pub const fn set_tovalhigh(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u16) & 0xffff) << 0usize);
    }
}
impl Default for Tovalh {
    #[inline(always)]
    fn default() -> Tovalh {
        Tovalh(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Tovalh {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Tovalh")
            .field("tovalhigh", &self.tovalhigh())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Tovalh {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Tovalh {{ tovalhigh: {=u16:?} }}", self.tovalhigh())
    }
}
#[doc = "Watchdog Time-out Value Register Low."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tovall(pub u16);
impl Tovall {
    #[doc = "Defines the lower 16 bits of the 32-bit time-out value for the watchdog timer."]
    #[must_use]
    #[inline(always)]
    pub const fn tovallow(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Defines the lower 16 bits of the 32-bit time-out value for the watchdog timer."]
    #[inline(always)]
    pub const fn set_tovallow(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u16) & 0xffff) << 0usize);
    }
}
impl Default for Tovall {
    #[inline(always)]
    fn default() -> Tovall {
        Tovall(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Tovall {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Tovall")
            .field("tovallow", &self.tovallow())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Tovall {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Tovall {{ tovallow: {=u16:?} }}", self.tovallow())
    }
}
#[doc = "Watchdog Unlock register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Unlock(pub u16);
impl Unlock {
    #[doc = "Writing the unlock sequence values to this register to makes the watchdog write-once registers writable again."]
    #[must_use]
    #[inline(always)]
    pub const fn wdogunlock(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Writing the unlock sequence values to this register to makes the watchdog write-once registers writable again."]
    #[inline(always)]
    pub const fn set_wdogunlock(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u16) & 0xffff) << 0usize);
    }
}
impl Default for Unlock {
    #[inline(always)]
    fn default() -> Unlock {
        Unlock(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Unlock {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Unlock")
            .field("wdogunlock", &self.wdogunlock())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Unlock {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Unlock {{ wdogunlock: {=u16:?} }}", self.wdogunlock())
    }
}
#[doc = "Watchdog Window Register High."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Winh(pub u16);
impl Winh {
    #[doc = "Defines the upper 16 bits of the 32-bit window for the windowed mode of operation of the watchdog."]
    #[must_use]
    #[inline(always)]
    pub const fn winhigh(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Defines the upper 16 bits of the 32-bit window for the windowed mode of operation of the watchdog."]
    #[inline(always)]
    pub const fn set_winhigh(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u16) & 0xffff) << 0usize);
    }
}
impl Default for Winh {
    #[inline(always)]
    fn default() -> Winh {
        Winh(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Winh {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Winh")
            .field("winhigh", &self.winhigh())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Winh {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Winh {{ winhigh: {=u16:?} }}", self.winhigh())
    }
}
#[doc = "Watchdog Window Register Low."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Winl(pub u16);
impl Winl {
    #[doc = "Defines the lower 16 bits of the 32-bit window for the windowed mode of operation of the watchdog."]
    #[must_use]
    #[inline(always)]
    pub const fn winlow(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Defines the lower 16 bits of the 32-bit window for the windowed mode of operation of the watchdog."]
    #[inline(always)]
    pub const fn set_winlow(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u16) & 0xffff) << 0usize);
    }
}
impl Default for Winl {
    #[inline(always)]
    fn default() -> Winl {
        Winl(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Winl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Winl")
            .field("winlow", &self.winlow())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Winl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Winl {{ winlow: {=u16:?} }}", self.winlow())
    }
}
