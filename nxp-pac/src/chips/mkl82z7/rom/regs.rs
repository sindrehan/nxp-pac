#[doc = "Component ID Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Compid(pub u32);
impl Compid {
    #[doc = "Component ID."]
    #[must_use]
    #[inline(always)]
    pub const fn compid(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Component ID."]
    #[inline(always)]
    pub const fn set_compid(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Compid {
    #[inline(always)]
    fn default() -> Compid {
        Compid(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Compid {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Compid")
            .field("compid", &self.compid())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Compid {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Compid {{ compid: {=u32:?} }}", self.compid())
    }
}
#[doc = "Entry."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Entry(pub u32);
impl Entry {
    #[doc = "ENTRY."]
    #[must_use]
    #[inline(always)]
    pub const fn entry(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "ENTRY."]
    #[inline(always)]
    pub const fn set_entry(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Entry {
    #[inline(always)]
    fn default() -> Entry {
        Entry(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Entry {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Entry")
            .field("entry", &self.entry())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Entry {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Entry {{ entry: {=u32:?} }}", self.entry())
    }
}
#[doc = "Peripheral ID Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Periphid(pub u32);
impl Periphid {
    #[doc = "PERIPHID."]
    #[must_use]
    #[inline(always)]
    pub const fn periphid(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "PERIPHID."]
    #[inline(always)]
    pub const fn set_periphid(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Periphid {
    #[inline(always)]
    fn default() -> Periphid {
        Periphid(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Periphid {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Periphid")
            .field("periphid", &self.periphid())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Periphid {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Periphid {{ periphid: {=u32:?} }}", self.periphid())
    }
}
#[doc = "System Access Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sysaccess(pub u32);
impl Sysaccess {
    #[doc = "SYSACCESS."]
    #[must_use]
    #[inline(always)]
    pub const fn sysaccess(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "SYSACCESS."]
    #[inline(always)]
    pub const fn set_sysaccess(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Sysaccess {
    #[inline(always)]
    fn default() -> Sysaccess {
        Sysaccess(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Sysaccess {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sysaccess")
            .field("sysaccess", &self.sysaccess())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sysaccess {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Sysaccess {{ sysaccess: {=u32:?} }}", self.sysaccess())
    }
}
#[doc = "End of Table Marker Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tablemark(pub u32);
impl Tablemark {
    #[doc = "MARK."]
    #[must_use]
    #[inline(always)]
    pub const fn mark(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "MARK."]
    #[inline(always)]
    pub const fn set_mark(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Tablemark {
    #[inline(always)]
    fn default() -> Tablemark {
        Tablemark(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Tablemark {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Tablemark")
            .field("mark", &self.mark())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Tablemark {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Tablemark {{ mark: {=u32:?} }}", self.mark())
    }
}
