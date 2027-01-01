//! Journey 2026-12-23 m4: every sign the program draws is in the fonts it
//! carries; the clear-row sign was drawn as an empty square.

use std::collections::BTreeMap;
use std::path::Path;

fn signs(dir: &Path, out: &mut BTreeMap<char, String>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            signs(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            for (n, line) in std::fs::read_to_string(&p).unwrap().lines().enumerate() {
                let code = line.split("//").next().unwrap_or("");
                for c in code.chars().filter(|c| !c.is_ascii()) {
                    out.entry(c).or_insert_with(|| format!("{}:{}", p.display(), n + 1));
                }
            }
        }
    }
}

#[test]
fn m4_every_sign_is_in_the_fonts() {
    let mut used = BTreeMap::new();
    signs(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut used);
    assert!(used.len() > 5, "the scan reads the source: {used:?}");
    let ctx = egui::Context::default();
    mnemonic_gui::app_window::install_signs(&ctx);
    let _ = ctx.run(Default::default(), |_| {});
    let font = egui::FontId::proportional(14.0);
    let missing: Vec<_> =
        used.iter().filter(|(c, _)| !ctx.fonts(|f| f.has_glyph(&font, **c))).collect();
    assert!(missing.is_empty(), "drawn as an empty square: {missing:?}");
    let start = include_str!("../../src/app_window.rs");
    // A call, not a comment that names it.
    assert!(
        start.lines().any(|l| l.trim_start().starts_with("install_signs(&cc.egui_ctx)")),
        "the program asks for them"
    );
}
