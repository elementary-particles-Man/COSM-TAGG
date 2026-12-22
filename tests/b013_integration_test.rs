#![forbid(unsafe_code)]

#[cfg(all(
    feature = "adapter-dict",
    feature = "adapter-vibrato",
    feature = "adapter-vaporetto"
))]
#[test]
fn b013_direct_dict_plus_ja_tokenizers_achieves_six_of_six() {
    use std::collections::BTreeSet;
    use std::fs::File;
    use std::path::Path;

    use cosm_tagg::adapters::dict_matcher::DeterministicDictAdapter;
    use cosm_tagg::adapters::ja_vaporetto::VaporettoAdapter;
    use cosm_tagg::adapters::ja_vibrato::VibratoAdapter;
    use cosm_tagg::parser_contract::ResourceLimits;
    use cosm_tagg::pipeline::{run_pipeline, PipelineAdapters};
    use cosm_tagg::tag_quality::CandidateOrigin;
    use cosm_tagg::{DictionaryEntry, DictionaryVersion, TagPair, Vocabulary};

    let vib_path = Path::new("/mnt/thpdoc/dev_support/oss-dicts/ipadic-mecab-2_7_0/system.dic.zst");
    let vap_path = Path::new(
        "/mnt/thpdoc/dev_support/oss-dicts/vaporetto-bccwj-suw_c1.0/bccwj-suw_c1.0/bccwj-suw_c1.0.model.zst",
    );
    assert!(vib_path.exists(), "required vibrato IPADIC missing");
    assert!(vap_path.exists(), "required vaporetto model missing");

    let key_terms = ["データ", "Rust", "PDF", "原本", "バイト", "位置"];
    let v = DictionaryVersion::new("test.b013", 1, "r1");
    let vocab = Vocabulary::new(
        v.clone(),
        key_terms
            .iter()
            .enumerate()
            .map(|(i, term)| DictionaryEntry {
                version: v.clone(),
                tag: TagPair {
                    group_id: 200,
                    tag_id: (i + 1) as u32,
                },
                labels: vec![(*term).to_string()],
            }),
    )
    .expect("test vocab");

    let dict = DeterministicDictAdapter::new(
        "r1",
        key_terms.iter().map(|s| (*s).to_string()).collect(),
    )
    .expect("dict adapter");
    let vib = VibratoAdapter::from_zst_reader(
        File::open(vib_path).expect("open ipadic"),
        "ipadic-mecab-2_7_0",
        "82a6da70bb4a17be70f20ff44f650f9ad1d2b0b4fcb2f39c17fc797f92d0ab75",
    )
    .expect("load vibrato");
    let vap = VaporettoAdapter::from_zst_reader(
        File::open(vap_path).expect("open vaporetto model"),
        "bccwj-suw_c1.0",
        "87a9226c0628d1f14b328dd35d598450a193f5f1fa7d917328fdf39121bc1c5a",
    )
    .expect("load vaporetto");

    // Identical B-012 sentence (expectations unchanged).
    let input = "決定論的データタガーはRustとPDF解析を活用し、原本バイト位置を保持します。".as_bytes();
    let limits = ResourceLimits::default();

    let res_vib = run_pipeline(
        input,
        &limits,
        &PipelineAdapters {
            ja_tokenizer: Some(&vib),
            dict_matcher: Some(&dict),
            vocab: Some(&vocab),
            ..PipelineAdapters::default()
        },
    );
    let res_vap = run_pipeline(
        input,
        &limits,
        &PipelineAdapters {
            ja_tokenizer: Some(&vap),
            dict_matcher: Some(&dict),
            vocab: Some(&vocab),
            ..PipelineAdapters::default()
        },
    );

    let confirmed_vib: BTreeSet<&str> = res_vib
        .candidates
        .iter()
        .filter(|c| c.origin == CandidateOrigin::ConfirmedObservation && c.resolved_tag.is_some())
        .map(|c| c.normalized_label.as_str())
        .collect();
    let confirmed_vap: BTreeSet<&str> = res_vap
        .candidates
        .iter()
        .filter(|c| c.origin == CandidateOrigin::ConfirmedObservation && c.resolved_tag.is_some())
        .map(|c| c.normalized_label.as_str())
        .collect();

    assert_eq!(confirmed_vib.len(), 6, "vibrato + direct dict must hit 6/6");
    assert_eq!(confirmed_vap.len(), 6, "vaporetto + direct dict must hit 6/6");

    // Compound token データタガー must STILL be preserved as UnresolvedCandidate (zero info loss).
    assert!(res_vib
        .candidates
        .iter()
        .any(|c| c.normalized_label == "データタガー" && c.origin == CandidateOrigin::UnresolvedCandidate));
    println!(
        "B013_6_OF_6 vibrato_plus_dict={}/6 vaporetto_plus_dict={}/6 compound_preserved=true",
        confirmed_vib.len(),
        confirmed_vap.len()
    );
}

#[cfg(all(feature = "adapter-office", feature = "adapter-archive"))]
#[test]
fn b013_real_in_memory_docx_extraction() {
    use std::io::{Cursor, Write};

    use cosm_tagg::adapters::office_doc::OfficeOxideAdapter;
    use cosm_tagg::parser_contract::{run_isolated_slice, ParseState, ResourceLimits};
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    let mut buf = Vec::new();
    {
        let mut zw = ZipWriter::new(Cursor::new(&mut buf));
        let opts = SimpleFileOptions::default();

        zw.start_file("[Content_Types].xml", opts).unwrap();
        zw.write_all(
            br#"<?xml version="1.0" encoding="UTF-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
</Types>"#,
        )
        .unwrap();

        zw.start_file("_rels/.rels", opts).unwrap();
        zw.write_all(
            br#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
</Relationships>"#,
        )
        .unwrap();

        zw.start_file("word/document.xml", opts).unwrap();
        zw.write_all(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>
<w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\">
  <w:body>
    <w:p><w:r><w:t>COSM Deterministic Tagger DOCX Test 日本語本文</w:t></w:r></w:p>
  </w:body>
</w:document>"
                .as_bytes(),
        )
        .unwrap();
        zw.finish().unwrap();
    }

    let adapter = OfficeOxideAdapter;
    let obs = run_isolated_slice(&adapter, &buf, &ResourceLimits::default());
    assert_eq!(obs.state, ParseState::Confirmed, "attrs={:?}", obs.attributes);
    assert!(obs.spans.is_empty());
    let attr = |k: &str| {
        obs.attributes
            .iter()
            .find(|(key, _)| key == k)
            .map(|(_, v)| v.as_str())
            .unwrap_or("")
    };
    assert_eq!(attr("office_format"), "Docx");
    assert_eq!(attr("macros_executed"), "false");
    let chars: usize = attr("extracted_char_count").parse().unwrap_or(0);
    assert!(chars > 0, "expected extracted text chars > 0");
    println!("B013_REAL_DOCX state={:?} format={} chars={chars}", obs.state, attr("office_format"));
}

#[cfg(feature = "adapter-mail")]
#[test]
fn b013_iso2022jp_and_multipart_alternative_mail() {
    use cosm_tagg::adapters::mail_eml::MailParserAdapter;
    use cosm_tagg::parser_contract::{run_isolated_slice, ParseState, ResourceLimits};

    // Real ISO-2022-JP bytes for "テスト" = ESC $ B %F %9 %H ESC ( B
    let mut eml = Vec::new();
    eml.extend_from_slice(
        b"From: sender@example.com\r\n\
To: rcpt@example.com\r\n\
Subject: ISO-2022-JP Test\r\n\
MIME-Version: 1.0\r\n\
Content-Type: multipart/alternative; boundary=\"ALT\"\r\n\r\n\
--ALT\r\n\
Content-Type: text/plain; charset=ISO-2022-JP\r\n\r\n",
    );
    eml.extend_from_slice(b"\x1b$B%F%9%H\x1b(B\r\n");
    eml.extend_from_slice(
        b"--ALT\r\n\
Content-Type: text/html; charset=UTF-8\r\n\r\n\
<html><body><p>HTML alternative body</p></body></html>\r\n\
--ALT--\r\n",
    );

    let obs = run_isolated_slice(&MailParserAdapter, &eml, &ResourceLimits::default());
    assert_eq!(obs.state, ParseState::Confirmed);
    assert!(obs.spans.is_empty());
    let attr = |k: &str| {
        obs.attributes
            .iter()
            .find(|(key, _)| key == k)
            .map(|(_, v)| v.as_str())
            .unwrap_or("")
    };
    assert_eq!(attr("header_trust"), "unverified_email_header");
    assert_eq!(attr("attachments_executed"), "false");
    let body_bytes: usize = attr("body_text_bytes").parse().unwrap_or(0);
    assert!(body_bytes > 0, "expected decoded ISO-2022-JP body bytes > 0");
    println!("B013_ISO2022JP state={:?} body_bytes={body_bytes}", obs.state);
}
