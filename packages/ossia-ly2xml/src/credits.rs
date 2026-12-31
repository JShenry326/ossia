use crate::{Result, events::Metadata, invalid_events, write::Xml};

pub(super) fn write(xml: &mut Xml, meta: &Metadata) -> Result<()> {
    let Some(page) = &meta.page else {
        return Ok(());
    };
    // LilyPond lengths arrive in micrometres. MusicXML uses 40 tenths per staff.
    let [staff, width, height, left, right, top, bottom] = page.size;
    if staff <= 0 || width <= 0 || height <= 0 {
        return Err(invalid_events());
    }
    let tenths = |n: i32| (f64::from(n) * 4000.0 / f64::from(staff)).round() / 100.0;
    xml.start("defaults", &[])?;
    xml.start("scaling", &[])?;
    xml.value("millimeters", f64::from(staff) / 1000.0)?;
    xml.value("tenths", 40)?;
    xml.end("scaling")?;
    xml.start("page-layout", &[])?;
    xml.value("page-height", tenths(height))?;
    xml.value("page-width", tenths(width))?;
    xml.start("page-margins", &[("type", "both")])?;
    for (key, value) in [
        ("left-margin", left),
        ("right-margin", right),
        ("top-margin", top),
        ("bottom-margin", bottom),
    ] {
        xml.value(key, tenths(value))?;
    }
    xml.end("page-margins")?;
    xml.end("page-layout")?;
    xml.end("defaults")?;

    let middle = tenths(width) / 2.0;
    let y = tenths(height) - tenths(top);
    let mut credit =
        |kind: &str, text: &str, x: f64, y: f64, align: &str, size: &str| -> Result<()> {
            if text.is_empty() {
                return Ok(());
            }
            xml.start("credit", &[("page", "1")])?;
            xml.value("credit-type", kind)?;
            xml.text(
                "credit-words",
                &[
                    ("default-x", &format!("{x:.2}")),
                    ("default-y", &format!("{y:.2}")),
                    ("justify", align),
                    ("valign", "top"),
                    ("font-size", size),
                ],
                text,
            )?;
            xml.end("credit")
        };
    credit("title", &meta.title, middle, y, "center", "22")?;
    credit("subtitle", &page.subtitle, middle, y - 55.0, "center", "14")?;
    let row = y - if page.subtitle.is_empty() {
        60.0
    } else {
        100.0
    };
    credit(
        "composer",
        &meta.composer,
        tenths(width) - tenths(right),
        row,
        "right",
        "10",
    )?;
    credit("lyricist", &meta.poet, tenths(left), row, "left", "10")?;
    credit(
        "rights",
        &page.copyright,
        middle,
        tenths(bottom),
        "center",
        "9",
    )?;
    credit(
        "footer",
        &page.footer,
        middle,
        tenths(bottom) / 2.0,
        "center",
        "9",
    )
}
