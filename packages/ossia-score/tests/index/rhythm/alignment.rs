use crate::build_index;

#[test]
fn compares_segmented_music_without_counting_directions_or_chord_heads() {
    let source = r#"\score { <<
      \new Staff = A {
        \repeat volta 2 {
          << { \context Voice = "ossia-voice-0-1" { r 2. } } \new Voice { \time 4/4 } >>
          \bar "|"
          << { \context Voice = "ossia-voice-0-1" { r 2. } } \new Voice {} >>
        }
        << { \context Voice = "ossia-voice-0-1" { r 1 } } \new Voice {} >> \bar "|"
        << { \context Voice = "ossia-voice-0-1" { r 8 } } \new Voice {} >> \bar "|."
      }
      \new Staff = B {
        \repeat volta 2 { <c e> 1 | <c g> 1 | }
        c1 | d4 |
      }
    >> }"#;
    let issues = build_index(source).staff_mismatches();
    assert_eq!(issues.len(), 2, "{issues:?}");
    assert_eq!(
        (issues[0].start, issues[0].end, issues[0].repeat_end),
        (1, 2, Some(2))
    );
    assert_eq!(issues[0].difference, "2");
    assert_eq!(issues[1].start, 4);
    assert_eq!(issues[1].unit, 8);
    assert_eq!(issues[1].staves[0].value, "1");
    assert_eq!(issues[1].repeat_end, None);
}

#[test]
fn avoids_guessing_from_meter_or_simultaneous_branches() {
    for (a, b) in [
        (r#"\partial 4 c4 | d1 |"#, "d4 | c1 |"),
        (r#"\tuplet 3/2 { c4 d e } f2 |"#, "c1 |"),
        ("c4 d e f |", "r2. r4 |"),
        ("c2 | d1 |", "c1 | d2 |"),
        (r#"<< { c1 } \\ { d1 } >>"#, "e1"),
        (r#"\key a \major c1 |"#, "d1 |"),
    ] {
        let source = format!(r#"\score {{ << \new Staff {{ {a} }} \new Staff {{ {b} }} >> }}"#);
        assert!(
            build_index(&source).staff_mismatches().is_empty(),
            "{source}"
        );
    }
}

#[test]
fn inherited_rests_and_separated_scaled_durations_keep_their_time() {
    for music in [
        "c4 r r r",
        "<c e>4 q q q",
        "<c e>4 q4 q4 q4",
        "<c e>4 q 8 q q2",
        "<c e>4 q4.*2",
        "c 2.. d8",
        "c 2 . . d8",
        "<c e> 2.. d8",
        "r 2.. d8",
        "s 2.. d8",
        r"\skip 2.. d8",
        "c 4..*2 d8",
        "c 4.. d e8",
        "c4 s s s",
        "c 4*3 d4",
        "<c e> 4*3 d4",
        "r 4*3 d4",
        "r 2*2",
        "s 2*2",
        "s 2*3/2 d4",
        "c 8*2*3 d4",
    ] {
        let source =
            format!(r"\score {{ << \new Staff {{ {music} | }} \new Staff {{ e1 | }} >> }}");
        let index = build_index(&source);
        assert_eq!(index.measure_count(), Ok(1), "{music}");
        assert!(index.staff_mismatches().is_empty(), "{music}");
        let short = build_index(&source.replace("e1", "e2"));
        assert_eq!(short.staff_mismatches()[0].difference, "2", "{music}");
    }
}

#[test]
fn compares_total_durations_when_staff_lengths_differ() {
    let source = r"\score { << \new Staff { c1 | d1 | } \new Staff { e1 | } >> }";
    let issues = build_index(source).staff_mismatches();
    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].difference, "4");
    assert_eq!(issues[0].start, 2);
    assert!(
        build_index(&source.replace("c1 | d1", "c2 | d2"))
            .staff_mismatches()
            .is_empty()
    );
    assert!(
        build_index(r"\score { { \new Staff { c1 | d1 | } \new Staff { e1 | } } }")
            .staff_mismatches()
            .is_empty()
    );
}

#[test]
fn repeat_problems_follow_score_time_instead_of_staff_order() {
    let source = r"\score { <<
    \new Staff { \repeat volta 2 { c1 | } \repeat volta 2 { c1 | } d1 | }
    \new Staff { \repeat volta 2 { c1 | } \repeat volta 2 { c2. | } d1 | }
    \new Staff { \repeat volta 2 { c2. | } \repeat volta 2 { c1 | } d1 | }
    >> }";
    let issues = build_index(source).staff_mismatches();
    assert_eq!(
        issues
            .iter()
            .map(|issue| issue.repeat_end)
            .collect::<Vec<_>>(),
        [Some(1), Some(2)]
    );
    assert!(!issues[0].to_string().contains("1 quarter notes"));
}

#[test]
fn repeat_match_requires_both_the_original_command_and_exact_tick() {
    let source = r"\score { <<
        \new Staff { \repeat volta 2 { c1 | } d1 | }
        \new Staff { \repeat volta 2 { e2. | } f1 | }
    >> }";
    let issues = build_index(source).staff_mismatches();
    let issue = &issues[0];
    let first = source.find(r"\repeat").unwrap();
    let second = source.rfind(r"\repeat").unwrap();
    assert!(issue.matches_repeat(false, first, 12, 12));
    assert!(issue.matches_repeat(false, second, 9, 12));
    assert!(!issue.matches_repeat(false, first, 9, 12));
    assert!(!issue.matches_repeat(false, second + 1, 9, 12));
    assert!(!issue.matches_repeat(false, second, 0, 0));
}

#[test]
fn duration_units_preserve_fractional_differences() {
    for (note, unit, difference) in [("c8", 8, "1"), ("c16", 16, "3"), ("c 4*2/3", 4, "1/3")] {
        let source = format!(r"\score {{ << \new Staff {{ {note} | }} \new Staff {{ d4 | }} >> }}");
        let issues = build_index(&source).staff_mismatches();
        assert_eq!(issues[0].unit, unit);
        assert_eq!(issues[0].difference, difference);
        if difference == "1/3" {
            assert!(issues[0].to_string().contains("1/3 of a quarter note"));
        }
    }
}

#[test]
fn unrelated_staves_do_not_hide_or_create_repeat_drift() {
    for other in ["g1 | a2. |", "g1.. |", "g2 | g2 | a2. |"] {
        let source = format!(
            r"\score {{ <<
            \new Staff {{ \repeat volta 2 {{ c1 | }} d2. | }}
            \new Staff {{ {other} }}
            \new Staff {{ \repeat volta 2 {{ e2. | }} f1 | }}
        >> }}"
        );
        let issues = build_index(&source).staff_mismatches();
        assert_eq!(issues.len(), 1, "{source}: {issues:?}");
        assert_eq!(issues[0].repeat_end, Some(1));
        assert_eq!(issues[0].staves.len(), 2);
        assert_eq!(issues[0].staves[1].staff, "3");
        assert!(
            build_index(&source.replace("e2. | } f1", "e1 | } f2."))
                .staff_mismatches()
                .is_empty()
        );
    }
}

#[test]
fn carried_drift_matches_only_until_the_staves_realign() {
    let source = r"\score { <<
        \new Staff { \repeat volta 2 { c1 | } \repeat volta 2 { d1 | } c2. | \repeat volta 2 { d1 | } }
        \new Staff { \repeat volta 2 { c2. | } \repeat volta 2 { d1 | } c1 | \repeat volta 2 { d1 | } }
    >> }";
    let issues = build_index(source).staff_mismatches();
    assert_eq!(issues.len(), 1, "{issues:?}");
    let issue = &issues[0];
    let commands: Vec<_> = source.match_indices(r"\repeat").map(|(i, _)| i).collect();
    assert!(issue.matches_repeat(true, commands[1], 4, 4));
    assert!(issue.matches_repeat(false, commands[1], 8, 4));
    assert!(!issue.matches_repeat(false, commands[1], 4, 4));
    assert!(!issue.matches_repeat(true, commands[2], 11, 4));
    assert!(!issue.matches_repeat(false, commands[2], 15, 4));
}

#[test]
fn repeat_after_a_shorter_staff_still_checks_the_remaining_pair() {
    let source = r"\score { <<
        \new Staff { c1 | \repeat volta 2 { c1 | } d2. | }
        \new Staff { c1 | \repeat volta 2 { c2. | } d1 | }
        \new Staff { c1 | }
    >> }";
    let issues = build_index(source).staff_mismatches();
    assert_eq!(issues.len(), 2, "{issues:?}");
    assert_eq!(issues[0].repeat_end, Some(2));
    assert_eq!(issues[0].staves.len(), 2);
    assert!(issues[1].totals);
    assert_eq!(issues[1].staves.len(), 3);
}

#[test]
fn mixed_duration_totals_exclude_a_matching_bar_before_the_repeat_ends() {
    let source = r"\score { <<
        \new Staff { \repeat volta 2 { c1 | d2. | e1 | } f1 | }
        \new Staff { \repeat volta 2 { c2. | d2 | e1 | } f1 | }
    >> }";
    let issues = build_index(source).staff_mismatches();
    assert_eq!(issues.len(), 1);
    let issue = &issues[0];
    assert_eq!((issue.start, issue.end, issue.repeat_end), (1, 2, Some(3)));
    assert!(issue.totals);
    assert_eq!(issue.staves[0].value, "7");
    assert_eq!(issue.staves[1].value, "5");
}
