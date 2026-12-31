use super::*;

#[test]
fn tempo_meta_events_and_wall_clock_seconds_are_exact() {
    let track = [
        0x00, 0xff, 0x51, 0x03, 0x07, 0xa1, 0x20, // 500000 us at tick 0
        0x00, 0x90, 0x3c, 0x40, 0x83, 0x60, 0x80, 0x3c, 0x00, // 480 ticks
        0x00, 0xff, 0x51, 0x03, 0x03, 0xd0, 0x90, // 250000 us at tick 480
        0x00, 0x90, 0x3e, 0x40, 0x83, 0x60, 0x80, 0x3e, 0x00, // 480 more ticks
        0x00, 0xff, 0x2f, 0x00,
    ];
    let midi = parse_midi(&smf(480, &track)).unwrap();
    assert_eq!(
        midi.tempos,
        vec![
            MidiTempo {
                tick: 0,
                microseconds_per_quarter: 500_000,
            },
            MidiTempo {
                tick: 480,
                microseconds_per_quarter: 250_000,
            },
        ]
    );
    let report = analyze_performance(&midi);
    assert_eq!(report.notes.len(), 2);
    assert_eq!(report.notes[0].pitch, 60);
    assert_eq!(
        report.notes[0].start,
        Some(QuarterTime::new(0, 480).unwrap())
    );
    assert_eq!(
        report.notes[0].duration,
        Some(QuarterTime::new(480, 480).unwrap())
    );
    assert_eq!(report.notes[1].pitch, 62);
    assert_eq!(
        report.notes[1].start,
        Some(QuarterTime::new(480, 480).unwrap())
    );
}

#[test]
fn independent_programs_on_one_channel_retain_identity_even_with_a_shared_sample() {
    let track = [
        0, 0xc0, 32, 0, 0x90, 36, 82, 96, 0x80, 36, 0, 0, 0xff, 0x2f, 0,
    ];
    let mut midi = parse_midi(&smf(96, &track)).unwrap();
    let mut reed = midi.tracks[0].clone();
    reed.track = 1;
    reed.programs[0].program = 65;
    reed.notes[0].velocity = 50;
    midi.tracks.push(reed);
    midi.format = 1;
    let index = build_index(r"\score { << \new Staff { c,4 } \new Staff { c,4 } >> }");
    let layout = build_layout(&index, &[]).unwrap();
    let result = build_playback(&index, &layout, &midi, ContentHash::of(b"ensemble")).unwrap();
    assert_eq!(result.parts.len(), 2);
    assert_eq!(result.notes.len(), 2);
    for (program, velocity) in [(32, 82), (65, 50)] {
        let part = result
            .parts
            .iter()
            .find(|p| p.midi_program == Some(program))
            .unwrap();
        assert_eq!(part.name, ossia_types::gm_program_name(program).unwrap());
        assert_eq!(part.instrument, SampleInstrument::Piano);
        let note = result.notes.iter().find(|n| n.part_id == part.id).unwrap();
        assert_eq!(note.velocity, Some(velocity));
        assert!(note.unpitched.is_none());
    }
}

#[test]
fn unfamiliar_percussion_keeps_the_key_and_does_not_block_a_tonal_part() {
    let track = [
        0, 0x90, 81, 82, 0, 0x99, 81, 90, 96, 0x80, 81, 0, 0, 0xff, 0x2f, 0,
    ];
    let midi = parse_midi(&smf(96, &track)).unwrap();
    let index = build_index(r"\score { \new Staff { a''4 } }");
    let layout = build_layout(&index, &[]).unwrap();
    let result = build_playback(&index, &layout, &midi, ContentHash::of(b"unknown")).unwrap();
    assert_eq!(result.notes.len(), 2);
    let sound = result
        .notes
        .iter()
        .find_map(|n| n.unpitched.as_ref())
        .unwrap();
    assert_eq!(sound.id, "gm-81");
    assert_eq!(midi.tracks[0].notes[1].duration, None);
}

#[test]
fn playback_follows_intra_tick_program_order_even_when_pitches_sort_differently() {
    let track = [
        0, 0xc0, 40, 0, 0x90, 67, 80, 0, 0xc0, 24, 0, 0x90, 60, 80, 96, 0x80, 60, 0, 0, 0x80, 67,
        0, 0, 0xff, 0x2f, 0,
    ];
    let midi = parse_midi(&smf(96, &track)).unwrap();
    let index = build_index(r"\score { \new Staff { <c' g'>4 } }");
    let layout = build_layout(&index, &[]).unwrap();
    let playback = build_playback(&index, &layout, &midi, ContentHash::of(b"changes")).unwrap();
    assert_eq!(playback.parts[0].midi_program, Some(40));
    let banks: Vec<_> = playback
        .notes
        .iter()
        .map(|n| (n.pitch, n.instrument))
        .collect();
    assert_eq!(
        banks,
        [
            (60, SampleInstrument::Guitar),
            (67, SampleInstrument::Violin)
        ]
    );
}
