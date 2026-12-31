use super::*;

#[test]
fn unmatched_slur_stop_does_not_create_a_fake_slur() {
    let xml =
        include_str!("../../../../tests/fixtures/musicxml-conversion/unmarked-tuplet.musicxml");
    let marked = xml.replacen(
        "<notations/>",
        "<notations><slur type=\"stop\" number=\"1\"/></notations>",
        1,
    );
    let plain = ossia_musicxml2ly::convert(xml, Default::default()).unwrap();
    let with_stop = ossia_musicxml2ly::convert(&marked, Default::default()).unwrap();
    assert_eq!(plain, with_stop);
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_ossia_converter_cross_staff_slurs_preserve_playback_and_location() {
    let xml = include_str!("../../../../tests/fixtures/musicxml-cross-staff-slurs.musicxml");
    assert_cross_voice_slurs(xml);

    // The last slur ends on the second pitch of the chord, rather than its first.
    let chord_endpoint = xml.replace(
        "<step>G</step><octave>4</octave></pitch><duration>1</duration><voice>1</voice><type>eighth</type><staff>1</staff><notations><slur type=\"stop\" number=\"3\"/></notations></note>\n      <note><chord/><pitch><step>B</step><octave>4</octave></pitch><duration>1</duration><voice>1</voice><type>eighth</type><staff>1</staff></note>",
        "<step>G</step><octave>4</octave></pitch><duration>1</duration><voice>1</voice><type>eighth</type><staff>1</staff></note>\n      <note><chord/><pitch><step>B</step><octave>4</octave></pitch><duration>1</duration><voice>1</voice><type>eighth</type><staff>1</staff><notations><slur type=\"stop\" number=\"3\"/></notations></note>",
    );
    assert_ne!(chord_endpoint, xml);
    let source = ossia_musicxml2ly::convert(&chord_endpoint, Default::default()).unwrap();
    assert!(source.lines().any(|line| line.contains("Note_performer")
        && line.contains("b'1*")
        && line.contains("\\=3 )")));
    assert_cross_voice_slurs(&chord_endpoint);

    // The same voice can also move to the other staff.
    let same_voice = xml.replace("<voice>2</voice>", "<voice>1</voice>");
    assert_cross_voice_slurs(&same_voice);
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_ossia_converter_same_staff_cross_voice_slurs_preserve_playback_and_location() {
    let xml = include_str!("../../../../tests/fixtures/musicxml-cross-staff-slurs.musicxml")
        .replace("<staves>2</staves>", "<staves>1</staves>")
        .replace("<clef number=\"2\"><sign>F</sign><line>4</line></clef>", "")
        .replace("<staff>2</staff>", "<staff>1</staff>");
    assert_cross_voice_slurs(&xml);
}

#[test]
#[ignore = "requires OSSIA_TEST_LILYPOND_ROOT with the locked LilyPond distribution"]
fn native_ossia_converter_grace_cross_voice_slurs_preserve_playback_and_location() {
    let xml =
        include_str!("../../../ossia-musicxml2ly/tests/fixtures/cross-voice-grace-slurs.musicxml");
    assert_cross_voice_slurs_with_expectations(xml, 1, None, 2);
    let same_staff = xml
        .replace("<staves>2</staves>", "<staves>1</staves>")
        .replace("<clef number=\"2\"><sign>F</sign><line>4</line></clef>", "")
        .replace("<staff>2</staff>", "<staff>1</staff>");
    assert_cross_voice_slurs_with_expectations(&same_staff, 1, None, 2);
    let same_voice = xml.replace("<voice>2</voice>", "<voice>1</voice>");
    assert_cross_voice_slurs_with_expectations(&same_voice, 1, None, 2);
    let unslashed = xml.replace("<grace slash=\"yes\"/>", "<grace slash=\"no\"/>");
    assert_cross_voice_slurs_with_expectations(&unslashed, 1, None, 2);

    // A grace-note start and its principal-note end can share a main beat.
    let same_beat = xml.replace(
        "<step>G</step><octave>3</octave></pitch><duration>2</duration><voice>2</voice><type>quarter</type><staff>2</staff></note>",
        "<step>G</step><octave>3</octave></pitch><duration>2</duration><voice>2</voice><type>quarter</type><staff>2</staff><notations><slur type=\"stop\" number=\"1\"/></notations></note>",
    ).replace(
        "<step>A</step><octave>3</octave></pitch><duration>2</duration><voice>2</voice><type>quarter</type><staff>2</staff><notations><slur type=\"stop\" number=\"1\"/></notations></note>",
        "<step>A</step><octave>3</octave></pitch><duration>2</duration><voice>2</voice><type>quarter</type><staff>2</staff></note>",
    );
    assert_ne!(same_beat, xml);
    assert_cross_voice_slurs_with_expectations(&same_beat, 1, None, 2);

    // Both ends may be grace notes on different beats.
    let both_grace = xml
        .replace(
            "<slur type=\"start\" number=\"1\"/>",
            "<slur type=\"start\" number=\"1\"/><slur type=\"start\" number=\"2\"/>",
        )
        .replace(
            "<staff>1</staff><notations><slur type=\"start\" number=\"2\"/></notations></note>",
            "<staff>1</staff></note>",
        );
    assert_ne!(both_grace, xml);
    assert_cross_voice_slurs_with_expectations(&both_grace, 1, None, 2);

    // Preserve the position of an endpoint within a run of grace notes.
    let multi_grace = xml.replace(
        "<note><grace slash=\"yes\"/><pitch><step>D</step>",
        "<note><grace slash=\"yes\"/><pitch><step>F</step><octave>4</octave></pitch><voice>1</voice><type>16th</type><staff>1</staff></note>\n      <note><grace slash=\"yes\"/><pitch><step>D</step>",
    ).replace(
        "<note><pitch><step>C</step><octave>4</octave></pitch><duration>2</duration><voice>1</voice>",
        "<note><grace slash=\"yes\"/><pitch><step>G</step><octave>4</octave></pitch><voice>1</voice><type>16th</type><staff>1</staff></note>\n      <note><pitch><step>C</step><octave>4</octave></pitch><duration>2</duration><voice>1</voice>",
    ).replace(
        "<note><grace slash=\"yes\"/><pitch><step>B</step>",
        "<note><grace slash=\"yes\"/><pitch><step>A</step><octave>3</octave></pitch><voice>2</voice><type>16th</type><staff>2</staff></note>\n      <note><grace slash=\"yes\"/><pitch><step>B</step>",
    );
    assert_ne!(multi_grace, xml);
    let source = ossia_musicxml2ly::convert(&multi_grace, Default::default()).unwrap();
    assert!(source.lines().any(
        |line| line.contains("Note_performer") && line.contains("\\grace { s16 d'8\\=1 ( s16")
    ));
    assert!(
        source
            .lines()
            .any(|line| line.contains("Note_performer") && line.contains("\\grace { s16 b8\\=2 )"))
    );
    assert_cross_voice_slurs_with_expectations(&multi_grace, 1, None, 2);

    // Two grace endpoints may share a main beat but occupy different grace moments.
    let same_beat_graces = xml.replace(
        "<note><grace slash=\"yes\"/><pitch><step>D</step>",
        "<note><grace slash=\"yes\"/><pitch><step>F</step><octave>4</octave></pitch><voice>1</voice><type>16th</type><staff>1</staff><notations><slur type=\"start\" number=\"2\"/></notations></note>\n      <note><grace slash=\"yes\"/><pitch><step>D</step>",
    ).replace(
        "<staff>1</staff><notations><slur type=\"start\" number=\"2\"/></notations></note>\n      <note><pitch><step>F</step>",
        "<staff>1</staff></note>\n      <note><pitch><step>F</step>",
    ).replace(
        "<note><grace slash=\"yes\"/><pitch><step>B</step><octave>3</octave></pitch><voice>2</voice><type>eighth</type><staff>2</staff><notations><slur type=\"stop\" number=\"2\"/></notations></note>",
        "",
    ).replace(
        "<note><pitch><step>G</step><octave>3</octave>",
        "<note><grace slash=\"yes\"/><pitch><step>B</step><octave>3</octave></pitch><voice>2</voice><type>eighth</type><staff>2</staff><notations><slur type=\"stop\" number=\"2\"/></notations></note>\n      <note><pitch><step>G</step><octave>3</octave>",
    );
    assert_ne!(same_beat_graces, xml);
    assert_cross_voice_slurs_with_expectations(&same_beat_graces, 1, None, 2);

    // MusicXML can list the lower voice before the upper voice.
    let voices_start = same_beat_graces.find("      <note>").unwrap();
    let backup = same_beat_graces
        .find("      <backup><duration>8</duration></backup>")
        .unwrap();
    let voices_end = same_beat_graces.find("    </measure>").unwrap();
    let before = &same_beat_graces[..voices_start];
    let upper = &same_beat_graces[voices_start..backup];
    let lower_start = backup + "      <backup><duration>8</duration></backup>".len();
    let lower = &same_beat_graces[lower_start..voices_end];
    let after = &same_beat_graces[voices_end..];
    let reversed =
        format!("{before}{lower}      <backup><duration>8</duration></backup>\n{upper}{after}");
    assert_cross_voice_slurs_with_expectations(&reversed, 1, None, 2);
}

fn assert_cross_voice_slurs(xml: &str) {
    // Both written measures are inside a two-pass repeat.
    assert_cross_voice_slurs_with_expectations(xml, 2, Some(12), 4);
}

fn assert_cross_voice_slurs_with_expectations(
    xml: &str,
    measures: u32,
    notes_per_repeat: Option<usize>,
    expected_slur_pieces: usize,
) {
    let root = PathBuf::from(std::env::var_os("OSSIA_TEST_LILYPOND_ROOT").unwrap());
    let work = tempfile::tempdir().unwrap();
    let context = RunContext::new(Duration::from_secs(180));
    let engine = Engine::verify(&root, &work.path().join("scratch"), &context).unwrap();
    let no_slurs = regex::Regex::new(r#"<slur type="(?:start|stop)" number="[123]"/>"#)
        .unwrap()
        .replace_all(xml, "");
    let mut results = Vec::new();
    let slur_start = regex::Regex::new(r"\\=\d+\s*(\()").unwrap();
    let slur_anchor =
        regex::Regex::new(r#"<a data-ossia-kind="Slur"[^>]*data-ossia-id="([^"]+)"[^>]*>"#)
            .unwrap();
    for (name, input) in [("slurs", xml), ("plain", no_slurs.as_ref())] {
        let source = ossia_musicxml2ly::convert(input, Default::default()).unwrap();
        let index = ossia_score::build_index(&source);
        assert_eq!(index.measure_count(), Ok(measures), "{index:#?}");
        let snapshot = SourceSnapshot::new(DocumentId::new(), source.as_bytes().to_vec()).unwrap();
        let assets = work.path().join(name);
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
        let pages: Vec<_> = render
            .pages
            .iter()
            .map(|page| {
                (
                    page.page,
                    fs::read_to_string(assets.join(&page.artifact.path)).unwrap(),
                )
            })
            .collect();
        if name == "slurs" {
            let mut line_start = 0;
            let mut found = 0;
            for line in source.split_inclusive('\n') {
                if line.contains("Note_performer") {
                    for capture in slur_start.captures_iter(line) {
                        let start = line_start + capture.get(0).unwrap().start();
                        let anchor = regex::Regex::new(&format!(
                            r#"<a data-ossia-kind="Slur"[^>]*data-ossia-source="{}:{}""#,
                            start,
                            start + 1,
                        ))
                        .unwrap();
                        assert!(
                            pages.iter().any(|(_, svg)| anchor.is_match(svg)),
                            "no SVG slur for auxiliary endpoint at byte {start}, anchors: {:?}",
                            pages
                                .iter()
                                .flat_map(|(_, svg)| svg.lines())
                                .filter(|line| line.contains("data-ossia-kind=\"Slur\"")
                                    && !line.contains("data-ossia-hit"))
                                .collect::<Vec<_>>()
                        );
                        found += 1;
                    }
                }
                line_start += line.len();
            }
            assert!(
                found >= expected_slur_pieces.min(2),
                "missing auxiliary slurs"
            );
        }
        let midi = ossia_score::parse_midi(
            &fs::read(assets.join(render.midi.as_ref().unwrap().path.clone())).unwrap(),
        )
        .unwrap();
        let layout = ossia_score::build_layout(
            &index,
            &pages
                .iter()
                .map(|(page, svg)| ossia_score::SvgPage { page: *page, svg })
                .collect::<Vec<_>>(),
        )
        .unwrap();
        let playback =
            ossia_score::build_playback(&index, &layout, &midi, ContentHash::of(source.as_bytes()))
                .unwrap();
        let notes = playback
            .notes
            .iter()
            .map(|note| {
                (
                    note.pitch,
                    note.start_seconds.to_bits(),
                    note.duration_seconds.to_bits(),
                )
            })
            .collect::<Vec<_>>();
        let mut groups = playback
            .groups
            .iter()
            .map(|group| {
                (
                    group.pitches.clone(),
                    group.staff_index,
                    group.start_seconds.map(f64::to_bits),
                    group.duration_seconds.map(f64::to_bits),
                    group.element_ids.len(),
                )
            })
            .collect::<Vec<_>>();
        groups.sort();
        let slur_warnings: Vec<_> = render
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.message.contains("slur"))
            .map(|diagnostic| diagnostic.message.clone())
            .collect();
        let slur_pieces = pages
            .iter()
            .map(|(_, svg)| {
                slur_anchor
                    .captures_iter(svg)
                    .map(|capture| capture[1].to_string())
                    .collect::<std::collections::HashSet<_>>()
                    .len()
            })
            .sum::<usize>();
        results.push((notes, groups, slur_warnings, slur_pieces));
    }
    if let Some(count) = notes_per_repeat {
        let notes = &results[0].0;
        assert_eq!(notes.len(), count * 2);
        let (first, second) = notes.split_at(count);
        assert!(first.iter().map(|n| n.0).eq(second.iter().map(|n| n.0)));
        assert!(f64::from_bits(first.last().unwrap().1) < f64::from_bits(second[0].1));
    }
    assert!(!results[0].0.is_empty());
    assert_eq!(results[0].0, results[1].0, "cross-staff slurs changed MIDI");
    assert_eq!(
        results[0].1, results[1].1,
        "cross-staff slurs changed note locations"
    );
    assert!(results[0].2.is_empty(), "{:?}", results[0].2);
    assert!(
        results[0].3 >= expected_slur_pieces,
        "expected at least {expected_slur_pieces} slur pieces; found {}",
        results[0].3
    );
}
