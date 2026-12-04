#[doc = "Master Privilege Register A."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mpra(pub u32);
impl Mpra {
    #[doc = "Master 4 Privilege Level."]
    #[must_use]
    #[inline(always)]
    pub const fn mpl4(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Master 4 Privilege Level."]
    #[inline(always)]
    pub const fn set_mpl4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Master 4 Trusted For Writes."]
    #[must_use]
    #[inline(always)]
    pub const fn mtw4(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Master 4 Trusted For Writes."]
    #[inline(always)]
    pub const fn set_mtw4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Master 4 Trusted For Read."]
    #[must_use]
    #[inline(always)]
    pub const fn mtr4(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Master 4 Trusted For Read."]
    #[inline(always)]
    pub const fn set_mtr4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Master 3 Privilege Level."]
    #[must_use]
    #[inline(always)]
    pub const fn mpl3(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Master 3 Privilege Level."]
    #[inline(always)]
    pub const fn set_mpl3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Master 3 Trusted For Writes."]
    #[must_use]
    #[inline(always)]
    pub const fn mtw3(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Master 3 Trusted For Writes."]
    #[inline(always)]
    pub const fn set_mtw3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Master 3 Trusted For Read."]
    #[must_use]
    #[inline(always)]
    pub const fn mtr3(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "Master 3 Trusted For Read."]
    #[inline(always)]
    pub const fn set_mtr3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "Master 2 Privilege Level."]
    #[must_use]
    #[inline(always)]
    pub const fn mpl2(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Master 2 Privilege Level."]
    #[inline(always)]
    pub const fn set_mpl2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "Master 2 Trusted For Writes."]
    #[must_use]
    #[inline(always)]
    pub const fn mtw2(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "Master 2 Trusted For Writes."]
    #[inline(always)]
    pub const fn set_mtw2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "Master 2 Trusted For Read."]
    #[must_use]
    #[inline(always)]
    pub const fn mtr2(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "Master 2 Trusted For Read."]
    #[inline(always)]
    pub const fn set_mtr2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "Master 1 Privilege Level."]
    #[must_use]
    #[inline(always)]
    pub const fn mpl1(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Master 1 Privilege Level."]
    #[inline(always)]
    pub const fn set_mpl1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "Master 1 Trusted for Writes."]
    #[must_use]
    #[inline(always)]
    pub const fn mtw1(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Master 1 Trusted for Writes."]
    #[inline(always)]
    pub const fn set_mtw1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "Master 1 Trusted for Read."]
    #[must_use]
    #[inline(always)]
    pub const fn mtr1(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Master 1 Trusted for Read."]
    #[inline(always)]
    pub const fn set_mtr1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "Master 0 Privilege Level."]
    #[must_use]
    #[inline(always)]
    pub const fn mpl0(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "Master 0 Privilege Level."]
    #[inline(always)]
    pub const fn set_mpl0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
    #[doc = "Master 0 Trusted For Writes."]
    #[must_use]
    #[inline(always)]
    pub const fn mtw0(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Master 0 Trusted For Writes."]
    #[inline(always)]
    pub const fn set_mtw0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Master 0 Trusted For Read."]
    #[must_use]
    #[inline(always)]
    pub const fn mtr0(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Master 0 Trusted For Read."]
    #[inline(always)]
    pub const fn set_mtr0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
}
impl Default for Mpra {
    #[inline(always)]
    fn default() -> Mpra {
        Mpra(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Mpra {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Mpra")
            .field("mpl4", &self.mpl4())
            .field("mtw4", &self.mtw4())
            .field("mtr4", &self.mtr4())
            .field("mpl3", &self.mpl3())
            .field("mtw3", &self.mtw3())
            .field("mtr3", &self.mtr3())
            .field("mpl2", &self.mpl2())
            .field("mtw2", &self.mtw2())
            .field("mtr2", &self.mtr2())
            .field("mpl1", &self.mpl1())
            .field("mtw1", &self.mtw1())
            .field("mtr1", &self.mtr1())
            .field("mpl0", &self.mpl0())
            .field("mtw0", &self.mtw0())
            .field("mtr0", &self.mtr0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Mpra {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Mpra {{ mpl4: {=bool:?}, mtw4: {=bool:?}, mtr4: {=bool:?}, mpl3: {=bool:?}, mtw3: {=bool:?}, mtr3: {=bool:?}, mpl2: {=bool:?}, mtw2: {=bool:?}, mtr2: {=bool:?}, mpl1: {=bool:?}, mtw1: {=bool:?}, mtr1: {=bool:?}, mpl0: {=bool:?}, mtw0: {=bool:?}, mtr0: {=bool:?} }}",
            self.mpl4(),
            self.mtw4(),
            self.mtr4(),
            self.mpl3(),
            self.mtw3(),
            self.mtr3(),
            self.mpl2(),
            self.mtw2(),
            self.mtr2(),
            self.mpl1(),
            self.mtw1(),
            self.mtr1(),
            self.mpl0(),
            self.mtw0(),
            self.mtr0()
        )
    }
}
#[doc = "Peripheral Access Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pacra(pub u32);
impl Pacra {
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp7(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp7(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp7(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp6(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp6(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp6(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp5(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp5(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp5(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp4(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp4(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp4(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp3(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp3(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp3(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp2(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp2(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp2(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp1(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp1(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp1(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp0(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp0(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp0(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
}
impl Default for Pacra {
    #[inline(always)]
    fn default() -> Pacra {
        Pacra(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Pacra {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pacra")
            .field("tp7", &self.tp7())
            .field("wp7", &self.wp7())
            .field("sp7", &self.sp7())
            .field("tp6", &self.tp6())
            .field("wp6", &self.wp6())
            .field("sp6", &self.sp6())
            .field("tp5", &self.tp5())
            .field("wp5", &self.wp5())
            .field("sp5", &self.sp5())
            .field("tp4", &self.tp4())
            .field("wp4", &self.wp4())
            .field("sp4", &self.sp4())
            .field("tp3", &self.tp3())
            .field("wp3", &self.wp3())
            .field("sp3", &self.sp3())
            .field("tp2", &self.tp2())
            .field("wp2", &self.wp2())
            .field("sp2", &self.sp2())
            .field("tp1", &self.tp1())
            .field("wp1", &self.wp1())
            .field("sp1", &self.sp1())
            .field("tp0", &self.tp0())
            .field("wp0", &self.wp0())
            .field("sp0", &self.sp0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pacra {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pacra {{ tp7: {=bool:?}, wp7: {=bool:?}, sp7: {=bool:?}, tp6: {=bool:?}, wp6: {=bool:?}, sp6: {=bool:?}, tp5: {=bool:?}, wp5: {=bool:?}, sp5: {=bool:?}, tp4: {=bool:?}, wp4: {=bool:?}, sp4: {=bool:?}, tp3: {=bool:?}, wp3: {=bool:?}, sp3: {=bool:?}, tp2: {=bool:?}, wp2: {=bool:?}, sp2: {=bool:?}, tp1: {=bool:?}, wp1: {=bool:?}, sp1: {=bool:?}, tp0: {=bool:?}, wp0: {=bool:?}, sp0: {=bool:?} }}",
            self.tp7(),
            self.wp7(),
            self.sp7(),
            self.tp6(),
            self.wp6(),
            self.sp6(),
            self.tp5(),
            self.wp5(),
            self.sp5(),
            self.tp4(),
            self.wp4(),
            self.sp4(),
            self.tp3(),
            self.wp3(),
            self.sp3(),
            self.tp2(),
            self.wp2(),
            self.sp2(),
            self.tp1(),
            self.wp1(),
            self.sp1(),
            self.tp0(),
            self.wp0(),
            self.sp0()
        )
    }
}
#[doc = "Peripheral Access Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pacrb(pub u32);
impl Pacrb {
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp7(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp7(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp7(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp6(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp6(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp6(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp5(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp5(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp5(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp4(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp4(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp4(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp3(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp3(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp3(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp2(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp2(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp2(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp1(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp1(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp1(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp0(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp0(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp0(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
}
impl Default for Pacrb {
    #[inline(always)]
    fn default() -> Pacrb {
        Pacrb(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Pacrb {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pacrb")
            .field("tp7", &self.tp7())
            .field("wp7", &self.wp7())
            .field("sp7", &self.sp7())
            .field("tp6", &self.tp6())
            .field("wp6", &self.wp6())
            .field("sp6", &self.sp6())
            .field("tp5", &self.tp5())
            .field("wp5", &self.wp5())
            .field("sp5", &self.sp5())
            .field("tp4", &self.tp4())
            .field("wp4", &self.wp4())
            .field("sp4", &self.sp4())
            .field("tp3", &self.tp3())
            .field("wp3", &self.wp3())
            .field("sp3", &self.sp3())
            .field("tp2", &self.tp2())
            .field("wp2", &self.wp2())
            .field("sp2", &self.sp2())
            .field("tp1", &self.tp1())
            .field("wp1", &self.wp1())
            .field("sp1", &self.sp1())
            .field("tp0", &self.tp0())
            .field("wp0", &self.wp0())
            .field("sp0", &self.sp0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pacrb {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pacrb {{ tp7: {=bool:?}, wp7: {=bool:?}, sp7: {=bool:?}, tp6: {=bool:?}, wp6: {=bool:?}, sp6: {=bool:?}, tp5: {=bool:?}, wp5: {=bool:?}, sp5: {=bool:?}, tp4: {=bool:?}, wp4: {=bool:?}, sp4: {=bool:?}, tp3: {=bool:?}, wp3: {=bool:?}, sp3: {=bool:?}, tp2: {=bool:?}, wp2: {=bool:?}, sp2: {=bool:?}, tp1: {=bool:?}, wp1: {=bool:?}, sp1: {=bool:?}, tp0: {=bool:?}, wp0: {=bool:?}, sp0: {=bool:?} }}",
            self.tp7(),
            self.wp7(),
            self.sp7(),
            self.tp6(),
            self.wp6(),
            self.sp6(),
            self.tp5(),
            self.wp5(),
            self.sp5(),
            self.tp4(),
            self.wp4(),
            self.sp4(),
            self.tp3(),
            self.wp3(),
            self.sp3(),
            self.tp2(),
            self.wp2(),
            self.sp2(),
            self.tp1(),
            self.wp1(),
            self.sp1(),
            self.tp0(),
            self.wp0(),
            self.sp0()
        )
    }
}
#[doc = "Peripheral Access Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pacrc(pub u32);
impl Pacrc {
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp7(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp7(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp7(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp6(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp6(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp6(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp5(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp5(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp5(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp4(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp4(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp4(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp3(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp3(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp3(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp2(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp2(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp2(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp1(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp1(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp1(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp0(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp0(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp0(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
}
impl Default for Pacrc {
    #[inline(always)]
    fn default() -> Pacrc {
        Pacrc(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Pacrc {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pacrc")
            .field("tp7", &self.tp7())
            .field("wp7", &self.wp7())
            .field("sp7", &self.sp7())
            .field("tp6", &self.tp6())
            .field("wp6", &self.wp6())
            .field("sp6", &self.sp6())
            .field("tp5", &self.tp5())
            .field("wp5", &self.wp5())
            .field("sp5", &self.sp5())
            .field("tp4", &self.tp4())
            .field("wp4", &self.wp4())
            .field("sp4", &self.sp4())
            .field("tp3", &self.tp3())
            .field("wp3", &self.wp3())
            .field("sp3", &self.sp3())
            .field("tp2", &self.tp2())
            .field("wp2", &self.wp2())
            .field("sp2", &self.sp2())
            .field("tp1", &self.tp1())
            .field("wp1", &self.wp1())
            .field("sp1", &self.sp1())
            .field("tp0", &self.tp0())
            .field("wp0", &self.wp0())
            .field("sp0", &self.sp0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pacrc {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pacrc {{ tp7: {=bool:?}, wp7: {=bool:?}, sp7: {=bool:?}, tp6: {=bool:?}, wp6: {=bool:?}, sp6: {=bool:?}, tp5: {=bool:?}, wp5: {=bool:?}, sp5: {=bool:?}, tp4: {=bool:?}, wp4: {=bool:?}, sp4: {=bool:?}, tp3: {=bool:?}, wp3: {=bool:?}, sp3: {=bool:?}, tp2: {=bool:?}, wp2: {=bool:?}, sp2: {=bool:?}, tp1: {=bool:?}, wp1: {=bool:?}, sp1: {=bool:?}, tp0: {=bool:?}, wp0: {=bool:?}, sp0: {=bool:?} }}",
            self.tp7(),
            self.wp7(),
            self.sp7(),
            self.tp6(),
            self.wp6(),
            self.sp6(),
            self.tp5(),
            self.wp5(),
            self.sp5(),
            self.tp4(),
            self.wp4(),
            self.sp4(),
            self.tp3(),
            self.wp3(),
            self.sp3(),
            self.tp2(),
            self.wp2(),
            self.sp2(),
            self.tp1(),
            self.wp1(),
            self.sp1(),
            self.tp0(),
            self.wp0(),
            self.sp0()
        )
    }
}
#[doc = "Peripheral Access Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pacrd(pub u32);
impl Pacrd {
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp7(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp7(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp7(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp6(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp6(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp6(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp5(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp5(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp5(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp4(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp4(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp4(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp3(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp3(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp3(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp2(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp2(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp2(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp1(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp1(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp1(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp0(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp0(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp0(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
}
impl Default for Pacrd {
    #[inline(always)]
    fn default() -> Pacrd {
        Pacrd(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Pacrd {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pacrd")
            .field("tp7", &self.tp7())
            .field("wp7", &self.wp7())
            .field("sp7", &self.sp7())
            .field("tp6", &self.tp6())
            .field("wp6", &self.wp6())
            .field("sp6", &self.sp6())
            .field("tp5", &self.tp5())
            .field("wp5", &self.wp5())
            .field("sp5", &self.sp5())
            .field("tp4", &self.tp4())
            .field("wp4", &self.wp4())
            .field("sp4", &self.sp4())
            .field("tp3", &self.tp3())
            .field("wp3", &self.wp3())
            .field("sp3", &self.sp3())
            .field("tp2", &self.tp2())
            .field("wp2", &self.wp2())
            .field("sp2", &self.sp2())
            .field("tp1", &self.tp1())
            .field("wp1", &self.wp1())
            .field("sp1", &self.sp1())
            .field("tp0", &self.tp0())
            .field("wp0", &self.wp0())
            .field("sp0", &self.sp0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pacrd {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pacrd {{ tp7: {=bool:?}, wp7: {=bool:?}, sp7: {=bool:?}, tp6: {=bool:?}, wp6: {=bool:?}, sp6: {=bool:?}, tp5: {=bool:?}, wp5: {=bool:?}, sp5: {=bool:?}, tp4: {=bool:?}, wp4: {=bool:?}, sp4: {=bool:?}, tp3: {=bool:?}, wp3: {=bool:?}, sp3: {=bool:?}, tp2: {=bool:?}, wp2: {=bool:?}, sp2: {=bool:?}, tp1: {=bool:?}, wp1: {=bool:?}, sp1: {=bool:?}, tp0: {=bool:?}, wp0: {=bool:?}, sp0: {=bool:?} }}",
            self.tp7(),
            self.wp7(),
            self.sp7(),
            self.tp6(),
            self.wp6(),
            self.sp6(),
            self.tp5(),
            self.wp5(),
            self.sp5(),
            self.tp4(),
            self.wp4(),
            self.sp4(),
            self.tp3(),
            self.wp3(),
            self.sp3(),
            self.tp2(),
            self.wp2(),
            self.sp2(),
            self.tp1(),
            self.wp1(),
            self.sp1(),
            self.tp0(),
            self.wp0(),
            self.sp0()
        )
    }
}
#[doc = "Peripheral Access Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pacre(pub u32);
impl Pacre {
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp7(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp7(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp7(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp6(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp6(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp6(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp5(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp5(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp5(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp4(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp4(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp4(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp3(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp3(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp3(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp2(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp2(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp2(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp1(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp1(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp1(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp0(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp0(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp0(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
}
impl Default for Pacre {
    #[inline(always)]
    fn default() -> Pacre {
        Pacre(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Pacre {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pacre")
            .field("tp7", &self.tp7())
            .field("wp7", &self.wp7())
            .field("sp7", &self.sp7())
            .field("tp6", &self.tp6())
            .field("wp6", &self.wp6())
            .field("sp6", &self.sp6())
            .field("tp5", &self.tp5())
            .field("wp5", &self.wp5())
            .field("sp5", &self.sp5())
            .field("tp4", &self.tp4())
            .field("wp4", &self.wp4())
            .field("sp4", &self.sp4())
            .field("tp3", &self.tp3())
            .field("wp3", &self.wp3())
            .field("sp3", &self.sp3())
            .field("tp2", &self.tp2())
            .field("wp2", &self.wp2())
            .field("sp2", &self.sp2())
            .field("tp1", &self.tp1())
            .field("wp1", &self.wp1())
            .field("sp1", &self.sp1())
            .field("tp0", &self.tp0())
            .field("wp0", &self.wp0())
            .field("sp0", &self.sp0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pacre {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pacre {{ tp7: {=bool:?}, wp7: {=bool:?}, sp7: {=bool:?}, tp6: {=bool:?}, wp6: {=bool:?}, sp6: {=bool:?}, tp5: {=bool:?}, wp5: {=bool:?}, sp5: {=bool:?}, tp4: {=bool:?}, wp4: {=bool:?}, sp4: {=bool:?}, tp3: {=bool:?}, wp3: {=bool:?}, sp3: {=bool:?}, tp2: {=bool:?}, wp2: {=bool:?}, sp2: {=bool:?}, tp1: {=bool:?}, wp1: {=bool:?}, sp1: {=bool:?}, tp0: {=bool:?}, wp0: {=bool:?}, sp0: {=bool:?} }}",
            self.tp7(),
            self.wp7(),
            self.sp7(),
            self.tp6(),
            self.wp6(),
            self.sp6(),
            self.tp5(),
            self.wp5(),
            self.sp5(),
            self.tp4(),
            self.wp4(),
            self.sp4(),
            self.tp3(),
            self.wp3(),
            self.sp3(),
            self.tp2(),
            self.wp2(),
            self.sp2(),
            self.tp1(),
            self.wp1(),
            self.sp1(),
            self.tp0(),
            self.wp0(),
            self.sp0()
        )
    }
}
#[doc = "Peripheral Access Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pacrf(pub u32);
impl Pacrf {
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp7(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp7(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp7(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp6(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp6(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp6(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp5(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp5(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp5(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp4(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp4(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp4(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp3(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp3(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp3(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp2(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp2(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp2(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp1(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp1(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp1(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp0(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp0(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp0(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
}
impl Default for Pacrf {
    #[inline(always)]
    fn default() -> Pacrf {
        Pacrf(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Pacrf {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pacrf")
            .field("tp7", &self.tp7())
            .field("wp7", &self.wp7())
            .field("sp7", &self.sp7())
            .field("tp6", &self.tp6())
            .field("wp6", &self.wp6())
            .field("sp6", &self.sp6())
            .field("tp5", &self.tp5())
            .field("wp5", &self.wp5())
            .field("sp5", &self.sp5())
            .field("tp4", &self.tp4())
            .field("wp4", &self.wp4())
            .field("sp4", &self.sp4())
            .field("tp3", &self.tp3())
            .field("wp3", &self.wp3())
            .field("sp3", &self.sp3())
            .field("tp2", &self.tp2())
            .field("wp2", &self.wp2())
            .field("sp2", &self.sp2())
            .field("tp1", &self.tp1())
            .field("wp1", &self.wp1())
            .field("sp1", &self.sp1())
            .field("tp0", &self.tp0())
            .field("wp0", &self.wp0())
            .field("sp0", &self.sp0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pacrf {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pacrf {{ tp7: {=bool:?}, wp7: {=bool:?}, sp7: {=bool:?}, tp6: {=bool:?}, wp6: {=bool:?}, sp6: {=bool:?}, tp5: {=bool:?}, wp5: {=bool:?}, sp5: {=bool:?}, tp4: {=bool:?}, wp4: {=bool:?}, sp4: {=bool:?}, tp3: {=bool:?}, wp3: {=bool:?}, sp3: {=bool:?}, tp2: {=bool:?}, wp2: {=bool:?}, sp2: {=bool:?}, tp1: {=bool:?}, wp1: {=bool:?}, sp1: {=bool:?}, tp0: {=bool:?}, wp0: {=bool:?}, sp0: {=bool:?} }}",
            self.tp7(),
            self.wp7(),
            self.sp7(),
            self.tp6(),
            self.wp6(),
            self.sp6(),
            self.tp5(),
            self.wp5(),
            self.sp5(),
            self.tp4(),
            self.wp4(),
            self.sp4(),
            self.tp3(),
            self.wp3(),
            self.sp3(),
            self.tp2(),
            self.wp2(),
            self.sp2(),
            self.tp1(),
            self.wp1(),
            self.sp1(),
            self.tp0(),
            self.wp0(),
            self.sp0()
        )
    }
}
#[doc = "Peripheral Access Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pacrg(pub u32);
impl Pacrg {
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp7(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp7(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp7(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp6(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp6(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp6(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp5(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp5(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp5(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp4(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp4(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp4(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp3(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp3(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp3(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp2(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp2(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp2(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp1(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp1(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp1(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp0(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp0(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp0(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
}
impl Default for Pacrg {
    #[inline(always)]
    fn default() -> Pacrg {
        Pacrg(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Pacrg {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pacrg")
            .field("tp7", &self.tp7())
            .field("wp7", &self.wp7())
            .field("sp7", &self.sp7())
            .field("tp6", &self.tp6())
            .field("wp6", &self.wp6())
            .field("sp6", &self.sp6())
            .field("tp5", &self.tp5())
            .field("wp5", &self.wp5())
            .field("sp5", &self.sp5())
            .field("tp4", &self.tp4())
            .field("wp4", &self.wp4())
            .field("sp4", &self.sp4())
            .field("tp3", &self.tp3())
            .field("wp3", &self.wp3())
            .field("sp3", &self.sp3())
            .field("tp2", &self.tp2())
            .field("wp2", &self.wp2())
            .field("sp2", &self.sp2())
            .field("tp1", &self.tp1())
            .field("wp1", &self.wp1())
            .field("sp1", &self.sp1())
            .field("tp0", &self.tp0())
            .field("wp0", &self.wp0())
            .field("sp0", &self.sp0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pacrg {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pacrg {{ tp7: {=bool:?}, wp7: {=bool:?}, sp7: {=bool:?}, tp6: {=bool:?}, wp6: {=bool:?}, sp6: {=bool:?}, tp5: {=bool:?}, wp5: {=bool:?}, sp5: {=bool:?}, tp4: {=bool:?}, wp4: {=bool:?}, sp4: {=bool:?}, tp3: {=bool:?}, wp3: {=bool:?}, sp3: {=bool:?}, tp2: {=bool:?}, wp2: {=bool:?}, sp2: {=bool:?}, tp1: {=bool:?}, wp1: {=bool:?}, sp1: {=bool:?}, tp0: {=bool:?}, wp0: {=bool:?}, sp0: {=bool:?} }}",
            self.tp7(),
            self.wp7(),
            self.sp7(),
            self.tp6(),
            self.wp6(),
            self.sp6(),
            self.tp5(),
            self.wp5(),
            self.sp5(),
            self.tp4(),
            self.wp4(),
            self.sp4(),
            self.tp3(),
            self.wp3(),
            self.sp3(),
            self.tp2(),
            self.wp2(),
            self.sp2(),
            self.tp1(),
            self.wp1(),
            self.sp1(),
            self.tp0(),
            self.wp0(),
            self.sp0()
        )
    }
}
#[doc = "Peripheral Access Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pacrh(pub u32);
impl Pacrh {
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp7(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp7(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp7(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp6(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp6(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp6(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp5(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp5(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp5(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp4(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp4(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp4(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp3(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp3(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp3(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp2(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp2(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp2(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp1(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp1(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp1(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp0(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp0(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp0(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
}
impl Default for Pacrh {
    #[inline(always)]
    fn default() -> Pacrh {
        Pacrh(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Pacrh {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pacrh")
            .field("tp7", &self.tp7())
            .field("wp7", &self.wp7())
            .field("sp7", &self.sp7())
            .field("tp6", &self.tp6())
            .field("wp6", &self.wp6())
            .field("sp6", &self.sp6())
            .field("tp5", &self.tp5())
            .field("wp5", &self.wp5())
            .field("sp5", &self.sp5())
            .field("tp4", &self.tp4())
            .field("wp4", &self.wp4())
            .field("sp4", &self.sp4())
            .field("tp3", &self.tp3())
            .field("wp3", &self.wp3())
            .field("sp3", &self.sp3())
            .field("tp2", &self.tp2())
            .field("wp2", &self.wp2())
            .field("sp2", &self.sp2())
            .field("tp1", &self.tp1())
            .field("wp1", &self.wp1())
            .field("sp1", &self.sp1())
            .field("tp0", &self.tp0())
            .field("wp0", &self.wp0())
            .field("sp0", &self.sp0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pacrh {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pacrh {{ tp7: {=bool:?}, wp7: {=bool:?}, sp7: {=bool:?}, tp6: {=bool:?}, wp6: {=bool:?}, sp6: {=bool:?}, tp5: {=bool:?}, wp5: {=bool:?}, sp5: {=bool:?}, tp4: {=bool:?}, wp4: {=bool:?}, sp4: {=bool:?}, tp3: {=bool:?}, wp3: {=bool:?}, sp3: {=bool:?}, tp2: {=bool:?}, wp2: {=bool:?}, sp2: {=bool:?}, tp1: {=bool:?}, wp1: {=bool:?}, sp1: {=bool:?}, tp0: {=bool:?}, wp0: {=bool:?}, sp0: {=bool:?} }}",
            self.tp7(),
            self.wp7(),
            self.sp7(),
            self.tp6(),
            self.wp6(),
            self.sp6(),
            self.tp5(),
            self.wp5(),
            self.sp5(),
            self.tp4(),
            self.wp4(),
            self.sp4(),
            self.tp3(),
            self.wp3(),
            self.sp3(),
            self.tp2(),
            self.wp2(),
            self.sp2(),
            self.tp1(),
            self.wp1(),
            self.sp1(),
            self.tp0(),
            self.wp0(),
            self.sp0()
        )
    }
}
#[doc = "Peripheral Access Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pacri(pub u32);
impl Pacri {
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp7(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp7(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp7(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp6(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp6(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp6(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp5(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp5(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp5(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp4(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp4(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp4(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp3(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp3(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp3(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp2(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp2(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp2(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp1(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp1(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp1(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp0(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp0(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp0(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
}
impl Default for Pacri {
    #[inline(always)]
    fn default() -> Pacri {
        Pacri(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Pacri {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pacri")
            .field("tp7", &self.tp7())
            .field("wp7", &self.wp7())
            .field("sp7", &self.sp7())
            .field("tp6", &self.tp6())
            .field("wp6", &self.wp6())
            .field("sp6", &self.sp6())
            .field("tp5", &self.tp5())
            .field("wp5", &self.wp5())
            .field("sp5", &self.sp5())
            .field("tp4", &self.tp4())
            .field("wp4", &self.wp4())
            .field("sp4", &self.sp4())
            .field("tp3", &self.tp3())
            .field("wp3", &self.wp3())
            .field("sp3", &self.sp3())
            .field("tp2", &self.tp2())
            .field("wp2", &self.wp2())
            .field("sp2", &self.sp2())
            .field("tp1", &self.tp1())
            .field("wp1", &self.wp1())
            .field("sp1", &self.sp1())
            .field("tp0", &self.tp0())
            .field("wp0", &self.wp0())
            .field("sp0", &self.sp0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pacri {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pacri {{ tp7: {=bool:?}, wp7: {=bool:?}, sp7: {=bool:?}, tp6: {=bool:?}, wp6: {=bool:?}, sp6: {=bool:?}, tp5: {=bool:?}, wp5: {=bool:?}, sp5: {=bool:?}, tp4: {=bool:?}, wp4: {=bool:?}, sp4: {=bool:?}, tp3: {=bool:?}, wp3: {=bool:?}, sp3: {=bool:?}, tp2: {=bool:?}, wp2: {=bool:?}, sp2: {=bool:?}, tp1: {=bool:?}, wp1: {=bool:?}, sp1: {=bool:?}, tp0: {=bool:?}, wp0: {=bool:?}, sp0: {=bool:?} }}",
            self.tp7(),
            self.wp7(),
            self.sp7(),
            self.tp6(),
            self.wp6(),
            self.sp6(),
            self.tp5(),
            self.wp5(),
            self.sp5(),
            self.tp4(),
            self.wp4(),
            self.sp4(),
            self.tp3(),
            self.wp3(),
            self.sp3(),
            self.tp2(),
            self.wp2(),
            self.sp2(),
            self.tp1(),
            self.wp1(),
            self.sp1(),
            self.tp0(),
            self.wp0(),
            self.sp0()
        )
    }
}
#[doc = "Peripheral Access Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pacrj(pub u32);
impl Pacrj {
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp7(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp7(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp7(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp6(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp6(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp6(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp5(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp5(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp5(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp4(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp4(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp4(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp3(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp3(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp3(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp2(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp2(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp2(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp1(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp1(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp1(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp0(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp0(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp0(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
}
impl Default for Pacrj {
    #[inline(always)]
    fn default() -> Pacrj {
        Pacrj(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Pacrj {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pacrj")
            .field("tp7", &self.tp7())
            .field("wp7", &self.wp7())
            .field("sp7", &self.sp7())
            .field("tp6", &self.tp6())
            .field("wp6", &self.wp6())
            .field("sp6", &self.sp6())
            .field("tp5", &self.tp5())
            .field("wp5", &self.wp5())
            .field("sp5", &self.sp5())
            .field("tp4", &self.tp4())
            .field("wp4", &self.wp4())
            .field("sp4", &self.sp4())
            .field("tp3", &self.tp3())
            .field("wp3", &self.wp3())
            .field("sp3", &self.sp3())
            .field("tp2", &self.tp2())
            .field("wp2", &self.wp2())
            .field("sp2", &self.sp2())
            .field("tp1", &self.tp1())
            .field("wp1", &self.wp1())
            .field("sp1", &self.sp1())
            .field("tp0", &self.tp0())
            .field("wp0", &self.wp0())
            .field("sp0", &self.sp0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pacrj {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pacrj {{ tp7: {=bool:?}, wp7: {=bool:?}, sp7: {=bool:?}, tp6: {=bool:?}, wp6: {=bool:?}, sp6: {=bool:?}, tp5: {=bool:?}, wp5: {=bool:?}, sp5: {=bool:?}, tp4: {=bool:?}, wp4: {=bool:?}, sp4: {=bool:?}, tp3: {=bool:?}, wp3: {=bool:?}, sp3: {=bool:?}, tp2: {=bool:?}, wp2: {=bool:?}, sp2: {=bool:?}, tp1: {=bool:?}, wp1: {=bool:?}, sp1: {=bool:?}, tp0: {=bool:?}, wp0: {=bool:?}, sp0: {=bool:?} }}",
            self.tp7(),
            self.wp7(),
            self.sp7(),
            self.tp6(),
            self.wp6(),
            self.sp6(),
            self.tp5(),
            self.wp5(),
            self.sp5(),
            self.tp4(),
            self.wp4(),
            self.sp4(),
            self.tp3(),
            self.wp3(),
            self.sp3(),
            self.tp2(),
            self.wp2(),
            self.sp2(),
            self.tp1(),
            self.wp1(),
            self.sp1(),
            self.tp0(),
            self.wp0(),
            self.sp0()
        )
    }
}
#[doc = "Peripheral Access Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pacrk(pub u32);
impl Pacrk {
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp7(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp7(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp7(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp6(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp6(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp6(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp5(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp5(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp5(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp4(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp4(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp4(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp3(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp3(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp3(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp2(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp2(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp2(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp1(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp1(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp1(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp0(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp0(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp0(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
}
impl Default for Pacrk {
    #[inline(always)]
    fn default() -> Pacrk {
        Pacrk(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Pacrk {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pacrk")
            .field("tp7", &self.tp7())
            .field("wp7", &self.wp7())
            .field("sp7", &self.sp7())
            .field("tp6", &self.tp6())
            .field("wp6", &self.wp6())
            .field("sp6", &self.sp6())
            .field("tp5", &self.tp5())
            .field("wp5", &self.wp5())
            .field("sp5", &self.sp5())
            .field("tp4", &self.tp4())
            .field("wp4", &self.wp4())
            .field("sp4", &self.sp4())
            .field("tp3", &self.tp3())
            .field("wp3", &self.wp3())
            .field("sp3", &self.sp3())
            .field("tp2", &self.tp2())
            .field("wp2", &self.wp2())
            .field("sp2", &self.sp2())
            .field("tp1", &self.tp1())
            .field("wp1", &self.wp1())
            .field("sp1", &self.sp1())
            .field("tp0", &self.tp0())
            .field("wp0", &self.wp0())
            .field("sp0", &self.sp0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pacrk {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pacrk {{ tp7: {=bool:?}, wp7: {=bool:?}, sp7: {=bool:?}, tp6: {=bool:?}, wp6: {=bool:?}, sp6: {=bool:?}, tp5: {=bool:?}, wp5: {=bool:?}, sp5: {=bool:?}, tp4: {=bool:?}, wp4: {=bool:?}, sp4: {=bool:?}, tp3: {=bool:?}, wp3: {=bool:?}, sp3: {=bool:?}, tp2: {=bool:?}, wp2: {=bool:?}, sp2: {=bool:?}, tp1: {=bool:?}, wp1: {=bool:?}, sp1: {=bool:?}, tp0: {=bool:?}, wp0: {=bool:?}, sp0: {=bool:?} }}",
            self.tp7(),
            self.wp7(),
            self.sp7(),
            self.tp6(),
            self.wp6(),
            self.sp6(),
            self.tp5(),
            self.wp5(),
            self.sp5(),
            self.tp4(),
            self.wp4(),
            self.sp4(),
            self.tp3(),
            self.wp3(),
            self.sp3(),
            self.tp2(),
            self.wp2(),
            self.sp2(),
            self.tp1(),
            self.wp1(),
            self.sp1(),
            self.tp0(),
            self.wp0(),
            self.sp0()
        )
    }
}
#[doc = "Peripheral Access Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pacrl(pub u32);
impl Pacrl {
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp7(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp7(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp7(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp6(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp6(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp6(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp5(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp5(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp5(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp4(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp4(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp4(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp3(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp3(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp3(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp2(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp2(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp2(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp1(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp1(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp1(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp0(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp0(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp0(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
}
impl Default for Pacrl {
    #[inline(always)]
    fn default() -> Pacrl {
        Pacrl(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Pacrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pacrl")
            .field("tp7", &self.tp7())
            .field("wp7", &self.wp7())
            .field("sp7", &self.sp7())
            .field("tp6", &self.tp6())
            .field("wp6", &self.wp6())
            .field("sp6", &self.sp6())
            .field("tp5", &self.tp5())
            .field("wp5", &self.wp5())
            .field("sp5", &self.sp5())
            .field("tp4", &self.tp4())
            .field("wp4", &self.wp4())
            .field("sp4", &self.sp4())
            .field("tp3", &self.tp3())
            .field("wp3", &self.wp3())
            .field("sp3", &self.sp3())
            .field("tp2", &self.tp2())
            .field("wp2", &self.wp2())
            .field("sp2", &self.sp2())
            .field("tp1", &self.tp1())
            .field("wp1", &self.wp1())
            .field("sp1", &self.sp1())
            .field("tp0", &self.tp0())
            .field("wp0", &self.wp0())
            .field("sp0", &self.sp0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pacrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pacrl {{ tp7: {=bool:?}, wp7: {=bool:?}, sp7: {=bool:?}, tp6: {=bool:?}, wp6: {=bool:?}, sp6: {=bool:?}, tp5: {=bool:?}, wp5: {=bool:?}, sp5: {=bool:?}, tp4: {=bool:?}, wp4: {=bool:?}, sp4: {=bool:?}, tp3: {=bool:?}, wp3: {=bool:?}, sp3: {=bool:?}, tp2: {=bool:?}, wp2: {=bool:?}, sp2: {=bool:?}, tp1: {=bool:?}, wp1: {=bool:?}, sp1: {=bool:?}, tp0: {=bool:?}, wp0: {=bool:?}, sp0: {=bool:?} }}",
            self.tp7(),
            self.wp7(),
            self.sp7(),
            self.tp6(),
            self.wp6(),
            self.sp6(),
            self.tp5(),
            self.wp5(),
            self.sp5(),
            self.tp4(),
            self.wp4(),
            self.sp4(),
            self.tp3(),
            self.wp3(),
            self.sp3(),
            self.tp2(),
            self.wp2(),
            self.sp2(),
            self.tp1(),
            self.wp1(),
            self.sp1(),
            self.tp0(),
            self.wp0(),
            self.sp0()
        )
    }
}
#[doc = "Peripheral Access Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pacrm(pub u32);
impl Pacrm {
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp7(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp7(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp7(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp6(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp6(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp6(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp5(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp5(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp5(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp4(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp4(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp4(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp3(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp3(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp3(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp2(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp2(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp2(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp1(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp1(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp1(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp0(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp0(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp0(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
}
impl Default for Pacrm {
    #[inline(always)]
    fn default() -> Pacrm {
        Pacrm(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Pacrm {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pacrm")
            .field("tp7", &self.tp7())
            .field("wp7", &self.wp7())
            .field("sp7", &self.sp7())
            .field("tp6", &self.tp6())
            .field("wp6", &self.wp6())
            .field("sp6", &self.sp6())
            .field("tp5", &self.tp5())
            .field("wp5", &self.wp5())
            .field("sp5", &self.sp5())
            .field("tp4", &self.tp4())
            .field("wp4", &self.wp4())
            .field("sp4", &self.sp4())
            .field("tp3", &self.tp3())
            .field("wp3", &self.wp3())
            .field("sp3", &self.sp3())
            .field("tp2", &self.tp2())
            .field("wp2", &self.wp2())
            .field("sp2", &self.sp2())
            .field("tp1", &self.tp1())
            .field("wp1", &self.wp1())
            .field("sp1", &self.sp1())
            .field("tp0", &self.tp0())
            .field("wp0", &self.wp0())
            .field("sp0", &self.sp0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pacrm {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pacrm {{ tp7: {=bool:?}, wp7: {=bool:?}, sp7: {=bool:?}, tp6: {=bool:?}, wp6: {=bool:?}, sp6: {=bool:?}, tp5: {=bool:?}, wp5: {=bool:?}, sp5: {=bool:?}, tp4: {=bool:?}, wp4: {=bool:?}, sp4: {=bool:?}, tp3: {=bool:?}, wp3: {=bool:?}, sp3: {=bool:?}, tp2: {=bool:?}, wp2: {=bool:?}, sp2: {=bool:?}, tp1: {=bool:?}, wp1: {=bool:?}, sp1: {=bool:?}, tp0: {=bool:?}, wp0: {=bool:?}, sp0: {=bool:?} }}",
            self.tp7(),
            self.wp7(),
            self.sp7(),
            self.tp6(),
            self.wp6(),
            self.sp6(),
            self.tp5(),
            self.wp5(),
            self.sp5(),
            self.tp4(),
            self.wp4(),
            self.sp4(),
            self.tp3(),
            self.wp3(),
            self.sp3(),
            self.tp2(),
            self.wp2(),
            self.sp2(),
            self.tp1(),
            self.wp1(),
            self.sp1(),
            self.tp0(),
            self.wp0(),
            self.sp0()
        )
    }
}
#[doc = "Peripheral Access Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pacrn(pub u32);
impl Pacrn {
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp7(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp7(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp7(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp6(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp6(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp6(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp5(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp5(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp5(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp4(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp4(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp4(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp3(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp3(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp3(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp2(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp2(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp2(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp1(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp1(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp1(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp0(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp0(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp0(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
}
impl Default for Pacrn {
    #[inline(always)]
    fn default() -> Pacrn {
        Pacrn(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Pacrn {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pacrn")
            .field("tp7", &self.tp7())
            .field("wp7", &self.wp7())
            .field("sp7", &self.sp7())
            .field("tp6", &self.tp6())
            .field("wp6", &self.wp6())
            .field("sp6", &self.sp6())
            .field("tp5", &self.tp5())
            .field("wp5", &self.wp5())
            .field("sp5", &self.sp5())
            .field("tp4", &self.tp4())
            .field("wp4", &self.wp4())
            .field("sp4", &self.sp4())
            .field("tp3", &self.tp3())
            .field("wp3", &self.wp3())
            .field("sp3", &self.sp3())
            .field("tp2", &self.tp2())
            .field("wp2", &self.wp2())
            .field("sp2", &self.sp2())
            .field("tp1", &self.tp1())
            .field("wp1", &self.wp1())
            .field("sp1", &self.sp1())
            .field("tp0", &self.tp0())
            .field("wp0", &self.wp0())
            .field("sp0", &self.sp0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pacrn {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pacrn {{ tp7: {=bool:?}, wp7: {=bool:?}, sp7: {=bool:?}, tp6: {=bool:?}, wp6: {=bool:?}, sp6: {=bool:?}, tp5: {=bool:?}, wp5: {=bool:?}, sp5: {=bool:?}, tp4: {=bool:?}, wp4: {=bool:?}, sp4: {=bool:?}, tp3: {=bool:?}, wp3: {=bool:?}, sp3: {=bool:?}, tp2: {=bool:?}, wp2: {=bool:?}, sp2: {=bool:?}, tp1: {=bool:?}, wp1: {=bool:?}, sp1: {=bool:?}, tp0: {=bool:?}, wp0: {=bool:?}, sp0: {=bool:?} }}",
            self.tp7(),
            self.wp7(),
            self.sp7(),
            self.tp6(),
            self.wp6(),
            self.sp6(),
            self.tp5(),
            self.wp5(),
            self.sp5(),
            self.tp4(),
            self.wp4(),
            self.sp4(),
            self.tp3(),
            self.wp3(),
            self.sp3(),
            self.tp2(),
            self.wp2(),
            self.sp2(),
            self.tp1(),
            self.wp1(),
            self.sp1(),
            self.tp0(),
            self.wp0(),
            self.sp0()
        )
    }
}
#[doc = "Peripheral Access Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pacro(pub u32);
impl Pacro {
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp7(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp7(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp7(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp6(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp6(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp6(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp5(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp5(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp5(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp4(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp4(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp4(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp3(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp3(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp3(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp2(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp2(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp2(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp1(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp1(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp1(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp0(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp0(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp0(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
}
impl Default for Pacro {
    #[inline(always)]
    fn default() -> Pacro {
        Pacro(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Pacro {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pacro")
            .field("tp7", &self.tp7())
            .field("wp7", &self.wp7())
            .field("sp7", &self.sp7())
            .field("tp6", &self.tp6())
            .field("wp6", &self.wp6())
            .field("sp6", &self.sp6())
            .field("tp5", &self.tp5())
            .field("wp5", &self.wp5())
            .field("sp5", &self.sp5())
            .field("tp4", &self.tp4())
            .field("wp4", &self.wp4())
            .field("sp4", &self.sp4())
            .field("tp3", &self.tp3())
            .field("wp3", &self.wp3())
            .field("sp3", &self.sp3())
            .field("tp2", &self.tp2())
            .field("wp2", &self.wp2())
            .field("sp2", &self.sp2())
            .field("tp1", &self.tp1())
            .field("wp1", &self.wp1())
            .field("sp1", &self.sp1())
            .field("tp0", &self.tp0())
            .field("wp0", &self.wp0())
            .field("sp0", &self.sp0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pacro {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pacro {{ tp7: {=bool:?}, wp7: {=bool:?}, sp7: {=bool:?}, tp6: {=bool:?}, wp6: {=bool:?}, sp6: {=bool:?}, tp5: {=bool:?}, wp5: {=bool:?}, sp5: {=bool:?}, tp4: {=bool:?}, wp4: {=bool:?}, sp4: {=bool:?}, tp3: {=bool:?}, wp3: {=bool:?}, sp3: {=bool:?}, tp2: {=bool:?}, wp2: {=bool:?}, sp2: {=bool:?}, tp1: {=bool:?}, wp1: {=bool:?}, sp1: {=bool:?}, tp0: {=bool:?}, wp0: {=bool:?}, sp0: {=bool:?} }}",
            self.tp7(),
            self.wp7(),
            self.sp7(),
            self.tp6(),
            self.wp6(),
            self.sp6(),
            self.tp5(),
            self.wp5(),
            self.sp5(),
            self.tp4(),
            self.wp4(),
            self.sp4(),
            self.tp3(),
            self.wp3(),
            self.sp3(),
            self.tp2(),
            self.wp2(),
            self.sp2(),
            self.tp1(),
            self.wp1(),
            self.sp1(),
            self.tp0(),
            self.wp0(),
            self.sp0()
        )
    }
}
#[doc = "Peripheral Access Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pacrp(pub u32);
impl Pacrp {
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp7(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp7(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp7(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp6(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp6(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp6(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp5(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp5(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp5(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp4(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp4(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp4(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp3(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp3(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp3(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp2(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp2(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp2(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp1(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp1(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp1(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "Trusted Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn tp0(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "Trusted Protect."]
    #[inline(always)]
    pub const fn set_tp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
    #[doc = "Write Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn wp0(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Write Protect."]
    #[inline(always)]
    pub const fn set_wp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Supervisor Protect."]
    #[must_use]
    #[inline(always)]
    pub const fn sp0(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Supervisor Protect."]
    #[inline(always)]
    pub const fn set_sp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
}
impl Default for Pacrp {
    #[inline(always)]
    fn default() -> Pacrp {
        Pacrp(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Pacrp {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pacrp")
            .field("tp7", &self.tp7())
            .field("wp7", &self.wp7())
            .field("sp7", &self.sp7())
            .field("tp6", &self.tp6())
            .field("wp6", &self.wp6())
            .field("sp6", &self.sp6())
            .field("tp5", &self.tp5())
            .field("wp5", &self.wp5())
            .field("sp5", &self.sp5())
            .field("tp4", &self.tp4())
            .field("wp4", &self.wp4())
            .field("sp4", &self.sp4())
            .field("tp3", &self.tp3())
            .field("wp3", &self.wp3())
            .field("sp3", &self.sp3())
            .field("tp2", &self.tp2())
            .field("wp2", &self.wp2())
            .field("sp2", &self.sp2())
            .field("tp1", &self.tp1())
            .field("wp1", &self.wp1())
            .field("sp1", &self.sp1())
            .field("tp0", &self.tp0())
            .field("wp0", &self.wp0())
            .field("sp0", &self.sp0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pacrp {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pacrp {{ tp7: {=bool:?}, wp7: {=bool:?}, sp7: {=bool:?}, tp6: {=bool:?}, wp6: {=bool:?}, sp6: {=bool:?}, tp5: {=bool:?}, wp5: {=bool:?}, sp5: {=bool:?}, tp4: {=bool:?}, wp4: {=bool:?}, sp4: {=bool:?}, tp3: {=bool:?}, wp3: {=bool:?}, sp3: {=bool:?}, tp2: {=bool:?}, wp2: {=bool:?}, sp2: {=bool:?}, tp1: {=bool:?}, wp1: {=bool:?}, sp1: {=bool:?}, tp0: {=bool:?}, wp0: {=bool:?}, sp0: {=bool:?} }}",
            self.tp7(),
            self.wp7(),
            self.sp7(),
            self.tp6(),
            self.wp6(),
            self.sp6(),
            self.tp5(),
            self.wp5(),
            self.sp5(),
            self.tp4(),
            self.wp4(),
            self.sp4(),
            self.tp3(),
            self.wp3(),
            self.sp3(),
            self.tp2(),
            self.wp2(),
            self.sp2(),
            self.tp1(),
            self.wp1(),
            self.sp1(),
            self.tp0(),
            self.wp0(),
            self.sp0()
        )
    }
}
