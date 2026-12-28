use super::*;

#[test]
fn print_and_staff_details_at_the_same_offset_merge_on_the_numbered_staff() {
    let measure = parse_measure(
        r#"<measure><print new-page="yes" page-number="3">
        <staff-layout number="2"><staff-distance>72.5</staff-distance></staff-layout>
        <measure-numbering>system</measure-numbering></print>
        <attributes><staff-details number="2" print-object="no">
            <staff-type>ossia</staff-type><staff-lines>1</staff-lines><staff-size>75</staff-size>
        </staff-details></attributes></measure>"#,
    )
    .unwrap();
    assert_eq!(measure.measure_numbering.as_deref(), Some("system"));
    assert_eq!(measure.items.len(), 2);
    let StreamElement::Layout(Layout::Page(page)) = &measure.items[0].element else {
        panic!("expected page break");
    };
    assert_eq!(page.page_number, Some(3));
    assert_eq!(page.is_new, Some(true));
    let StreamElement::Layout(Layout::Staff(staff)) = &measure.items[1].element else {
        panic!("expected staff layout");
    };
    assert_eq!(staff.staff_number, Some(2));
    assert_eq!(staff.distance.unwrap().value(), 72.5);
    assert_eq!(staff.staff_lines, Some(1));
    assert_eq!(staff.hidden, Some(true));
    assert_eq!(staff.staff_size, Some(75.0));
    assert_eq!(staff.staff_type, StaffType::Ossia);
}

#[test]
fn score_defaults_keep_page_and_system_distances_in_the_declared_scale() {
    let xml = Xml::parse(
        r#"<defaults>
        <scaling><millimeters>7</millimeters><tenths>40</tenths></scaling>
        <page-layout><page-width>1200</page-width><page-height>1600</page-height>
            <page-margins type="both"><left-margin>60</left-margin></page-margins>
        </page-layout>
        <system-layout><system-distance>100</system-distance>
            <top-system-distance>80</top-system-distance></system-layout>
    </defaults>"#,
    )
    .unwrap();
    let layout = score_layout(&xml);
    let page = layout.page_layout.as_ref().unwrap();
    assert_eq!(page.page_width.unwrap().value(), 1200.0);
    assert_eq!(layout.scaling_millimeters.unwrap().value(), 7.0);
    assert_eq!(layout.scaling_tenths.unwrap().value(), 40.0);
    assert_eq!(page.left_margin.unwrap().value(), 60.0);
    let system = layout.system_layout.unwrap();
    assert_eq!(system.distance.unwrap().value(), 100.0);
    assert_eq!(system.top_distance.unwrap().value(), 80.0);
}

#[test]
fn metadata_deduplicates_the_movement_title_and_keeps_contributor_roles() {
    let root = Xml::parse(r#"<score-partwise>
        <work><work-title>Prelude</work-title></work><movement-title>Prelude</movement-title>
        <identification><creator type="composer">A</creator><creator type="copyist">B</creator>
        <rights>Public domain</rights><encoding><software>Finale</software></encoding></identification>
    </score-partwise>"#).unwrap();
    let mut importer = Importer::default();
    let metadata = importer.metadata(&root);
    assert!(metadata.get("title").is_empty());
    assert_eq!(
        metadata.title_text("movementName").as_deref(),
        Some("Prelude")
    );
    assert_eq!(
        metadata.get("composer").first().map(MetadataValue::text),
        Some("A")
    );
    assert_eq!(metadata.get("otherContributor")[0].role(), Some("copyist"));
    assert_eq!(
        metadata.get("copyright").first().map(MetadataValue::text),
        Some("Public domain")
    );
    assert!(importer.finale);
}

#[test]
fn score_defaults_keep_font_fallbacks_lyric_languages_and_typed_appearance() {
    let score = from_musicxml_for_lilypond(
        r#"<score-partwise><defaults>
        <appearance>
            <line-width type="stem">1.25</line-width>
            <note-size type="cue">75</note-size>
            <other-appearance type="custom">007</other-appearance>
        </appearance>
        <music-font font-family="Bravura"/>
        <word-font font-family="Serif,  Times" font-size="medium" font-style="italic"/>
        <lyric-font name="verse" font-weight="bold" font-size="11"/>
        <lyric-language name="verse" xml:lang="fr"/>
        <lyric-language/>
    </defaults></score-partwise>"#,
    )
    .unwrap();
    let style = score.stream_style().unwrap();

    assert_eq!(
        style.line_widths,
        [("stem".into(), StyleValue::Decimal(1.25))]
    );
    assert_eq!(style.note_sizes, [("cue".into(), StyleValue::Whole(75))]);
    assert_eq!(
        style.other_appearances,
        [("custom".into(), StyleValue::Text("007".into()))]
    );
    assert_eq!(
        style
            .music_font
            .as_ref()
            .unwrap()
            .font_family
            .as_ref()
            .unwrap(),
        &["Bravura"]
    );
    let words = style.word_font.as_ref().unwrap();
    assert_eq!(words.font_family.as_ref().unwrap(), &["Serif", "Times"]);
    assert_eq!(words.font_size, Some(StyleValue::Text("medium".into())));
    assert_eq!(words.font_style(), Some("italic"));
    let (name, font) = &style.lyric_fonts[0];
    assert_eq!(name.as_deref(), Some("verse"));
    assert_eq!(font.as_ref().unwrap().font_weight(), Some("bold"));
    assert_eq!(
        style.lyric_languages,
        [
            (Some("verse".into()), Some("fr".into())),
            (None, Some("en".into()))
        ]
    );
}

#[test]
fn multiline_credit_uses_the_first_lines_position_and_alignment() {
    let credit = Xml::parse(r#"<credit page="2">
        <credit-words default-x="12.5" default-y="421" halign="center" valign="top" justify="left">Title</credit-words>
        <credit-words/>
        <credit-words default-x="99" halign="right">Subtitle</credit-words>
    </credit>"#).unwrap();
    let text = text_box(&credit).unwrap();
    assert_eq!(text.page, 2);
    assert_eq!(text.content, "Title\nSubtitle");
    assert_eq!(text.style.absolute_x, Some(StyleValue::Decimal(12.5)));
    assert_eq!(text.style.absolute_y, Some(StyleValue::Whole(421)));
    assert_eq!(text.style.align_horizontal(), Some("center"));
    assert_eq!(text.style.align_vertical(), Some("top"));
    assert_eq!(text.style.justify(), Some("left"));
}

#[test]
fn invalid_credit_page_or_alignment_is_reported_to_the_importer() {
    for credit in [
        r#"<credit page="bad"/>"#,
        r#"<credit><credit-words halign="top">Title</credit-words></credit>"#,
    ] {
        let xml = format!("<score-partwise>{credit}</score-partwise>");
        assert!(from_musicxml_for_lilypond(&xml).is_err(), "{credit}");
    }
}

#[test]
fn miscellaneous_metadata_resolves_standard_names_and_preserves_custom_fields() {
    let mut importer = Importer::default();
    let xml = Xml::parse(
        r#"<score-partwise><identification><miscellaneous>
        <miscellaneous-field name="dcterms:alternative">Second title</miscellaneous-field>
        <miscellaneous-field name="source-edition">First printing</miscellaneous-field>
        <miscellaneous-field>Anonymous</miscellaneous-field>
    </miscellaneous></identification></score-partwise>"#,
    )
    .unwrap();
    let metadata = importer.metadata(&xml);
    assert_eq!(metadata.get("alternativeTitle")[0].text(), "Second title");
    assert_eq!(metadata.get("source-edition")[0].text(), "First printing");
    assert!(metadata.get("").is_empty());
}

#[test]
fn new_system_margins_and_standalone_staff_details_remain_separate() {
    let measure = parse_measure(r#"<measure><print new-system="yes">
        <system-layout><system-margins><left-margin>12.5</left-margin><right-margin>6</right-margin></system-margins>
        <system-distance>120</system-distance></system-layout></print>
        <attributes><clef number="2" color="black"><sign>percussion</sign></clef>
        <staff-details number="2"><staff-lines>1</staff-lines></staff-details></attributes>
    </measure>"#).unwrap();
    let [system, clef, staff] = measure.items.as_slice() else {
        panic!("expected system, clef and staff")
    };
    let StreamElement::Layout(Layout::System(layout)) = &system.element else {
        panic!("expected system layout")
    };
    assert_eq!(layout.is_new, Some(true));
    assert_eq!(layout.left_margin.unwrap().value(), 12.5);
    assert_eq!(layout.right_margin.unwrap().value(), 6.0);
    assert_eq!(layout.distance.unwrap().value(), 120.0);
    assert_eq!((clef.staff, staff.staff), (2, 2));
    assert!(
        matches!(&clef.element, StreamElement::Clef(c) if c.kind() == crate::clef::ClefKind::PercussionClef)
    );
    assert!(
        matches!(&staff.element, StreamElement::Layout(Layout::Staff(s)) if s.staff_lines == Some(1))
    );
}

#[test]
fn encoding_prefers_explicit_break_values_over_the_support_type() {
    let xml = Xml::parse(
        r#"<encoding>
        <supports element="print" attribute="new-system" type="yes"/>
        <supports element="print" attribute="new-page" type="yes" value="no"/>
    </encoding>"#,
    )
    .unwrap();
    let encoding = encoding_of(&xml);
    assert!(encoding.system_breaks);
    assert!(!encoding.page_breaks);
}

#[test]
fn page_dimensions_do_not_imply_margins_or_fonts() {
    let defaults = Xml::parse(
        "<defaults><page-layout><page-height>1600</page-height></page-layout></defaults>",
    )
    .unwrap();
    let page = score_layout(&defaults).page_layout.unwrap();
    assert_eq!(page.page_height.unwrap().value(), 1600.0);
    assert!(page.left_margin.is_none() && page.right_margin.is_none());
    let style = stream_style(&defaults).unwrap();
    assert!(style.word_font.is_none() && style.music_font.is_none());
}

#[test]
fn text_without_explicit_alignment_or_enclosure_keeps_the_defaults() {
    let credit = Xml::parse("<credit><credit-words>Etude</credit-words></credit>").unwrap();
    let title = text_box(&credit).unwrap();
    assert_eq!(title.style.absolute_y, Some(StyleValue::Whole(500)));
    assert_eq!(title.style.align_horizontal(), None);

    let measure = parse_measure(
        "<measure><direction><direction-type>
        <rehearsal>A</rehearsal></direction-type></direction></measure>",
    )
    .unwrap();
    let StreamElement::RehearsalMark(mark) = &measure.items[0].element else {
        panic!("expected rehearsal mark")
    };
    assert_eq!(mark.enclosure(), None);
    assert_eq!(mark.placement(), None);
}
