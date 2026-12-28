use super::*;

#[test]
fn explicit_tuplet_values_keep_dots_and_only_the_remaining_time_ratio() {
    let measure = parse_measure(r#"<measure><attributes><divisions>15</divisions></attributes>
        <note><pitch><step>A</step><octave>4</octave></pitch><duration>4</duration><type>eighth</type>
        <time-modification><actual-notes>15</actual-notes><normal-notes>8</normal-notes><normal-type>eighth</normal-type></time-modification>
        <notations><tuplet type="start" number="1" show-number="both" show-type="both" line-shape="curved">
          <tuplet-actual><tuplet-number>3</tuplet-number><tuplet-type>eighth</tuplet-type><tuplet-dot/></tuplet-actual>
          <tuplet-normal><tuplet-number>2</tuplet-number><tuplet-type>eighth</tuplet-type><tuplet-dot/></tuplet-normal>
        </tuplet><tuplet type="stop" number="1"/></notations></note>
    </measure>"#).unwrap();
    let duration = measure.items[0].element.duration().unwrap();
    let tuplets = duration.tuplets();
    let [printed, remaining] = tuplets.as_slice() else {
        panic!("expected two factors")
    };
    assert_eq!(printed.tuplet_type(), Some(TupletType::StartStop));
    assert_eq!(
        printed.tuplet_actual(),
        (3, Some((DurationType::Eighth, 1)))
    );
    assert_eq!(
        printed.tuplet_normal(),
        (2, Some((DurationType::Eighth, 1)))
    );
    assert_eq!(printed.actual_show(), Some(TupletShow::Both));
    assert_eq!(printed.normal_show(), Some(TupletShow::Both));
    assert_eq!(printed.bracket(), TupletBracket::Slur);
    assert_eq!(
        (remaining.tuplet_actual().0, remaining.tuplet_normal().0),
        (5, 4)
    );
    assert_eq!(duration.quarter_length(), 4.0 / 15.0);
}

#[test]
fn unmarked_tuplets_keep_the_time_modification_with_no_printed_boundary() {
    let measure = parse_measure(r#"<measure><attributes><divisions>3</divisions></attributes>
        <note><rest/><duration>1</duration><type>eighth</type>
        <time-modification><actual-notes>3</actual-notes><normal-notes>2</normal-notes></time-modification></note>
    </measure>"#).unwrap();
    let duration = measure.items[0].element.duration().unwrap();
    assert_eq!(duration.quarter_length(), 1.0 / 3.0);
    let tuplets = duration.tuplets();
    assert_eq!(tuplets.len(), 1);
    assert_eq!(tuplets[0].tuplet_type(), None);
}

#[test]
fn only_the_dotted_normal_value_scales_the_tuplet() {
    let measure = parse_measure(r#"<measure><attributes><divisions>10</divisions></attributes>
        <note><rest/><duration>3</duration><type>eighth</type>
        <time-modification><actual-notes>5</actual-notes><normal-notes>3</normal-notes></time-modification>
        <notations><tuplet type="start" show-number="none" show-type="actual">
          <tuplet-actual><tuplet-number>5</tuplet-number><tuplet-type>eighth</tuplet-type></tuplet-actual>
          <tuplet-normal><tuplet-number>2</tuplet-number><tuplet-type>eighth</tuplet-type><tuplet-dot/></tuplet-normal>
        </tuplet><tuplet type="stop"/></notations></note>
    </measure>"#).unwrap();
    let duration = measure.items[0].element.duration().unwrap();
    let tuplets = duration.tuplets();
    let [printed] = tuplets.as_slice() else {
        panic!("five eighths in the time of two dotted eighths already account for 5:3");
    };
    assert_eq!(
        printed.tuplet_actual(),
        (5, Some((DurationType::Eighth, 0)))
    );
    assert_eq!(
        printed.tuplet_normal(),
        (2, Some((DurationType::Eighth, 1)))
    );
    assert_eq!(printed.actual_show(), Some(TupletShow::Type));
    assert_eq!(printed.bracket(), TupletBracket::None);
    assert_eq!(duration.quarter_length(), 0.3);
}

#[test]
fn tuplet_numbers_alone_keep_the_ratio_without_implying_a_written_value() {
    let measure = parse_measure(r#"<measure><attributes><divisions>3</divisions></attributes>
        <note><rest/><duration>1</duration><type>eighth</type>
        <time-modification><actual-notes>3</actual-notes><normal-notes>2</normal-notes></time-modification>
        <notations><tuplet type="start" bracket="no">
        <tuplet-actual><tuplet-number>3</tuplet-number></tuplet-actual>
        <tuplet-normal><tuplet-number>2</tuplet-number></tuplet-normal>
        </tuplet></notations></note></measure>"#).unwrap();
    let tuplets = measure.items[0].element.duration().unwrap().tuplets();
    let [only] = tuplets.as_slice() else {
        panic!("expected one triplet")
    };
    assert_eq!(only.tuplet_actual(), (3, None));
    assert_eq!(only.tuplet_normal(), (2, None));
    assert_eq!(only.bracket(), TupletBracket::None);
}

#[test]
fn nested_tuplets_reject_unrepresentable_residual_counts() {
    for levels in [4, 2] {
        let tuplets = (1..=levels)
            .map(|number| {
                format!(
                    r#"<tuplet type="start" number="{number}">
            <tuplet-actual><tuplet-number>1</tuplet-number></tuplet-actual>
            <tuplet-normal><tuplet-number>65536</tuplet-number></tuplet-normal>
        </tuplet>"#
                )
            })
            .collect::<String>();
        let xml = format!("<measure><note><rest/><duration>1</duration><type>quarter</type>
            <time-modification><actual-notes>1</actual-notes><normal-notes>1</normal-notes></time-modification>
            <notations>{tuplets}</notations></note></measure>");
        assert!(
            matches!(parse_measure(&xml), Err(Error::MusicXml(error))
                if error.message == "nested tuplet ratio is too large"),
            "{levels} levels"
        );
    }
}

#[test]
fn large_nested_tuplet_factors_cancel_before_the_remaining_count_is_checked() {
    let mut marks = String::new();
    for number in 0..7 {
        let (actual, normal) = if number < 3 { (1, 65535) } else { (65535, 1) };
        marks.push_str(&format!(
            r#"<tuplet type="start" number="{number}">
            <tuplet-actual><tuplet-number>{actual}</tuplet-number></tuplet-actual>
            <tuplet-normal><tuplet-number>{normal}</tuplet-number></tuplet-normal>
        </tuplet>"#
        ));
    }
    let measure = parse_measure(&format!("<measure><attributes><divisions>65535</divisions></attributes>
        <note><rest/><duration>1</duration><type>quarter</type>
        <time-modification><actual-notes>65535</actual-notes><normal-notes>1</normal-notes></time-modification>
        <notations>{marks}</notations></note></measure>")).unwrap();
    let duration = measure.items[0].element.duration().unwrap();
    assert_eq!(duration.tuplets().len(), 7);
    assert_eq!(duration.quarter_length(), 1.0 / 65535.0);
}

#[test]
fn a_tuplet_ratio_that_rounds_to_zero_reports_its_measure() {
    let xml = r#"<score-partwise><part-list><score-part id="P1"><part-name>Music</part-name></score-part></part-list>
        <part id="P1"><measure number="9"><note><rest/><duration>1</duration><type>quarter</type>
        <time-modification><actual-notes>1048576</actual-notes><normal-notes>1</normal-notes></time-modification>
        </note></measure></part></score-partwise>"#;
    let Err(Error::MusicXml(error)) = from_musicxml_for_lilypond(xml) else {
        panic!("expected a positioned tuplet error");
    };
    assert_eq!(error.message, "invalid tuplet ratio");
    assert_eq!(error.position.unwrap().to_string(), "part P1, measure 9");
}

#[test]
fn a_single_note_tuplet_keeps_its_explicit_boundary_and_ignores_unknown_types() {
    for (kind, expected) in [
        ("startStop", Some(TupletType::StartStop)),
        ("unknown", None),
    ] {
        let measure = parse_measure(&format!(r#"<measure><attributes><divisions>3</divisions></attributes>
            <note><rest/><duration>1</duration><type>eighth</type>
            <time-modification><actual-notes>3</actual-notes><normal-notes>2</normal-notes></time-modification>
            <notations><tuplet type="{kind}"/></notations></note></measure>"#)).unwrap();
        let tuplets = measure.items[0].element.duration().unwrap().tuplets();
        assert_eq!(tuplets.len(), 1);
        assert_eq!(tuplets[0].tuplet_type(), expected);
    }
}
