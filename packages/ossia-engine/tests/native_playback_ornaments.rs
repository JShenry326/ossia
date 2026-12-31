use ossia_engine::*;
use ossia_score::{
    MidiFile, ScoreLayout, SvgPage, build_index, build_layout, build_playback, parse_midi,
};
use ossia_types::ScorePlayback;
use std::{fs, path::PathBuf};

#[path = "native_playback_ornaments/balance.rs"]
mod balance;
#[path = "native_playback_ornaments/dynamics.rs"]
mod dynamics;
#[path = "native_playback_ornaments/folded_repeats.rs"]
mod folded_repeats;
#[path = "native_playback_ornaments/graces.rs"]
mod graces;
#[path = "native_playback_ornaments/lead_in.rs"]
mod lead_in;
#[path = "native_playback_ornaments/mixed_spacers.rs"]
mod mixed_spacers;
#[path = "native_playback_ornaments/ornaments.rs"]
mod ornaments;
#[path = "native_playback_ornaments/pace.rs"]
mod pace;
#[path = "native_playback_ornaments/repeats.rs"]
mod repeats;
#[path = "native_playback_ornaments/sustain_and_fermata.rs"]
mod sustain_and_fermata;
#[path = "native_playback_ornaments/tremolo.rs"]
mod tremolo;

fn compile_playback(source: &str) -> (ScoreLayout, MidiFile, ScorePlayback, ScorePlayback) {
    let (layout, bytes, playback) = compile_with_midi(source);
    let midi = parse_midi(&bytes).unwrap();
    let index = build_index(source);
    let mut plain = layout.clone();
    for object in plain.pages.iter_mut().flat_map(|page| &mut page.objects) {
        object.ornament = None;
    }
    let baseline = build_playback(&index, &plain, &midi, index.source_hash.clone()).unwrap();
    (layout, midi, playback, baseline)
}

fn compile_with_midi(source: &str) -> (ScoreLayout, Vec<u8>, ScorePlayback) {
    let root = PathBuf::from(std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").unwrap());
    let work = tempfile::tempdir().unwrap();
    let context = RunContext::default();
    let engine = Engine::verify(&root, &work.path().join("scratch"), &context).unwrap();
    let assets = work.path().join("assets");
    let snapshot = SourceSnapshot::new(DocumentId::new(), source.as_bytes().to_vec()).unwrap();
    let render = engine
        .compile(
            &snapshot,
            &CompileOptions {
                formats: vec![RenderFormat::Svg, RenderFormat::Midi],
                point_and_click: true,
            },
            &assets,
            &context,
        )
        .unwrap();
    assert!(
        render.format_errors.is_empty(),
        "{:?}",
        render.format_errors
    );
    let svgs = render
        .pages
        .iter()
        .map(|page| {
            (
                page.page,
                fs::read_to_string(assets.join(&page.artifact.path)).unwrap(),
            )
        })
        .collect::<Vec<_>>();
    let pages = svgs
        .iter()
        .map(|(page, svg)| SvgPage { page: *page, svg })
        .collect::<Vec<_>>();
    let bytes = fs::read(assets.join(render.midi.unwrap().path)).unwrap();
    let midi = parse_midi(&bytes).unwrap();
    let index = build_index(source);
    let layout = build_layout(&index, &pages).unwrap();
    let playback = build_playback(&index, &layout, &midi, snapshot.source_hash().clone()).unwrap();
    (layout, bytes, playback)
}
