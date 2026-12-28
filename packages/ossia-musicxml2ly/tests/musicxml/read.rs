use super::*;

#[path = "read/directions.rs"]
mod directions;
#[path = "read/harmony.rs"]
mod harmony;
#[path = "read/layout.rs"]
mod layout;
#[path = "read/measures.rs"]
mod measures;
#[path = "read/notes.rs"]
mod notes;
#[path = "read/ornaments.rs"]
mod ornaments;
#[path = "read/parts.rs"]
mod parts;
#[path = "read/pitch.rs"]
mod pitch;
#[path = "read/spanners.rs"]
mod spanners;
#[path = "read/tuplets.rs"]
mod tuplets;
#[path = "read/voices.rs"]
mod voices;

fn from_musicxml_for_lilypond(xml: &str) -> Result<Stream> {
    read_score(xml).map(|(score, _)| score)
}

fn parse_measure(xml: &str) -> Result<MeasureIr> {
    Ok(parse_measure_with_spanners(xml)?.0)
}

fn parse_measure_with_spanners(xml: &str) -> Result<(MeasureIr, Vec<Building>)> {
    let measure = Xml::parse(xml)?;
    let mut importer = Importer::default();
    let part_xml = Xml::default();
    let score_part = Xml::default();
    let mut part = PartParser::new(&mut importer, &part_xml, &score_part, "P1");
    let mut parser = MeasureParser::new(&mut part, &measure);
    parser.parse()?;
    Ok((parser.measure, importer.state.spanners))
}

fn read_part(measures: &str) -> Stream {
    from_musicxml_for_lilypond(&format!(
        r#"<score-partwise><part-list><score-part id="P1"><part-name>Music</part-name>
        </score-part></part-list><part id="P1">{measures}</part></score-partwise>"#
    ))
    .unwrap()
}
