use tenchu_assets::{Result, disc::Disc};

pub(super) fn disc(variable: &str) -> Result<Disc<crate::tests::Source>> {
    let path = std::path::PathBuf::from(
        std::env::var_os(variable).ok_or_else(|| format!("Set {variable}"))?,
    );
    if path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("cue"))
    {
        let cue = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
        let track = tenchu_assets::cue::data_track(&cue)?;
        Disc::open(
            crate::tests::Source::open(path.parent().unwrap().join(track.file))?,
            track.format,
            track.start_sector,
        )
    } else {
        Disc::detect(crate::tests::Source::open(path)?)
    }
}
