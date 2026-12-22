#![forbid(unsafe_code)]

#[cfg(feature = "adapter-office")]
#[test]
fn b012_office_oxide_isolates_non_office_and_corrupt_containers() {
    use cosm_tagg::adapters::office_doc::OfficeOxideAdapter;
    use cosm_tagg::parser_contract::{run_isolated_slice, ParseState, ResourceLimits, SpanKind, ParserContract};

    let adapter = OfficeOxideAdapter;
    assert_eq!(adapter.span_kind(), SpanKind::Role);
    let limits = ResourceLimits::default();

    let non_office = run_isolated_slice(&adapter, b"plain text not office", &limits);
    assert_eq!(non_office.state, ParseState::Unsupported);
    assert!(non_office.spans.is_empty());

    let corrupt_zip = run_isolated_slice(&adapter, b"PK\x03\x04truncated-corrupt-docx", &limits);
    assert_eq!(corrupt_zip.state, ParseState::Corrupted);
    assert!(corrupt_zip.spans.is_empty());

    let corrupt_cfb = run_isolated_slice(
        &adapter,
        &[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1, 0x00, 0x00],
        &limits,
    );
    assert_eq!(corrupt_cfb.state, ParseState::Corrupted);
    assert!(corrupt_cfb.spans.is_empty());
}

#[cfg(feature = "adapter-mail")]
#[test]
fn b012_mail_parser_handles_japanese_multipart_eml_with_attachment() {
    use cosm_tagg::adapters::mail_eml::MailParserAdapter;
    use cosm_tagg::parser_contract::{run_isolated_slice, ParseState, ResourceLimits, SpanKind, ParserContract};

    let adapter = MailParserAdapter;
    assert_eq!(adapter.span_kind(), SpanKind::Role);
    let limits = ResourceLimits::default();

    let empty = run_isolated_slice(&adapter, b"", &limits);
    assert_eq!(empty.state, ParseState::Unsupported);

    let eml = concat!(
        "From: alice@example.com\r\n",
        "To: bob@example.com\r\n",
        "Subject: =?UTF-8?B?Q09TTSBUYWdnZXIg5qSc6Ki8?=\r\n",
        "Date: Tue, 22 Dec 2026 12:00:00 +0900\r\n",
        "MIME-Version: 1.0\r\n",
        "Content-Type: multipart/mixed; boundary=\"BOUND\"\r\n",
        "\r\n",
        "--BOUND\r\n",
        "Content-Type: text/plain; charset=UTF-8\r\n",
        "\r\n",
        "決定論的タガーのテスト本文です。\r\n",
        "--BOUND\r\n",
        "Content-Type: text/plain; charset=UTF-8; name=\"note.txt\"\r\n",
        "Content-Disposition: attachment; filename=\"note.txt\"\r\n",
        "\r\n",
        "attachment-payload\r\n",
        "--BOUND--\r\n"
    )
    .as_bytes();

    let obs = run_isolated_slice(&adapter, eml, &limits);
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
    assert_eq!(attr("external_links_followed"), "false");
    assert_eq!(attr("from"), "alice@example.com");
    assert_eq!(attr("to"), "bob@example.com");
    assert_eq!(attr("attachment_count"), "1");
    assert!(attr("attachment_0").contains("name=note.txt"));
    assert!(attr("subject").contains("COSM Tagger"));
}

#[cfg(all(feature = "adapter-vibrato", feature = "adapter-vaporetto"))]
#[test]
fn b012_ja_missing_keyword_and_combined_union_recall() {
    use std::collections::BTreeSet;
    use std::fs::File;
    use std::path::Path;

    use cosm_tagg::adapters::ja_vaporetto::VaporettoAdapter;
    use cosm_tagg::adapters::ja_vibrato::VibratoAdapter;
    use cosm_tagg::parser_contract::{run_isolated_slice, ResourceLimits};

    let vib_path = Path::new("/mnt/thpdoc/dev_support/oss-dicts/ipadic-mecab-2_7_0/system.dic.zst");
    let vap_path = Path::new(
        "/mnt/thpdoc/dev_support/oss-dicts/vaporetto-bccwj-suw_c1.0/bccwj-suw_c1.0/bccwj-suw_c1.0.model.zst",
    );
    assert!(vib_path.exists(), "required vibrato IPADIC missing");
    assert!(vap_path.exists(), "required vaporetto model missing");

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

    let bytes = "決定論的データタガーはRustとPDF解析を活用し、原本バイト位置を保持します。".as_bytes();
    let limits = ResourceLimits::default();
    let vib_obs = run_isolated_slice(&vib, bytes, &limits);
    let vap_obs = run_isolated_slice(&vap, bytes, &limits);

    let vib_set: BTreeSet<&str> = vib_obs.spans.iter().map(|(s, _)| s.as_str()).collect();
    let vap_set: BTreeSet<&str> = vap_obs.spans.iter().map(|(s, _)| s.as_str()).collect();
    let union_set: BTreeSet<&str> = vib_set.union(&vap_set).copied().collect();

    let key_terms = ["データ", "Rust", "PDF", "原本", "バイト", "位置"];
    let vib_missing: Vec<&str> = key_terms.iter().copied().filter(|t| !vib_set.contains(t)).collect();
    let vap_missing: Vec<&str> = key_terms.iter().copied().filter(|t| !vap_set.contains(t)).collect();
    let union_missing: Vec<&str> = key_terms.iter().copied().filter(|t| !union_set.contains(t)).collect();

    println!("B012_JA_MISSING vibrato_missing={vib_missing:?} vaporetto_missing={vap_missing:?} union_missing={union_missing:?}");
    println!("B012_JA_TOKENS vibrato={:?}", vib_obs.spans.iter().map(|(s, _)| s.as_str()).collect::<Vec<_>>());
    println!("B012_JA_TOKENS vaporetto={:?}", vap_obs.spans.iter().map(|(s, _)| s.as_str()).collect::<Vec<_>>());
}
