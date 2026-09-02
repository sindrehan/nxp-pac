#[path = "../../nxp-pac/build/chips.rs"]
mod chips;
pub mod commands;
#[path = "../../nxp-pac/build/inventory.rs"]
mod inventory;
pub mod metadata;
#[path = "../../nxp-pac/build/engine/mod.rs"]
pub mod metapac;
#[path = "../../nxp-pac/build/models.rs"]
mod models;
pub mod pac;
pub mod util;

pub struct ChipDescription {
    /// The name of the chip to generate.
    chip: &'static str,

    /// Metadata file for this chip.
    metadata: Option<&'static str>,

    /// Cores to generate. If the chip has a single core, then this is the same as the
    /// [`name`](Feature::name) of the chip.
    cores: &'static [&'static str],

    /// When true, the source of the chip won't be the SVD anymore, but the manually curated peripherals
    metapac: bool,

    /// Where the SVD file(s) for this chip come from.
    svd_source: SvdSource,
}

/// Location of the SVD files of a chip.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SvdSource {
    /// `data/mcux-soc-svd/<chip>/<core>.xml` (the NXP `mcux-soc-svd` submodule).
    McuxSocSvd,
    /// `data/svd/<chip>/<core>.xml`, for chips whose SVD is not published in `mcux-soc-svd`.
    Local,
}

impl ChipDescription {
    /// Directory containing the SVD file(s) for this chip, relative to the workspace root.
    pub fn svd_dir(&self, workspace_root: &std::path::Path) -> std::path::PathBuf {
        let data = workspace_root.join("data");
        match self.svd_source {
            SvdSource::McuxSocSvd => data.join("mcux-soc-svd").join(self.chip),
            SvdSource::Local => data.join("svd").join(self.chip),
        }
    }
}

/// Parts (and cores) to generate.
#[rustfmt::skip]
pub const CHIPS: &[ChipDescription] = &[
    ChipDescription { chip: "MIMXRT1011", metadata: Some("MIMXRT1011"), cores: &["MIMXRT1011"], metapac: false, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MIMXRT1062", metadata: Some("MIMXRT106x"), cores: &["MIMXRT1062"], metapac: false, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MIMXRT1064", metadata: Some("MIMXRT106x"), cores: &["MIMXRT1064"], metapac: false, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MIMXRT685S", metadata: None, cores: &["MIMXRT685S_cm33"], metapac: false, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "LPC55S16", metadata: Some("LPC55S16"), cores: &["LPC55S16"], metapac: false, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "LPC55S69", metadata: Some("LPC55S6x"), cores: &["LPC55S69_cm33_core0", "LPC55S69_cm33_core1"], metapac: false, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXN947", metadata: None, cores: &["MCXN947_cm33_core0", "MCXN947_cm33_core1"], metapac: false, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA132", metadata: Some("MCXA132"), cores: &["MCXA132"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA133", metadata: Some("MCXA133"), cores: &["MCXA133"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA142", metadata: Some("MCXA142"), cores: &["MCXA142"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA143", metadata: Some("MCXA143"), cores: &["MCXA143"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA144", metadata: Some("MCXA144"), cores: &["MCXA144"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA145", metadata: Some("MCXA145"), cores: &["MCXA145"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA146", metadata: Some("MCXA146"), cores: &["MCXA146"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA152", metadata: Some("MCXA152"), cores: &["MCXA152"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA153", metadata: Some("MCXA153"), cores: &["MCXA153"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA154", metadata: Some("MCXA154"), cores: &["MCXA154"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA155", metadata: Some("MCXA155"), cores: &["MCXA155"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA156", metadata: Some("MCXA156"), cores: &["MCXA156"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA173", metadata: Some("MCXA173"), cores: &["MCXA173"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA174", metadata: Some("MCXA174"), cores: &["MCXA174"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA175", metadata: Some("MCXA175"), cores: &["MCXA175"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA176", metadata: Some("MCXA176"), cores: &["MCXA176"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA185", metadata: Some("MCXA185"), cores: &["MCXA185"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA186", metadata: Some("MCXA186"), cores: &["MCXA186"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA255", metadata: Some("MCXA255"), cores: &["MCXA255"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA256", metadata: Some("MCXA256"), cores: &["MCXA256"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA265", metadata: Some("MCXA265"), cores: &["MCXA265"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA266", metadata: Some("MCXA266"), cores: &["MCXA266"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA276", metadata: Some("MCXA266"), cores: &["MCXA276"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA286", metadata: Some("MCXA286"), cores: &["MCXA286"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA287", metadata: Some("MCXA287"), cores: &["MCXA287"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA343", metadata: Some("MCXA343"), cores: &["MCXA343"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA344", metadata: Some("MCXA344"), cores: &["MCXA344"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA345", metadata: Some("MCXA345"), cores: &["MCXA345"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA346", metadata: Some("MCXA346"), cores: &["MCXA346"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA355", metadata: Some("MCXA355"), cores: &["MCXA355"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA356", metadata: Some("MCXA356"), cores: &["MCXA356"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA365", metadata: Some("MCXA365"), cores: &["MCXA365"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA366", metadata: Some("MCXA366"), cores: &["MCXA366"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA456", metadata: Some("MCXA456"), cores: &["MCXA456"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA457", metadata: Some("MCXA457"), cores: &["MCXA457"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA536", metadata: Some("MCXA536"), cores: &["MCXA536"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA537", metadata: Some("MCXA537"), cores: &["MCXA537"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA556", metadata: Some("MCXA556"), cores: &["MCXA556"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA557", metadata: Some("MCXA557"), cores: &["MCXA557"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA566", metadata: Some("MCXA566"), cores: &["MCXA566"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA567", metadata: Some("MCXA567"), cores: &["MCXA567"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    ChipDescription { chip: "MCXA577", metadata: Some("MCXA577"), cores: &["MCXA577"], metapac: true, svd_source: SvdSource::McuxSocSvd },
    // Kinetis L. Not present in mcux-soc-svd, the SVD comes from the MCUXpresso SDK (devices/MKL82Z7/MKL82Z7.xml).
    ChipDescription { chip: "MKL82Z7", metadata: Some("MKL82Z7"), cores: &["MKL82Z7"], metapac: false, svd_source: SvdSource::Local },
];
