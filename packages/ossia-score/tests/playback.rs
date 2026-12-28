use ossia_score::*;
use ossia_types::{ContentHash, QuarterTime, SelectionTarget};

#[path = "playback/alignment.rs"]
mod alignment;
#[path = "playback/audition.rs"]
mod audition;
#[path = "playback/midi.rs"]
mod midi;
#[path = "playback/pitches.rs"]
mod pitches;
#[path = "playback/playhead.rs"]
mod playhead;
#[path = "playback/visits.rs"]
mod visits;

fn smf(ppqn: u16, track: &[u8]) -> Vec<u8> {
    let mut file = b"MThd\0\0\0\x06\0\0\0\x01".to_vec();
    file.extend(ppqn.to_be_bytes());
    file.extend(b"MTrk");
    file.extend((track.len() as u32).to_be_bytes());
    file.extend(track);
    file
}

fn two_bar_playback(source: &str, order: &[usize]) -> ossia_types::ScorePlayback {
    two_bar_fixture(source, order, |_| {})
}

fn two_bar_fixture(
    source: &str,
    order: &[usize],
    setup: impl FnOnce(&mut MidiFile),
) -> ossia_types::ScorePlayback {
    let notes = [
        ("c1", 20.0, "c'4", 60),
        ("d1", 30.0, "d'4", 62),
        ("e1", 40.0, "e'4", 64),
        ("f1", 45.0, "f'4", 65),
        ("g1", 60.0, "g'4", 67),
        ("a1", 70.0, "a'4", 69),
        ("b1", 80.0, "b'4", 71),
        ("c2", 85.0, "c''4", 72),
    ];
    let heads = notes
        .iter()
        .enumerate()
        .map(|(beat, (id, x, token, pitch))| {
            let start = source.find(token).unwrap();
            format!(
                r#"<g data-ossia-kind="NoteHead" data-ossia-id="{id}" data-ossia-note="{pitch},{beat},4,0,1" data-ossia-timing="{beat},4,1,4" data-ossia-ornament="-2,2" data-ossia-staff="0"
                     data-ossia-bounds="{x} 21 {} 23"
                     data-ossia-source="{start}:{}"/>"#,
                x + 2.,
                start + token.len()
            )
        })
        .collect::<String>();
    let scripts = if source.contains(r"\mordent") {
        r#"<g data-ossia-kind="Script" data-ossia-id="m" data-ossia-owners="c1"
              data-ossia-ornament="mordent" data-ossia-bounds="20 16 22 18"/>
           <g data-ossia-kind="Script" data-ossia-id="f" data-ossia-owners="f1"
              data-ossia-ornament="fermata" data-ossia-bounds="45 16 47 18"/>"#
    } else {
        ""
    };
    let svg = format!(
        r#"<svg viewBox="0 0 100 60">
          <g><line x1="10" x2="90" y1="20" y2="20"/><line x1="10" x2="90" y1="21" y2="21"/>
          <line x1="10" x2="90" y1="22" y2="22"/><line x1="10" x2="90" y1="23" y2="23"/>
          <line x1="10" x2="90" y1="24" y2="24"/></g>
          {heads}{scripts}
          <g data-ossia-kind="BarLine" data-ossia-bounds="9.8 20 10 24"/>
          <g data-ossia-kind="BarLine" data-ossia-bounds="49.8 20 50 24"/>
          <g data-ossia-kind="BarLine" data-ossia-bounds="89.8 20 90 24"/>
        </svg>"#
    );
    let mut track = vec![
        0x00, 0xff, 0x58, 0x04, 0x04, 0x02, 0x18, 0x08, // 4/4
        0x00, 0xff, 0x51, 0x03, 0x07, 0xa1, 0x20, // 500000 us
    ];
    for (_, _, _, pitch) in order
        .iter()
        .flat_map(|bar| notes[bar * 4..bar * 4 + 4].iter().copied())
    {
        track.extend([0x00, 0x90, pitch, 0x40, 0x83, 0x60, 0x80, pitch, 0x00]);
    }
    track.extend([0x00, 0xff, 0x2f, 0x00]);
    let mut midi = parse_midi(&smf(480, &track)).unwrap();
    setup(&mut midi);
    let index = build_index(source);
    let layout = build_layout(&index, &[SvgPage { page: 1, svg: &svg }]).unwrap();
    let playback =
        build_playback(&index, &layout, &midi, ContentHash::of(b"implicit-final")).unwrap();
    assert_eq!(layout.columns.len(), 2);
    playback
}
