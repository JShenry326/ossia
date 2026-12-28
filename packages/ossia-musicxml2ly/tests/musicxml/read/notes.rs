use super::*;

#[test]
fn named_verses_keep_elisions_and_independent_syllables() {
    let xml = Xml::parse(
        r#"<note>
        <lyric number="verse"><syllabic>end</syllabic><text>to</text><elision>‿</elision>
        <syllabic>begin</syllabic><text>il</text></lyric>
        <lyric print-object="no"><text>啊</text></lyric></note>"#,
    )
    .unwrap();
    let verses = lyrics_from(xml.find_all("lyric")).unwrap();
    assert_eq!(verses[0].number(), 1);
    assert_eq!(verses[0].identifier(), "verse");
    assert_eq!(verses[0].text(), "to‿il");
    assert_eq!(verses[0].components()[0].syllabic(), Syllabic::End);
    assert_eq!(verses[0].components()[1].syllabic(), Syllabic::Begin);
    assert_eq!(verses[1].number(), 2);
    assert!(verses[1].is_hidden());
    let extension = Xml::parse("<lyric><extend/></lyric>").unwrap();
    assert_eq!(lyric_of(&extension).unwrap(), Lyric::unsung());
}

#[test]
fn accent_direction_and_fingering_substitution_keep_their_distinct_attributes() {
    let accent = Xml::parse(r#"<strong-accent type="down" placement="above"/>"#).unwrap();
    let mark = articulation_of(&accent).unwrap();
    assert_eq!(mark.point_direction(), Some("down"));
    assert_eq!(mark.placement(), Some("above"));
    let xml = Xml::parse(r#"<fingering substitution="yes" alternate="no">3</fingering>"#).unwrap();
    let finger = technical_of(&xml, 4.0).unwrap();
    assert_eq!(finger.finger(), Some(&Finger::Number(3)));
    assert!(finger.substitution());
    assert!(!finger.alternate());
}

#[test]
fn guitar_bend_keeps_fractional_semitones_and_converts_release_ticks() {
    let xml =
        Xml::parse(r#"<bend><bend-alter>1.5</bend-alter><pre-bend/><release offset="3"/><with-bar>dip</with-bar></bend>"#)
            .unwrap();
    let bend = technical_of(&xml, 12.0).unwrap();
    assert_eq!(bend.bend_alter().unwrap().semitones, 1.5);
    assert!(bend.pre_bend());
    assert_eq!(bend.release(), Some(0.25));
    assert_eq!(bend.with_bar(), Some("dip"));
    let plain = Xml::parse("<bend><bend-alter>1</bend-alter></bend>").unwrap();
    assert_eq!(technical_of(&plain, 12.0).unwrap().release(), None);
}

#[test]
fn chord_members_share_marks_but_keep_each_fingering_in_pitch_order() {
    let measure = parse_measure(r#"<measure><attributes><divisions>1</divisions></attributes>
        <note><pitch><step>G</step><octave>4</octave></pitch><duration>1</duration>
        <notations><articulations><staccato/></articulations><technical><fingering>5</fingering></technical>
        <arpeggiate/><fermata type="upright">angled</fermata></notations></note>
        <note><chord/><pitch><step>C</step><octave>4</octave></pitch><duration>1</duration>
        <notations><articulations><staccato/></articulations><technical><fingering>1</fingering></technical>
        <arpeggiate/><fermata type="upright">angled</fermata></notations></note>
    </measure>"#).unwrap();
    let StreamElement::Chord(chord) = &measure.items[0].element else {
        panic!("expected chord")
    };
    assert_eq!(chord.articulations().len(), 3);
    let fingers: Vec<_> = chord
        .articulations()
        .iter()
        .filter_map(Articulation::finger)
        .collect();
    assert_eq!(fingers, [&Finger::Number(1), &Finger::Number(5)]);
    assert!(matches!(
        chord.expressions(),
        [
            Expression::Fermata(_),
            Expression::Arpeggio(ArpeggioType::Normal)
        ]
    ));
}

#[test]
fn unpitched_notes_keep_display_pitch_stem_notehead_color_and_lyrics() {
    let measure = parse_measure(r##"<measure><attributes><divisions>2</divisions></attributes>
        <note dynamics="80"><unpitched><display-step>F</display-step><display-octave>5</display-octave></unpitched>
        <duration>1</duration><voice>2</voice><type>eighth</type><stem>down</stem>
        <notehead filled="no" parentheses="yes" color="#884422">diamond</notehead>
        <lyric number="2" name="drum" justify="center" placement="below" color="#008800">
        <syllabic>single</syllabic><text>tap</text></lyric></note>
    </measure>"##).unwrap();
    let StreamElement::Unpitched(stroke) = &measure.voices[0].items[0].element else {
        panic!("expected percussion")
    };
    let written = stroke.written();
    assert_eq!(written.pitch().name_with_octave(), "F5");
    assert_eq!(written.stem_direction(), StemDirection::Down);
    assert_eq!(written.color(), Some("#884422"));
    assert_eq!(written.lyrics()[0].text(), "tap");
    assert_eq!(written.lyrics()[0].identifier(), "drum");
}

#[test]
fn technical_marks_preserve_string_fret_and_harmonic_pitch_roles() {
    let technical = Xml::parse(
        r#"<technical>
        <string placement="below">4</string><fret>7</fret>
        <harmonic><artificial/><touching-pitch/></harmonic>
        <harmonic><natural/><sounding-pitch/></harmonic>
    </technical>"#,
    )
    .unwrap();
    let marks: Vec<_> = technical
        .children
        .iter()
        .filter_map(|mark| technical_of(mark, 1.0))
        .collect();
    let [string, fret, artificial, natural] = marks.as_slice() else {
        panic!("expected four technical marks");
    };
    assert_eq!(
        (string.kind(), string.number()),
        (ArticulationKind::StringIndication, 4)
    );
    assert_eq!(string.placement(), Some("below"));
    assert_eq!(
        (fret.kind(), fret.number()),
        (ArticulationKind::FretIndication, 7)
    );
    assert_eq!(
        artificial.harmonic_types(),
        (Some("artificial"), Some("touching"))
    );
    assert_eq!(
        natural.harmonic_types(),
        (Some("natural"), Some("sounding"))
    );
}

#[test]
fn organ_pedal_substitution_is_local_to_each_mark() {
    let measure = parse_measure(r#"<measure><attributes><divisions>1</divisions></attributes>
        <note><pitch><step>D</step><octave>3</octave></pitch><duration>1</duration>
        <notations><technical><heel substitution="yes"/><toe substitution="no"/></technical></notations>
        </note></measure>"#).unwrap();
    let StreamElement::Note(note) = &measure.items[0].element else {
        panic!("expected note")
    };
    let [heel, toe] = note.articulations() else {
        panic!("expected heel and toe")
    };
    assert_eq!(heel.kind(), ArticulationKind::OrganHeel);
    assert!(heel.substitution());
    assert_eq!(toe.kind(), ArticulationKind::OrganToe);
    assert!(!toe.substitution());
}

#[test]
fn articulation_and_technical_tags_keep_their_distinct_kinds_and_skip_unknowns() {
    use ArticulationKind::*;
    let notations = Xml::parse("<notations>
        <articulations><staccatissimo/><spiccato/><tenuto/><detached-legato/>
        <scoop/><plop/><doit/><falloff/><breath-mark>comma</breath-mark>
        <caesura/><stress/><unstress/><unknown/><other-articulation>soft</other-articulation></articulations>
        <technical><tap/><fingernails/><handbell>martellato</handbell><unknown/>
        <other-technical>brush</other-technical></technical>
    </notations>").unwrap();
    let articulations = &notations.find("articulations").unwrap().children;
    assert_eq!(
        articulations
            .iter()
            .filter_map(articulation_of)
            .map(|a| a.kind())
            .collect::<Vec<_>>(),
        [
            Staccatissimo,
            Spiccato,
            Tenuto,
            DetachedLegato,
            Scoop,
            Plop,
            Doit,
            Falloff,
            BreathMark,
            Caesura,
            Stress,
            Unstress,
            Articulation,
        ]
    );
    let technical = &notations.find("technical").unwrap().children;
    assert_eq!(
        technical
            .iter()
            .filter_map(|mark| technical_of(mark, 1.0))
            .map(|a| a.kind())
            .collect::<Vec<_>>(),
        [
            FretTap,
            HarpFingerNails,
            HandbellIndication,
            TechnicalIndication
        ]
    );
}

#[test]
fn displayed_rests_use_the_middle_line_of_their_own_staff() {
    let measure = parse_measure(r#"<measure><attributes><divisions>1</divisions><staves>2</staves>
        <clef number="1"><sign>G</sign><line>2</line></clef>
        <clef number="2"><sign>F</sign><line>4</line></clef></attributes>
        <note><rest><display-step>C</display-step><display-octave>4</display-octave></rest>
        <duration>1</duration><notations><fermata/></notations></note>
        <backup><duration>1</duration></backup>
        <note><rest><display-step>C</display-step><display-octave>4</display-octave></rest>
        <duration>1</duration><staff>2</staff><notations><fermata type="inverted">angled</fermata></notations></note>
    </measure>"#).unwrap();
    let rests: Vec<_> = measure
        .items
        .iter()
        .filter_map(|item| match &item.element {
            StreamElement::Rest(rest) => Some(rest),
            _ => None,
        })
        .collect();
    let [treble, bass] = rests.as_slice() else {
        panic!("expected two rests")
    };
    // Middle C is six diatonic steps below B4 and six above D3.
    assert_eq!((treble.step_shift(), bass.step_shift()), (-6, 6));
    assert_eq!(treble.expressions(), [Expression::Fermata(Fermata::new())]);
    let mut angled = Fermata::new();
    angled.set_shape(Some("angled".into()));
    assert_eq!(bass.expressions(), [Expression::Fermata(angled)]);
}

#[test]
fn missing_voice_after_a_chord_inherits_the_chords_voice() {
    let measure = parse_measure(
        r#"<measure><attributes><divisions>1</divisions></attributes>
        <note><rest/><duration>2</duration><voice>1</voice></note>
        <backup><duration>2</duration></backup>
        <note><pitch><step>C</step><octave>4</octave></pitch><duration>1</duration><voice>2</voice>
        <notations><slur type="start"/></notations></note>
        <note><chord/><pitch><step>E</step><octave>4</octave></pitch><duration>1</duration></note>
        <note><pitch><step>D</step><octave>4</octave></pitch><duration>1</duration>
        <notations><slur type="stop"/></notations></note>
    </measure>"#,
    )
    .unwrap();
    let second = measure.voices.iter().find(|v| v.id == "2").unwrap();
    let [chord, note] = second.items.as_slice() else {
        panic!("expected chord then note")
    };
    assert!(matches!(chord.element, StreamElement::Chord(_)));
    assert!(matches!(note.element, StreamElement::Note(_)));
    assert_eq!((chord.offset, note.offset), (0.0, 1.0));
}

#[test]
fn composite_lyrics_keep_both_texts_without_syllabic_tags() {
    let xml = Xml::parse("<lyric><text>la</text><elision/><text>voce</text></lyric>").unwrap();
    let lyric = lyric_of(&xml).unwrap();
    let parts = lyric
        .components()
        .iter()
        .map(Lyric::text)
        .collect::<Vec<_>>();
    assert_eq!(parts, ["la", "voce"]);
}

#[test]
fn hook_directions_and_beam_levels_follow_document_order() {
    for (hook, expected) in [
        ("forward hook", Beam::ForwardHook),
        ("backward hook", Beam::BackwardHook),
    ] {
        let note = Xml::parse(&format!(
            r#"<note><beam number="1">continue</beam>
            <beam number="2">{hook}</beam></note>"#
        ))
        .unwrap();
        let levels = beams_of(&note.find_all("beam").collect::<Vec<_>>()).unwrap();
        assert_eq!(levels.beams(), [Beam::Continue, expected]);
    }
}

#[test]
fn chord_members_keep_per_pitch_technical_marks_and_share_pizzicato() {
    use ArticulationKind::*;
    let measure = parse_measure(r#"<measure>
        <note pizzicato="yes"><pitch><step>C</step><octave>4</octave></pitch><duration>1</duration>
        <notations><technical><string>3</string><fret>2</fret><pluck>p</pluck><tap/><bend><bend-alter>1</bend-alter></bend></technical></notations></note>
        <note pizzicato="yes"><chord/><pitch><step>E</step><octave>4</octave></pitch><duration>1</duration>
        <notations><technical><string>2</string><fret>1</fret><pluck>i</pluck><tap/><bend><bend-alter>2</bend-alter></bend></technical></notations></note>
    </measure>"#).unwrap();
    let StreamElement::Chord(chord) = &measure.items[0].element else {
        panic!("expected chord")
    };
    let marks = chord
        .articulations()
        .iter()
        .map(|mark| mark.kind())
        .collect::<Vec<_>>();
    assert_eq!(
        marks,
        [
            Pizzicato,
            StringIndication,
            FretIndication,
            FrettedPluck,
            FretTap,
            FretBend,
            StringIndication,
            FretIndication,
            FrettedPluck,
            FretTap,
            FretBend
        ]
    );
}

#[test]
fn a_mixed_percussion_chord_keeps_member_order_and_merges_marks_lowest_first() {
    let measure = parse_measure(r#"<measure><attributes><divisions>2</divisions></attributes>
        <note><unpitched><display-step>F</display-step><display-octave>5</display-octave></unpitched>
            <duration>1</duration><type>eighth</type><beam number="1">begin</beam>
            <notations><ornaments><trill-mark placement="above"/><turn/></ornaments></notations>
        </note>
        <note><chord/><pitch><step>C</step><octave>4</octave></pitch>
            <duration>1</duration><type>eighth</type>
            <notations><ornaments><trill-mark placement="below"/></ornaments></notations>
        </note></measure>"#).unwrap();
    let StreamElement::PercussionChord(chord) = &measure.items[0].element else {
        panic!("expected a percussion chord");
    };
    let written = chord.written();
    assert_eq!(written.duration().unwrap().quarter_length(), 0.5);
    assert_eq!(written.beams().beams().len(), 1);
    let [stroke, pitched] = written.notes() else {
        panic!("expected two members");
    };
    assert_eq!(stroke.pitch().name_with_octave(), "F5");
    assert_eq!(pitched.pitch().name_with_octave(), "C4");
    assert!(stroke.beams().is_empty());
    assert!(stroke.expressions().is_empty() && pitched.expressions().is_empty());
    let [Expression::Ornament(trill), Expression::Ornament(turn)] = written.expressions() else {
        panic!("expected one trill and one turn");
    };
    assert_eq!(trill.kind(), OrnamentKind::Trill);
    assert_eq!(trill.placement(), Some("below"));
    assert_eq!(turn.kind(), OrnamentKind::Turn);
}
