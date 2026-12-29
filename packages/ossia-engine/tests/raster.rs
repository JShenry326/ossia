use super::*;

#[test]
fn quantized_png_preserves_palette_alpha() {
    let mut pixmap = tiny_skia::Pixmap::new(2, 1).unwrap();
    pixmap.fill(tiny_skia::Color::from_rgba8(0, 0, 0, 0));
    pixmap.pixels_mut()[0] = tiny_skia::PremultipliedColorU8::from_rgba(0, 0, 0, 0).unwrap();
    pixmap.pixels_mut()[1] = tiny_skia::PremultipliedColorU8::from_rgba(0, 0, 0, 255).unwrap();
    let bytes = encode_quantized_png(&pixmap, 60).unwrap();
    assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
    assert_eq!(bytes[25], 3);
    assert!(bytes.windows(4).any(|window| window == b"tRNS"));
}

#[test]
fn lilypond_whiteout_color_rasterizes_without_a_black_block() {
    let original = "\\score { { c'1 } }\n";
    let derived = crate::source::derive(original, RenderFormat::Svg, true).unwrap();
    let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40" viewBox="0 0 40 40"><g color="rgba(100%, 100%, 100%, 100.0000%)"><rect width="40" height="40" fill="currentColor"/></g></svg>"#;
    let normalized = crate::source::svg_normalizer(&derived, original)(svg).unwrap();
    let tree = usvg::Tree::from_str(
        &normalized,
        &usvg::Options::default(),
        &usvg::Resolvers::default(),
    )
    .unwrap();
    let mut pixmap = tiny_skia::Pixmap::new(40, 40).unwrap();
    pixmap.fill(tiny_skia::Color::BLACK);
    resvg::render(
        &tree,
        tiny_skia::Transform::identity(),
        &mut pixmap.as_mut(),
    );
    let pixel = pixmap.pixel(20, 20).unwrap();
    assert_eq!(
        (pixel.red(), pixel.green(), pixel.blue()),
        (255, 255, 255),
        "LilyPond whiteout must not rasterize as black"
    );
}

#[test]
fn maximum_png_quality_preserves_all_colors_and_alpha() {
    let work = tempfile::tempdir().unwrap();
    let root = work.path();
    let lock = resources::load_lock().unwrap();
    let engine = Engine {
        root: root.to_owned(),
        scratch_root: root.join("scratch"),
        log_root: None,
        version: lock.version,
        target: lock.targets[host_target().unwrap()].clone(),
        audio_root: None,
    };
    let mut svg =
        String::from(r#"<svg xmlns="http://www.w3.org/2000/svg" width="256" height="3">"#);
    for x in 0..256 {
        for y in 0..2 {
            svg.push_str(&format!(
                r#"<rect x="{x}" y="{y}" width="1" height="1" fill="rgb({x},{y},0)"/>"#
            ));
        }
    }
    svg.push_str(r#"<rect width="1" height="1" y="2" opacity="0.5"/></svg>"#);
    let render = |quality, transparent| {
        let asset = engine
            .rasterize_svg_with_options(
                svg.as_bytes(),
                256,
                quality,
                transparent,
                root,
                &RunContext::default(),
            )
            .unwrap();
        fs::read(root.join(asset.path)).unwrap()
    };
    for transparent in [false, true] {
        let full = render(Some(100), transparent);
        let pixels = tiny_skia::Pixmap::decode_png(&full).unwrap();
        for x in 0..256 {
            for y in 0..2 {
                let pixel = pixels.pixel(x, y).unwrap();
                assert_eq!((pixel.red(), pixel.green()), (x as u8, y as u8));
            }
        }
        assert_eq!(
            pixels.pixel(0, 2).unwrap().alpha(),
            if transparent { 128 } else { 255 }
        );
        assert_eq!(
            pixels.pixel(1, 2).unwrap().alpha(),
            if transparent { 0 } else { 255 }
        );
        assert_eq!(full, render(None, transparent));
    }
    for quality in [1, 90, 99] {
        assert_eq!(render(Some(quality), true)[25], 3);
    }
}
