#![forbid(unsafe_code)]

pub mod parser_contract;
pub mod adapters;
pub mod tag_quality;
pub mod pipeline;
pub mod nsfw_contract;

use std::collections::BTreeMap;
use std::fmt;
use std::io::Read;

pub const TAG_PAIR_BYTES: usize = 8;

/// Canonical tag identity. Tagger only consumes existing IDs; it never allocates them.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TagPair {
    pub group_id: u32,
    pub tag_id: u32,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct DictionaryVersion {
    pub namespace: String,
    pub generation: u64,
    pub revision: String,
}

impl DictionaryVersion {
    pub fn new(namespace: impl Into<String>, generation: u64, revision: impl Into<String>) -> Self {
        Self {
            namespace: namespace.into(),
            generation,
            revision: revision.into(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DictionaryEntry {
    pub version: DictionaryVersion,
    pub tag: TagPair,
    pub labels: Vec<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VocabularyError {
    EmptyVocabulary,
    DuplicateTag,
    EmptyLabel,
    AmbiguousLabel,
    EntryVersionMismatch,
}

/// An immutable, already-authorized projection of a Tag Dictionary.
///
/// It is intentionally not a persistence or authority API. IDs and dictionary
/// entries must be supplied by the caller; this type never creates either.
#[derive(Clone, Debug)]
pub struct Vocabulary {
    version: DictionaryVersion,
    names: BTreeMap<String, TagPair>,
}

impl Vocabulary {
    pub fn new(
        version: DictionaryVersion,
        entries: impl IntoIterator<Item = DictionaryEntry>,
    ) -> Result<Self, VocabularyError> {
        let mut names = BTreeMap::new();
        let mut tags = BTreeMap::new();
        let mut entry_count = 0usize;

        for entry in entries {
            entry_count += 1;
            if entry.version != version {
                return Err(VocabularyError::EntryVersionMismatch);
            }
            if tags.insert(entry.tag, ()).is_some() {
                return Err(VocabularyError::DuplicateTag);
            }
            if entry.labels.is_empty() {
                return Err(VocabularyError::EmptyLabel);
            }
            for label in entry.labels {
                let normalized = normalize_label(&label);
                if normalized.is_empty() {
                    return Err(VocabularyError::EmptyLabel);
                }
                if let Some(previous) = names.insert(normalized, entry.tag) {
                    if previous != entry.tag {
                        return Err(VocabularyError::AmbiguousLabel);
                    }
                }
            }
        }

        if entry_count == 0 {
            return Err(VocabularyError::EmptyVocabulary);
        }
        Ok(Self { version, names })
    }

    pub fn version(&self) -> &DictionaryVersion {
        &self.version
    }

    pub fn resolve(&self, label: &str) -> Option<TagPair> {
        self.names.get(&normalize_label(label)).copied()
    }
}

/// Normalization is for lookup only. It never allocates a new tag ID.
pub fn normalize_label(label: &str) -> String {
    let mut normalized = String::new();
    let mut separator = false;
    for ch in label.chars() {
        if ch.is_whitespace() || ch == '_' || ch == '-' {
            separator = !normalized.is_empty();
            continue;
        }
        if separator {
            normalized.push(' ');
            separator = false;
        }
        for lower in ch.to_lowercase() {
            normalized.push(lower);
        }
    }
    normalized
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ByteRange {
    pub offset: u64,
    pub length: u64,
}

impl ByteRange {
    fn new(offset: usize, length: usize) -> Self {
        Self {
            offset: offset as u64,
            length: length as u64,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceAnchor {
    pub source_id: String,
    pub offset: u64,
    pub length: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceEvidence {
    pub object_id: Option<u64>,
    pub anchor: SourceAnchor,
    pub expected_hash: Option<[u8; 32]>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ObservationEvidence {
    pub object_id: Option<u64>,
    pub anchor: SourceAnchor,
    pub content_hash: [u8; 32],
    pub byte_len: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AnalysisKind {
    Data,
    Image,
    Video,
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DetectedFormat {
    Json,
    Png,
    Jpeg,
    Mp4,
    Sqlite,
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DetectionState {
    Confirmed,
    Unknown,
    MalformedKnownFormat,
    UnsupportedClassification,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConfirmedAttribute {
    pub name: String,
    pub value: String,
    pub evidence: ByteRange,
    pub rule: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ObservedLabel {
    pub value: String,
    pub evidence: ByteRange,
    pub rule: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Observation {
    pub evidence: ObservationEvidence,
    pub analysis_kind: AnalysisKind,
    pub format: DetectedFormat,
    pub state: DetectionState,
    pub attributes: Vec<ConfirmedAttribute>,
    pub labels: Vec<ObservedLabel>,
}

impl Observation {
    pub fn is_confirmed(&self) -> bool {
        self.state == DetectionState::Confirmed
    }
}

#[derive(Debug)]
pub enum InspectionError {
    Io(String),
    AnchorLengthMismatch {
        expected: u64,
        actual: u64,
    },
    HashMismatch {
        expected: [u8; 32],
        actual: [u8; 32],
    },
}

impl fmt::Display for InspectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(message) => write!(f, "input read failed: {message}"),
            Self::AnchorLengthMismatch { expected, actual } => {
                write!(
                    f,
                    "source anchor length mismatch: expected {expected}, actual {actual}"
                )
            }
            Self::HashMismatch { .. } => write!(f, "source hash mismatch"),
        }
    }
}

impl std::error::Error for InspectionError {}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NoopReason {
    UnknownFormat,
    MalformedKnownFormat,
    UnsupportedClassification,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MatchedLabel {
    pub value: String,
    pub evidence: ByteRange,
    pub rule: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TagCandidate {
    pub tag: TagPair,
    pub dictionary_version: DictionaryVersion,
    pub source: ObservationEvidence,
    pub matched_labels: Vec<MatchedLabel>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProposalStatus {
    Candidates,
    Noop(NoopReason),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProposalSet {
    pub status: ProposalStatus,
    pub dictionary_version: DictionaryVersion,
    pub candidates: Vec<TagCandidate>,
    pub unknown_labels: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProposalError {
    DictionaryVersionMismatch {
        expected: DictionaryVersion,
        supplied: DictionaryVersion,
    },
}

pub struct Tagger {
    vocabulary: Vocabulary,
}

impl Tagger {
    pub fn new(vocabulary: Vocabulary) -> Self {
        Self { vocabulary }
    }

    /// Resolve labels from confirmed deterministic observations only.
    ///
    /// There is no confidence threshold and no max-tags truncation here:
    /// confirmed attributes are not discarded by a semantic-model policy.
    /// Unknown labels remain unknown and never allocate IDs.
    pub fn propose(
        &self,
        observation: &Observation,
        supplied_version: DictionaryVersion,
    ) -> Result<ProposalSet, ProposalError> {
        if supplied_version != *self.vocabulary.version() {
            return Err(ProposalError::DictionaryVersionMismatch {
                expected: self.vocabulary.version().clone(),
                supplied: supplied_version,
            });
        }

        if !observation.is_confirmed() {
            let reason = match observation.state {
                DetectionState::Unknown => NoopReason::UnknownFormat,
                DetectionState::MalformedKnownFormat => NoopReason::MalformedKnownFormat,
                DetectionState::UnsupportedClassification => NoopReason::UnsupportedClassification,
                DetectionState::Confirmed => {
                    unreachable!("confirmed observations are handled above")
                }
            };
            return Ok(ProposalSet {
                status: ProposalStatus::Noop(reason),
                dictionary_version: supplied_version,
                candidates: Vec::new(),
                unknown_labels: 0,
            });
        }

        let mut matches: BTreeMap<TagPair, Vec<MatchedLabel>> = BTreeMap::new();
        let mut unknown_labels = 0usize;
        for label in &observation.labels {
            let Some(tag) = self.vocabulary.resolve(&label.value) else {
                unknown_labels += 1;
                continue;
            };
            matches.entry(tag).or_default().push(MatchedLabel {
                value: label.value.clone(),
                evidence: label.evidence.clone(),
                rule: label.rule.clone(),
            });
        }

        let candidates = matches
            .into_iter()
            .map(|(tag, mut matched_labels)| {
                matched_labels.sort_by(|a, b| {
                    a.value
                        .cmp(&b.value)
                        .then_with(|| a.evidence.offset.cmp(&b.evidence.offset))
                        .then_with(|| a.rule.cmp(&b.rule))
                });
                TagCandidate {
                    tag,
                    dictionary_version: supplied_version.clone(),
                    source: observation.evidence.clone(),
                    matched_labels,
                }
            })
            .collect();

        Ok(ProposalSet {
            status: ProposalStatus::Candidates,
            dictionary_version: supplied_version,
            candidates,
            unknown_labels,
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuthorityReadback {
    pub object_id: u64,
    pub content_hash: [u8; 32],
    pub tag_pairs: Vec<TagPair>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReadbackError {
    MissingObjectId,
    ObjectIdMismatch,
    HashMismatch,
}

/// Connection-point verification only. It does not access or mutate COSM-OS/DB.
pub fn verify_readback(
    source: &ObservationEvidence,
    readback: &AuthorityReadback,
) -> Result<(), ReadbackError> {
    let Some(expected_object_id) = source.object_id else {
        return Err(ReadbackError::MissingObjectId);
    };
    if expected_object_id != readback.object_id {
        return Err(ReadbackError::ObjectIdMismatch);
    }
    if source.content_hash != readback.content_hash {
        return Err(ReadbackError::HashMismatch);
    }
    Ok(())
}

pub trait AuthorityReadbackProvider {
    type Error;

    fn readback(&self, object_id: u64) -> Result<AuthorityReadback, Self::Error>;
}

pub fn inspect_reader<R: Read>(
    mut reader: R,
    evidence: SourceEvidence,
) -> Result<Observation, InspectionError> {
    let mut bytes = Vec::new();
    reader
        .read_to_end(&mut bytes)
        .map_err(|error| InspectionError::Io(error.to_string()))?;
    inspect_bytes(&bytes, evidence)
}

pub fn inspect_bytes(
    bytes: &[u8],
    evidence: SourceEvidence,
) -> Result<Observation, InspectionError> {
    if evidence.anchor.length != bytes.len() as u64 {
        return Err(InspectionError::AnchorLengthMismatch {
            expected: evidence.anchor.length,
            actual: bytes.len() as u64,
        });
    }
    let content_hash = sha256(bytes);
    if let Some(expected) = evidence.expected_hash {
        if expected != content_hash {
            return Err(InspectionError::HashMismatch {
                expected,
                actual: content_hash,
            });
        }
    }

    let base_evidence = ObservationEvidence {
        object_id: evidence.object_id,
        anchor: evidence.anchor,
        content_hash,
        byte_len: bytes.len() as u64,
    };
    let parsed = parse_bytes(bytes);
    Ok(Observation {
        evidence: base_evidence,
        analysis_kind: parsed.analysis_kind,
        format: parsed.format,
        state: parsed.state,
        attributes: parsed.attributes,
        labels: parsed.labels,
    })
}

struct ParsedObservation {
    analysis_kind: AnalysisKind,
    format: DetectedFormat,
    state: DetectionState,
    attributes: Vec<ConfirmedAttribute>,
    labels: Vec<ObservedLabel>,
}

impl ParsedObservation {
    fn unknown() -> Self {
        Self {
            analysis_kind: AnalysisKind::Unknown,
            format: DetectedFormat::Unknown,
            state: DetectionState::Unknown,
            attributes: Vec::new(),
            labels: Vec::new(),
        }
    }

    fn malformed(format: DetectedFormat, rule: &str) -> Self {
        Self {
            analysis_kind: AnalysisKind::Unknown,
            format,
            state: DetectionState::MalformedKnownFormat,
            attributes: vec![ConfirmedAttribute {
                name: "format".into(),
                value: format_name(format).into(),
                evidence: ByteRange::new(0, 0),
                rule: rule.into(),
            }],
            labels: Vec::new(),
        }
    }
}

fn parse_bytes(bytes: &[u8]) -> ParsedObservation {
    if bytes.starts_with(PNG_SIGNATURE) {
        return match parse_png(bytes) {
            Ok(parsed) => parsed,
            Err(()) => ParsedObservation::malformed(DetectedFormat::Png, "png-structure-invalid"),
        };
    }
    if bytes.starts_with(&[0xff, 0xd8]) {
        return match parse_jpeg(bytes) {
            Ok(parsed) => parsed,
            Err(()) => ParsedObservation::malformed(DetectedFormat::Jpeg, "jpeg-structure-invalid"),
        };
    }
    if bytes.starts_with(b"SQLite format 3\0") {
        return match parse_sqlite(bytes) {
            Ok(parsed) => parsed,
            Err(()) => {
                ParsedObservation::malformed(DetectedFormat::Sqlite, "sqlite-header-invalid")
            }
        };
    }
    if bytes.len() >= 8 && &bytes[4..8] == b"ftyp" {
        return match parse_mp4(bytes) {
            Ok(parsed) => parsed,
            Err(()) => {
                ParsedObservation::malformed(DetectedFormat::Mp4, "mp4-box-structure-invalid")
            }
        };
    }
    if is_json(bytes) {
        return ParsedObservation {
            analysis_kind: AnalysisKind::Data,
            format: DetectedFormat::Json,
            state: DetectionState::Confirmed,
            attributes: vec![ConfirmedAttribute {
                name: "format".into(),
                value: "json".into(),
                evidence: ByteRange::new(0, bytes.len()),
                rule: "json-syntax-valid".into(),
            }],
            labels: vec![
                label("kind:data", 0, bytes.len(), "json-syntax-valid"),
                label("format:json", 0, bytes.len(), "json-syntax-valid"),
                label("json:valid", 0, bytes.len(), "json-syntax-valid"),
            ],
        };
    }
    ParsedObservation::unknown()
}

const PNG_SIGNATURE: &[u8; 8] = b"\x89PNG\r\n\x1a\n";

fn parse_png(bytes: &[u8]) -> Result<ParsedObservation, ()> {
    let mut position = PNG_SIGNATURE.len();
    let mut seen_ihdr = false;
    let mut seen_iend = false;
    let mut labels = vec![label("kind:image", 0, 8, "png-signature+ihdr")];
    let mut attributes = Vec::new();

    while position < bytes.len() {
        if bytes.len() - position < 12 {
            return Err(());
        }
        let chunk_start = position;
        let length = read_u32_be(bytes, position).ok_or(())? as usize;
        let data_start = position.checked_add(8).ok_or(())?;
        let data_end = data_start.checked_add(length).ok_or(())?;
        let crc_end = data_end.checked_add(4).ok_or(())?;
        if crc_end > bytes.len() {
            return Err(());
        }
        let kind = &bytes[position + 4..position + 8];
        let expected_crc = read_u32_be(bytes, data_end).ok_or(())?;
        if crc32(&bytes[position + 4..data_end]) != expected_crc {
            return Err(());
        }

        if !seen_ihdr && kind != b"IHDR" {
            return Err(());
        }
        if kind == b"IHDR" {
            if seen_ihdr || length != 13 {
                return Err(());
            }
            let width = read_u32_be(bytes, data_start).ok_or(())?;
            let height = read_u32_be(bytes, data_start + 4).ok_or(())?;
            if width == 0 || height == 0 {
                return Err(());
            }
            seen_ihdr = true;
            attributes.push(ConfirmedAttribute {
                name: "width".into(),
                value: width.to_string(),
                evidence: ByteRange::new(data_start, 4),
                rule: "png-ihdr".into(),
            });
            attributes.push(ConfirmedAttribute {
                name: "height".into(),
                value: height.to_string(),
                evidence: ByteRange::new(data_start + 4, 4),
                rule: "png-ihdr".into(),
            });
        } else if kind == b"IEND" {
            if length != 0 || !seen_ihdr {
                return Err(());
            }
            seen_iend = true;
        }

        position = crc_end;
        if seen_iend {
            break;
        }
        if chunk_start == position {
            return Err(());
        }
    }

    if !seen_ihdr || !seen_iend || position != bytes.len() {
        return Err(());
    }
    labels.push(label("format:png", 0, 8, "png-signature+ihdr"));
    Ok(ParsedObservation {
        analysis_kind: AnalysisKind::Image,
        format: DetectedFormat::Png,
        state: DetectionState::Confirmed,
        attributes,
        labels,
    })
}

fn parse_jpeg(bytes: &[u8]) -> Result<ParsedObservation, ()> {
    let mut position = 2usize;
    let mut saw_sof = false;
    let mut saw_eoi = false;
    let mut has_exif = false;
    let mut attributes = Vec::new();
    while position < bytes.len() {
        if bytes[position] != 0xff {
            position += 1;
            continue;
        }
        while position < bytes.len() && bytes[position] == 0xff {
            position += 1;
        }
        if position >= bytes.len() {
            return Err(());
        }
        let marker = bytes[position];
        position += 1;
        if marker == 0xd9 {
            saw_eoi = true;
            break;
        }
        if marker == 0xd8 || marker == 0x01 || (0xd0..=0xd7).contains(&marker) {
            continue;
        }
        if position + 2 > bytes.len() {
            return Err(());
        }
        let length = u16::from_be_bytes([bytes[position], bytes[position + 1]]) as usize;
        if length < 2 || position + length > bytes.len() {
            return Err(());
        }
        let payload_start = position + 2;
        let payload_end = position + length;
        let payload = &bytes[payload_start..payload_end];
        if marker == 0xe1 && payload.starts_with(b"Exif\0\0") {
            has_exif = true;
            attributes.push(ConfirmedAttribute {
                name: "metadata".into(),
                value: "exif".into(),
                evidence: ByteRange::new(payload_start, 6),
                rule: "jpeg-app1-exif".into(),
            });
        }
        if is_jpeg_sof(marker) {
            if payload.len() < 6 {
                return Err(());
            }
            let height = u16::from_be_bytes([payload[1], payload[2]]);
            let width = u16::from_be_bytes([payload[3], payload[4]]);
            if width == 0 || height == 0 {
                return Err(());
            }
            saw_sof = true;
            attributes.push(ConfirmedAttribute {
                name: "width".into(),
                value: width.to_string(),
                evidence: ByteRange::new(payload_start + 3, 2),
                rule: "jpeg-sof".into(),
            });
            attributes.push(ConfirmedAttribute {
                name: "height".into(),
                value: height.to_string(),
                evidence: ByteRange::new(payload_start + 1, 2),
                rule: "jpeg-sof".into(),
            });
        }
        position = payload_end;
    }
    if !saw_sof || !saw_eoi {
        return Err(());
    }
    let mut labels = vec![
        label("kind:image", 0, 2, "jpeg-soi+sof"),
        label("format:jpeg", 0, 2, "jpeg-soi+sof"),
    ];
    if has_exif {
        labels.push(label(
            "metadata:exif",
            2,
            bytes.len().saturating_sub(2),
            "jpeg-app1-exif",
        ));
    }
    Ok(ParsedObservation {
        analysis_kind: AnalysisKind::Image,
        format: DetectedFormat::Jpeg,
        state: DetectionState::Confirmed,
        attributes,
        labels,
    })
}

fn is_jpeg_sof(marker: u8) -> bool {
    matches!(marker, 0xc0..=0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf)
}

fn parse_sqlite(bytes: &[u8]) -> Result<ParsedObservation, ()> {
    if bytes.len() < 100 || !bytes.starts_with(b"SQLite format 3\0") {
        return Err(());
    }
    let page_size_raw = u16::from_be_bytes([bytes[16], bytes[17]]);
    let page_size = if page_size_raw == 1 {
        65_536u32
    } else {
        page_size_raw as u32
    };
    if !(512..=32_768).contains(&page_size) && page_size != 65_536 {
        return Err(());
    }
    if !page_size.is_power_of_two() {
        return Err(());
    }
    if !matches!(bytes[18], 1 | 2) || !matches!(bytes[19], 1 | 2) {
        return Err(());
    }
    if bytes[20] as u32 >= page_size {
        return Err(());
    }
    if !matches!(bytes[56], 1..=3) {
        return Err(());
    }
    Ok(ParsedObservation {
        analysis_kind: AnalysisKind::Data,
        format: DetectedFormat::Sqlite,
        state: DetectionState::Confirmed,
        attributes: vec![ConfirmedAttribute {
            name: "page_size".into(),
            value: page_size.to_string(),
            evidence: ByteRange::new(16, 2),
            rule: "sqlite-header".into(),
        }],
        labels: vec![
            label("kind:data", 0, 16, "sqlite-header"),
            label("format:sqlite", 0, 16, "sqlite-header"),
        ],
    })
}

fn parse_mp4(bytes: &[u8]) -> Result<ParsedObservation, ()> {
    let mut position = 0usize;
    let mut saw_ftyp = false;
    let mut saw_moov = false;
    let mut video_tracks = 0u32;
    let mut audio_tracks = 0u32;
    while position < bytes.len() {
        let (end, kind, payload_start, payload_end) = read_box(bytes, position, bytes.len())?;
        if position == 0 && kind != *b"ftyp" {
            return Err(());
        }
        if kind == *b"ftyp" {
            if payload_end - payload_start < 8 {
                return Err(());
            }
            saw_ftyp = true;
        } else if kind == *b"moov" {
            saw_moov = true;
            let (video, audio) = scan_handlers(&bytes[payload_start..payload_end])?;
            video_tracks = video_tracks.saturating_add(video);
            audio_tracks = audio_tracks.saturating_add(audio);
        }
        position = end;
    }
    if !saw_ftyp || !saw_moov {
        return Err(());
    }
    if video_tracks == 0 && audio_tracks > 0 {
        return Ok(ParsedObservation {
            analysis_kind: AnalysisKind::Unknown,
            format: DetectedFormat::Mp4,
            state: DetectionState::UnsupportedClassification,
            attributes: vec![ConfirmedAttribute {
                name: "audio_tracks".into(),
                value: audio_tracks.to_string(),
                evidence: ByteRange::new(0, bytes.len()),
                rule: "mp4-hdlr-soun-audio-only-unresolved".into(),
            }],
            labels: vec![
                label("format:mp4", 0, 8, "mp4-ftyp"),
                label("track:audio", 0, bytes.len(), "mp4-hdlr-soun"),
            ],
        });
    }
    if video_tracks == 0 {
        return Err(());
    }
    let mut labels = vec![
        label("kind:video", 0, 8, "mp4-ftyp+moov+video-track"),
        label("format:mp4", 0, 8, "mp4-ftyp"),
        label("track:video", 0, bytes.len(), "mp4-hdlr-vide"),
    ];
    if audio_tracks > 0 {
        labels.push(label("track:audio", 0, bytes.len(), "mp4-hdlr-soun"));
    }
    Ok(ParsedObservation {
        analysis_kind: AnalysisKind::Video,
        format: DetectedFormat::Mp4,
        state: DetectionState::Confirmed,
        attributes: vec![
            ConfirmedAttribute {
                name: "video_tracks".into(),
                value: video_tracks.to_string(),
                evidence: ByteRange::new(0, bytes.len()),
                rule: "mp4-hdlr-vide".into(),
            },
            ConfirmedAttribute {
                name: "audio_tracks".into(),
                value: audio_tracks.to_string(),
                evidence: ByteRange::new(0, bytes.len()),
                rule: "mp4-hdlr-soun".into(),
            },
        ],
        labels,
    })
}

fn scan_handlers(bytes: &[u8]) -> Result<(u32, u32), ()> {
    let mut position = 0usize;
    let mut video = 0u32;
    let mut audio = 0u32;
    while position < bytes.len() {
        let (end, kind, payload_start, payload_end) = read_box(bytes, position, bytes.len())?;
        if kind == *b"hdlr" {
            let payload = &bytes[payload_start..payload_end];
            if payload.len() < 12 {
                return Err(());
            }
            match &payload[8..12] {
                b"vide" => video = video.saturating_add(1),
                b"soun" => audio = audio.saturating_add(1),
                _ => {}
            }
        }
        if kind == *b"trak" || kind == *b"mdia" || kind == *b"minf" || kind == *b"stbl" {
            let (nested_video, nested_audio) = scan_handlers(&bytes[payload_start..payload_end])?;
            video = video.saturating_add(nested_video);
            audio = audio.saturating_add(nested_audio);
        }
        position = end;
    }
    Ok((video, audio))
}

fn read_box(
    bytes: &[u8],
    position: usize,
    limit: usize,
) -> Result<(usize, [u8; 4], usize, usize), ()> {
    if position + 8 > limit || limit > bytes.len() {
        return Err(());
    }
    let size = read_u32_be(bytes, position).ok_or(())? as u64;
    let mut header = 8usize;
    let full_size = if size == 1 {
        if position + 16 > limit {
            return Err(());
        }
        header = 16;
        read_u64_be(bytes, position + 8).ok_or(())?
    } else if size == 0 {
        (limit - position) as u64
    } else {
        size
    };
    if full_size < header as u64 {
        return Err(());
    }
    let end = position.checked_add(full_size as usize).ok_or(())?;
    if end > limit {
        return Err(());
    }
    let kind = [
        bytes[position + 4],
        bytes[position + 5],
        bytes[position + 6],
        bytes[position + 7],
    ];
    Ok((end, kind, position + header, end))
}

fn is_json(bytes: &[u8]) -> bool {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return false;
    };
    JsonParser::new(text.as_bytes()).parse_document()
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    position: usize,
}

impl<'a> JsonParser<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, position: 0 }
    }

    fn parse_document(mut self) -> bool {
        self.skip_whitespace();
        if !self.parse_value(0) {
            return false;
        }
        self.skip_whitespace();
        self.position == self.bytes.len()
    }

    fn parse_value(&mut self, depth: usize) -> bool {
        if depth > 256 {
            return false;
        }
        self.skip_whitespace();
        match self.bytes.get(self.position).copied() {
            Some(b'{') => self.parse_object(depth + 1),
            Some(b'[') => self.parse_array(depth + 1),
            Some(b'"') => self.parse_string(),
            Some(b't') => self.consume_literal(b"true"),
            Some(b'f') => self.consume_literal(b"false"),
            Some(b'n') => self.consume_literal(b"null"),
            Some(b'-' | b'0'..=b'9') => self.parse_number(),
            _ => false,
        }
    }

    fn parse_object(&mut self, depth: usize) -> bool {
        self.position += 1;
        self.skip_whitespace();
        if self.consume_if(b'}') {
            return true;
        }
        loop {
            self.skip_whitespace();
            if !self.parse_string() {
                return false;
            }
            self.skip_whitespace();
            if !self.consume_if(b':') || !self.parse_value(depth) {
                return false;
            }
            self.skip_whitespace();
            if self.consume_if(b'}') {
                return true;
            }
            if !self.consume_if(b',') {
                return false;
            }
        }
    }

    fn parse_array(&mut self, depth: usize) -> bool {
        self.position += 1;
        self.skip_whitespace();
        if self.consume_if(b']') {
            return true;
        }
        loop {
            if !self.parse_value(depth) {
                return false;
            }
            self.skip_whitespace();
            if self.consume_if(b']') {
                return true;
            }
            if !self.consume_if(b',') {
                return false;
            }
        }
    }

    fn parse_string(&mut self) -> bool {
        if !self.consume_if(b'"') {
            return false;
        }
        while let Some(byte) = self.bytes.get(self.position).copied() {
            self.position += 1;
            match byte {
                b'"' => return true,
                b'\\' => {
                    let Some(escape) = self.bytes.get(self.position).copied() else {
                        return false;
                    };
                    self.position += 1;
                    if escape == b'u' {
                        for _ in 0..4 {
                            let Some(hex) = self.bytes.get(self.position).copied() else {
                                return false;
                            };
                            if !hex.is_ascii_hexdigit() {
                                return false;
                            }
                            self.position += 1;
                        }
                    } else if !matches!(
                        escape,
                        b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't'
                    ) {
                        return false;
                    }
                }
                0x00..=0x1f => return false,
                _ => {}
            }
        }
        false
    }

    fn parse_number(&mut self) -> bool {
        let start = self.position;
        self.consume_if(b'-');
        match self.bytes.get(self.position).copied() {
            Some(b'0') => self.position += 1,
            Some(b'1'..=b'9') => {
                self.position += 1;
                while matches!(self.bytes.get(self.position), Some(b'0'..=b'9')) {
                    self.position += 1;
                }
            }
            _ => return false,
        }
        if self.consume_if(b'.') {
            let fraction_start = self.position;
            while matches!(self.bytes.get(self.position), Some(b'0'..=b'9')) {
                self.position += 1;
            }
            if fraction_start == self.position {
                return false;
            }
        }
        if matches!(self.bytes.get(self.position), Some(b'e' | b'E')) {
            self.position += 1;
            self.consume_if(b'+');
            self.consume_if(b'-');
            let exponent_start = self.position;
            while matches!(self.bytes.get(self.position), Some(b'0'..=b'9')) {
                self.position += 1;
            }
            if exponent_start == self.position {
                return false;
            }
        }
        self.position > start
    }

    fn consume_literal(&mut self, literal: &[u8]) -> bool {
        if self.bytes.get(self.position..self.position + literal.len()) == Some(literal) {
            self.position += literal.len();
            true
        } else {
            false
        }
    }

    fn consume_if(&mut self, expected: u8) -> bool {
        if self.bytes.get(self.position).copied() == Some(expected) {
            self.position += 1;
            true
        } else {
            false
        }
    }

    fn skip_whitespace(&mut self) {
        while matches!(
            self.bytes.get(self.position),
            Some(b' ' | b'\n' | b'\r' | b'\t')
        ) {
            self.position += 1;
        }
    }
}

fn label(value: &str, offset: usize, length: usize, rule: &str) -> ObservedLabel {
    ObservedLabel {
        value: value.into(),
        evidence: ByteRange::new(offset, length),
        rule: rule.into(),
    }
}

fn format_name(format: DetectedFormat) -> &'static str {
    match format {
        DetectedFormat::Json => "json",
        DetectedFormat::Png => "png",
        DetectedFormat::Jpeg => "jpeg",
        DetectedFormat::Mp4 => "mp4",
        DetectedFormat::Sqlite => "sqlite",
        DetectedFormat::Unknown => "unknown",
    }
}

fn read_u32_be(bytes: &[u8], offset: usize) -> Option<u32> {
    let value = bytes.get(offset..offset + 4)?;
    Some(u32::from_be_bytes([value[0], value[1], value[2], value[3]]))
}

fn read_u64_be(bytes: &[u8], offset: usize) -> Option<u64> {
    let value = bytes.get(offset..offset + 8)?;
    Some(u64::from_be_bytes([
        value[0], value[1], value[2], value[3], value[4], value[5], value[6], value[7],
    ]))
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for byte in bytes {
        crc ^= *byte as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xedb8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

pub fn sha256(bytes: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a_2f98,
        0x7137_4491,
        0xb5c0_fbcf,
        0xe9b5_dba5,
        0x3956_c25b,
        0x59f1_11f1,
        0x923f_82a4,
        0xab1c_5ed5,
        0xd807_aa98,
        0x1283_5b01,
        0x2431_85be,
        0x550c_7dc3,
        0x72be_5d74,
        0x80de_b1fe,
        0x9bdc_06a7,
        0xc19b_f174,
        0xe49b_69c1,
        0xefbe_4786,
        0x0fc1_9dc6,
        0x240c_a1cc,
        0x2de9_2c6f,
        0x4a74_84aa,
        0x5cb0_a9dc,
        0x76f9_88da,
        0x983e_5152,
        0xa831_c66d,
        0xb003_27c8,
        0xbf59_7fc7,
        0xc6e0_0bf3,
        0xd5a7_9147,
        0x06ca_6351,
        0x1429_2967,
        0x27b7_0a85,
        0x2e1b_2138,
        0x4d2c_6dfc,
        0x5338_0d13,
        0x650a_7354,
        0x766a_0abb,
        0x81c2_c92e,
        0x9272_2c85,
        0xa2bf_e8a1,
        0xa81a_664b,
        0xc24b_8b70,
        0xc76c_51a3,
        0xd192_e819,
        0xd699_0624,
        0xf40e_3585,
        0x106a_a070,
        0x19a4_c116,
        0x1e37_6c08,
        0x2748_774c,
        0x34b0_bcb5,
        0x391c_0cb3,
        0x4ed8_aa4a,
        0x5b9c_ca4f,
        0x682e_6ff3,
        0x748f_82ee,
        0x78a5_636f,
        0x84c8_7814,
        0x8cc7_0208,
        0x90be_fffa,
        0xa450_6ceb,
        0xbef9_a3f7,
        0xc671_78f2,
    ];
    let mut state: [u32; 8] = [
        0x6a09_e667,
        0xbb67_ae85,
        0x3c6e_f372,
        0xa54f_f53a,
        0x510e_527f,
        0x9b05_688c,
        0x1f83_d9ab,
        0x5be0_cd19,
    ];
    let bit_len = (bytes.len() as u128) * 8;
    let mut padded = Vec::with_capacity(bytes.len() + 72);
    padded.extend_from_slice(bytes);
    padded.push(0x80);
    while padded.len() % 64 != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&(bit_len as u64).to_be_bytes());

    for chunk in padded.chunks_exact(64) {
        let mut schedule = [0u32; 64];
        for (index, word) in schedule[..16].iter_mut().enumerate() {
            let start = index * 4;
            *word = u32::from_be_bytes([
                chunk[start],
                chunk[start + 1],
                chunk[start + 2],
                chunk[start + 3],
            ]);
        }
        for index in 16..64 {
            let s0 = schedule[index - 15].rotate_right(7)
                ^ schedule[index - 15].rotate_right(18)
                ^ (schedule[index - 15] >> 3);
            let s1 = schedule[index - 2].rotate_right(17)
                ^ schedule[index - 2].rotate_right(19)
                ^ (schedule[index - 2] >> 10);
            schedule[index] = schedule[index - 16]
                .wrapping_add(s0)
                .wrapping_add(schedule[index - 7])
                .wrapping_add(s1);
        }
        let mut working: [u32; 8] = state;
        for index in 0..64 {
            let s1 = working[4].rotate_right(6)
                ^ working[4].rotate_right(11)
                ^ working[4].rotate_right(25);
            let choose = (working[4] & working[5]) ^ ((!working[4]) & working[6]);
            let temp1 = working[7]
                .wrapping_add(s1)
                .wrapping_add(choose)
                .wrapping_add(K[index])
                .wrapping_add(schedule[index]);
            let s0 = working[0].rotate_right(2)
                ^ working[0].rotate_right(13)
                ^ working[0].rotate_right(22);
            let majority =
                (working[0] & working[1]) ^ (working[0] & working[2]) ^ (working[1] & working[2]);
            let temp2 = s0.wrapping_add(majority);
            working = [
                temp1.wrapping_add(temp2),
                working[0],
                working[1],
                working[2],
                working[3].wrapping_add(temp1),
                working[4],
                working[5],
                working[6],
            ];
        }
        for index in 0..8 {
            state[index] = state[index].wrapping_add(working[index]);
        }
    }

    let mut output = [0u8; 32];
    for (index, word) in state.iter().enumerate() {
        output[index * 4..index * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn version() -> DictionaryVersion {
        DictionaryVersion::new("test", 7, "rev-a")
    }

    fn pair(group_id: u32, tag_id: u32) -> TagPair {
        TagPair { group_id, tag_id }
    }

    fn source(bytes: &[u8], object_id: Option<u64>) -> SourceEvidence {
        SourceEvidence {
            object_id,
            anchor: SourceAnchor {
                source_id: "fixture".into(),
                offset: 0,
                length: bytes.len() as u64,
            },
            expected_hash: None,
        }
    }

    fn tagger() -> Tagger {
        let dictionary_version = version();
        let vocabulary = Vocabulary::new(
            dictionary_version.clone(),
            [
                DictionaryEntry {
                    version: dictionary_version.clone(),
                    tag: pair(1, 1),
                    labels: vec!["kind:data".into(), "data_kind".into()],
                },
                DictionaryEntry {
                    version: dictionary_version.clone(),
                    tag: pair(1, 2),
                    labels: vec!["format:json".into()],
                },
                DictionaryEntry {
                    version: dictionary_version.clone(),
                    tag: pair(1, 3),
                    labels: vec!["format:png".into()],
                },
            ],
        )
        .unwrap();
        Tagger::new(vocabulary)
    }

    fn png_fixture() -> Vec<u8> {
        let mut bytes = PNG_SIGNATURE.to_vec();
        append_png_chunk(
            &mut bytes,
            b"IHDR",
            &[0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 0],
        );
        append_png_chunk(&mut bytes, b"IEND", &[]);
        bytes
    }

    fn append_png_chunk(bytes: &mut Vec<u8>, kind: &[u8; 4], payload: &[u8]) {
        bytes.extend_from_slice(&(payload.len() as u32).to_be_bytes());
        bytes.extend_from_slice(kind);
        bytes.extend_from_slice(payload);
        bytes.extend_from_slice(&crc32(&[kind.as_slice(), payload].concat()).to_be_bytes());
    }

    fn mp4_fixture(video: bool, audio: bool) -> Vec<u8> {
        fn box_bytes(kind: &[u8; 4], payload: &[u8]) -> Vec<u8> {
            let mut result = Vec::new();
            result.extend_from_slice(&((payload.len() + 8) as u32).to_be_bytes());
            result.extend_from_slice(kind);
            result.extend_from_slice(payload);
            result
        }
        let mut ftyp_payload = b"isom".to_vec();
        ftyp_payload.extend_from_slice(&0u32.to_be_bytes());
        ftyp_payload.extend_from_slice(b"isom");
        let mut moov_payload = Vec::new();
        for handler in [
            if video { Some(*b"vide") } else { None },
            if audio { Some(*b"soun") } else { None },
        ]
        .into_iter()
        .flatten()
        {
            let mut hdlr_payload = vec![0u8; 12];
            hdlr_payload[8..12].copy_from_slice(&handler);
            let hdlr = box_bytes(b"hdlr", &hdlr_payload);
            let mdia = box_bytes(b"mdia", &hdlr);
            moov_payload.extend_from_slice(&box_bytes(b"trak", &mdia));
        }
        [
            box_bytes(b"ftyp", &ftyp_payload),
            box_bytes(b"moov", &moov_payload),
        ]
        .concat()
    }

    #[test]
    fn tag_pair_is_exactly_eight_bytes() {
        assert_eq!(std::mem::size_of::<TagPair>(), TAG_PAIR_BYTES);
    }

    #[test]
    fn aliases_resolve_to_existing_id_without_allocation() {
        let dictionary_version = version();
        let vocabulary = Vocabulary::new(
            dictionary_version,
            [DictionaryEntry {
                version: version(),
                tag: pair(10, 20),
                labels: vec!["Blue Sky".into(), "azure_sky".into()],
            }],
        )
        .unwrap();
        assert_eq!(vocabulary.resolve(" AZURE-SKY "), Some(pair(10, 20)));
    }

    #[test]
    fn collisions_are_rejected_not_resolved_arbitrarily() {
        let result = Vocabulary::new(
            version(),
            [
                DictionaryEntry {
                    version: version(),
                    tag: pair(1, 1),
                    labels: vec!["same_tag".into()],
                },
                DictionaryEntry {
                    version: version(),
                    tag: pair(2, 1),
                    labels: vec!["Same Tag".into()],
                },
            ],
        );
        assert!(matches!(result, Err(VocabularyError::AmbiguousLabel)));
    }

    #[test]
    fn independent_namespaces_keep_same_spelling_separate() {
        let first_version = DictionaryVersion::new("dictionary-a", 1, "a");
        let second_version = DictionaryVersion::new("dictionary-b", 1, "b");
        let first = Vocabulary::new(
            first_version.clone(),
            [DictionaryEntry {
                version: first_version,
                tag: pair(10, 1),
                labels: vec!["same spelling".into()],
            }],
        )
        .unwrap();
        let second = Vocabulary::new(
            second_version,
            [DictionaryEntry {
                version: DictionaryVersion::new("dictionary-b", 1, "b"),
                tag: pair(20, 1),
                labels: vec!["same spelling".into()],
            }],
        )
        .unwrap();
        assert_eq!(first.resolve("same_spelling"), Some(pair(10, 1)));
        assert_eq!(second.resolve("same-spelling"), Some(pair(20, 1)));
    }

    #[test]
    fn dictionary_generation_mismatch_is_rejected() {
        let observation = inspect_bytes(b"{\"a\":1}", source(b"{\"a\":1}", Some(7))).unwrap();
        let result = tagger().propose(&observation, DictionaryVersion::new("test", 8, "rev-a"));
        assert!(matches!(
            result,
            Err(ProposalError::DictionaryVersionMismatch { .. })
        ));
    }

    #[test]
    fn json_and_dictionary_candidates_are_complete_without_max_tags() {
        let dictionary_version = version();
        let entries = (1..=4).map(|tag_id| DictionaryEntry {
            version: dictionary_version.clone(),
            tag: pair(2, tag_id),
            labels: vec![match tag_id {
                1 => "kind:data",
                2 => "format:json",
                3 => "json:valid",
                _ => "unregistered",
            }
            .into()],
        });
        let vocabulary = Vocabulary::new(
            dictionary_version.clone(),
            entries.filter(|entry| entry.tag.tag_id != 4),
        )
        .unwrap();
        let tagger = Tagger::new(vocabulary);
        let observation = inspect_bytes(b"{\"a\":1}", source(b"{\"a\":1}", Some(1))).unwrap();
        let result = tagger.propose(&observation, dictionary_version).unwrap();
        assert_eq!(
            result
                .candidates
                .iter()
                .map(|candidate| candidate.tag)
                .collect::<Vec<_>>(),
            vec![pair(2, 1), pair(2, 2), pair(2, 3)]
        );
        assert_eq!(result.unknown_labels, 0);
    }

    #[test]
    fn png_requires_internal_structure_and_ignores_extension_claims() {
        let observation = inspect_bytes(&png_fixture(), source(&png_fixture(), None)).unwrap();
        assert_eq!(observation.format, DetectedFormat::Png);
        assert_eq!(observation.analysis_kind, AnalysisKind::Image);
        let malformed = inspect_bytes(PNG_SIGNATURE, source(PNG_SIGNATURE, None)).unwrap();
        assert_eq!(malformed.state, DetectionState::MalformedKnownFormat);
        let unknown = inspect_bytes(
            b"photo.png but not an image",
            source(b"photo.png but not an image", None),
        )
        .unwrap();
        assert_eq!(unknown.state, DetectionState::Unknown);
    }

    #[test]
    fn jpeg_exif_is_detected() {
        let mut bytes = vec![0xff, 0xd8];
        let exif = b"Exif\0\0\0\0";
        bytes.extend_from_slice(&[0xff, 0xe1]);
        bytes.extend_from_slice(&((exif.len() + 2) as u16).to_be_bytes());
        bytes.extend_from_slice(exif);
        let sof = [8, 0, 1, 0, 1, 1, 0, 0];
        bytes.extend_from_slice(&[0xff, 0xc0]);
        bytes.extend_from_slice(&((sof.len() + 2) as u16).to_be_bytes());
        bytes.extend_from_slice(&sof);
        bytes.extend_from_slice(&[0xff, 0xd9]);
        let observation = inspect_bytes(&bytes, source(&bytes, None)).unwrap();
        assert_eq!(observation.format, DetectedFormat::Jpeg);
        assert!(observation
            .labels
            .iter()
            .any(|label| label.value == "metadata:exif"));
    }

    #[test]
    fn mp4_video_and_audio_tracks_are_separated() {
        let bytes = mp4_fixture(true, true);
        let observation = inspect_bytes(&bytes, source(&bytes, Some(3))).unwrap();
        assert_eq!(observation.analysis_kind, AnalysisKind::Video);
        assert!(observation
            .labels
            .iter()
            .any(|label| label.value == "track:video"));
        assert!(observation
            .labels
            .iter()
            .any(|label| label.value == "track:audio"));
        let audio_only = mp4_fixture(false, true);
        let audio_observation = inspect_bytes(&audio_only, source(&audio_only, None)).unwrap();
        assert_eq!(
            audio_observation.state,
            DetectionState::UnsupportedClassification
        );
        assert_eq!(
            tagger()
                .propose(&audio_observation, version())
                .unwrap()
                .status,
            ProposalStatus::Noop(NoopReason::UnsupportedClassification)
        );
    }

    #[test]
    fn json_sqlite_and_unknown_inputs_are_safe() {
        let json_bytes = b"{\"items\":[true,null,3.5]}";
        let json = inspect_bytes(json_bytes, source(json_bytes, None)).unwrap();
        assert_eq!(json.format, DetectedFormat::Json);
        let invalid_json_bytes = b"{\"items\":[}";
        let invalid_json =
            inspect_bytes(invalid_json_bytes, source(invalid_json_bytes, None)).unwrap();
        assert_eq!(invalid_json.state, DetectionState::Unknown);
        let mut sqlite = vec![0u8; 100];
        sqlite[..16].copy_from_slice(b"SQLite format 3\0");
        sqlite[16..18].copy_from_slice(&4096u16.to_be_bytes());
        sqlite[18] = 1;
        sqlite[19] = 1;
        sqlite[20] = 0;
        sqlite[56] = 1;
        let sqlite_observation = inspect_bytes(&sqlite, source(&sqlite, None)).unwrap();
        assert_eq!(sqlite_observation.format, DetectedFormat::Sqlite);
        let unknown_bytes = b"\x00\x01unrecognized";
        let unknown = inspect_bytes(unknown_bytes, source(unknown_bytes, None)).unwrap();
        let result = tagger().propose(&unknown, version()).unwrap();
        assert_eq!(
            result.status,
            ProposalStatus::Noop(NoopReason::UnknownFormat)
        );
        assert!(result.candidates.is_empty());
    }

    #[test]
    fn source_hash_and_reader_boundary_are_verified() {
        let bytes = b"{\"a\":1}";
        let hash = sha256(bytes);
        let evidence = SourceEvidence {
            expected_hash: Some(hash),
            ..source(bytes, Some(9))
        };
        let observation = inspect_reader(Cursor::new(bytes), evidence).unwrap();
        assert_eq!(observation.evidence.content_hash, hash);
        let bad = SourceEvidence {
            expected_hash: Some([0u8; 32]),
            ..source(bytes, Some(9))
        };
        assert!(matches!(
            inspect_bytes(bytes, bad),
            Err(InspectionError::HashMismatch { .. })
        ));
        let wrong_anchor = SourceEvidence {
            anchor: SourceAnchor {
                length: bytes.len() as u64 - 1,
                ..source(bytes, Some(9)).anchor
            },
            ..source(bytes, Some(9))
        };
        assert!(matches!(
            inspect_bytes(bytes, wrong_anchor),
            Err(InspectionError::AnchorLengthMismatch { .. })
        ));
    }

    #[test]
    fn authority_readback_requires_same_object_and_hash() {
        let bytes = b"{}";
        let observation = inspect_bytes(bytes, source(bytes, Some(11))).unwrap();
        let readback = AuthorityReadback {
            object_id: 11,
            content_hash: observation.evidence.content_hash,
            tag_pairs: vec![],
        };
        assert_eq!(verify_readback(&observation.evidence, &readback), Ok(()));
        let wrong_object = AuthorityReadback {
            object_id: 12,
            ..readback.clone()
        };
        assert_eq!(
            verify_readback(&observation.evidence, &wrong_object),
            Err(ReadbackError::ObjectIdMismatch)
        );
        let wrong_hash = AuthorityReadback {
            content_hash: [0u8; 32],
            ..readback
        };
        assert_eq!(
            verify_readback(&observation.evidence, &wrong_hash),
            Err(ReadbackError::HashMismatch)
        );
    }

    #[test]
    fn sha256_matches_known_vector() {
        assert_eq!(
            sha256(b"abc"),
            [
                0xba, 0x78, 0x16, 0xbf, 0x8f, 0x01, 0xcf, 0xea, 0x41, 0x41, 0x40, 0xde, 0x5d, 0xae,
                0x22, 0x23, 0xb0, 0x03, 0x61, 0xa3, 0x96, 0x17, 0x7a, 0x9c, 0xb4, 0x10, 0xff, 0x61,
                0xf2, 0x00, 0x15, 0xad,
            ]
        );
    }

    #[test]
    fn same_input_repeats_byte_identically() {
        let bytes = png_fixture();
        let original = bytes.clone();
        let expected = inspect_bytes(&bytes, source(&bytes, Some(42))).unwrap();
        for _ in 0..100 {
            assert_eq!(
                inspect_bytes(&bytes, source(&bytes, Some(42))).unwrap(),
                expected
            );
        }
        assert_eq!(bytes, original);
        drop(expected);
        assert_eq!(
            inspect_bytes(&bytes, source(&bytes, Some(42)))
                .unwrap()
                .evidence
                .content_hash,
            sha256(&bytes)
        );
    }
}
