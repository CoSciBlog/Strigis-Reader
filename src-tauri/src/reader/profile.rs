//! Synthetic workloads. Timing is descriptive and never a pass/fail threshold.
use super::*;
use std::time::Instant;

fn pack(parts: impl Iterator<Item = (String, Vec<u8>)>) -> File {
    let mut zip = zip::ZipWriter::new(tempfile::tempfile().unwrap());
    for (name, data) in parts {
        zip.start_file(
            name,
            zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Stored),
        )
        .unwrap();
        zip.write_all(&data).unwrap();
    }
    zip.finish().unwrap()
}

fn run(file: File, format: &str, turns: usize) {
    let size = file.metadata().unwrap().len();
    let t = Instant::now();
    let (source, sections) = prepare(file, format, size).unwrap();
    let count = sections.len();
    let mut session = Session {
        source,
        sections,
        token: id(),
        book: id(),
        file: id(),
    };
    let open = t.elapsed();
    let t = Instant::now();
    for i in 0..turns {
        let n = (i * 17) % count;
        let part = session.part(n, format == "CBZ").unwrap();
        assert!(!part.is_empty());
    }
    eprintln!(
        "PROFILE {format} {size} bytes, {count} parts, prepare {open:?}, {turns} reads {:?}",
        t.elapsed()
    );
}
#[test]
#[ignore = "large deterministic documents, run separately with --nocapture"]
fn profile_reader_workloads() {
    let mut text = tempfile::tempfile().unwrap();
    text.write_all("At dawn we stepped ashore. 島\n".repeat(400_000).as_bytes())
        .unwrap();
    text.rewind().unwrap();
    run(text, "TXT", 1200);
    let mut manifest = String::new();
    let mut spine = String::new();
    for i in 0..400 {
        manifest.push_str(&format!(
            r#"<item id="c{i}" href="c{i}.xhtml" media-type="application/xhtml+xml"/>"#
        ));
        spine.push_str(&format!(r#"<itemref idref="c{i}"/>"#));
    }
    let parts = [
        ("mimetype".into(), b"application/epub+zip".to_vec()),
        (
            "META-INF/container.xml".into(),
            br#"<container><rootfile full-path="main.opf"/></container>"#.to_vec(),
        ),
        (
            "main.opf".into(),
            format!("<package><manifest>{manifest}</manifest><spine>{spine}</spine></package>")
                .into_bytes(),
        ),
    ];
    let chapter = "<p>A ferry crossed the fjord at night.</p>".repeat(1800);
    let file = pack(
        parts
            .into_iter()
            .chain((0..400).map(|i| (format!("c{i}.xhtml"), chapter.as_bytes().to_vec()))),
    );
    run(file, "EPUB", 800);
    let pixels = image::RgbImage::from_fn(540, 720, |x, y| {
        image::Rgb([(x * y) as u8, x as u8, (y / 3) as u8])
    });
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new(&mut jpeg)
        .encode_image(&pixels)
        .unwrap();
    let file = pack((1..=240).map(|i| (format!("page-{i:03}.jpg"), jpeg.clone())));
    run(file, "CBZ", 20);
}
