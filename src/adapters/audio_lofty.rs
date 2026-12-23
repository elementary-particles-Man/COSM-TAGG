use std::io::Cursor;

use lofty::file::{AudioFile, TaggedFileExt};
use lofty::probe::Probe;
use lofty::tag::Accessor;

use crate::parser_contract::{
    NormalizedObservation, ParseState, ParserContract, ParserMeta, ResourceLimits, SpanKind,
};

/// Offline Pure Rust audio metadata/tag adapter backed by `lofty` (0.22, MIT OR Apache-2.0).
///
/// Supports MP3 (ID3), FLAC, WAV, OGG/Vorbis, Opus, AAC/M4A.
/// Extracts codec/file type, duration, sample rate, channels, bitrate, standard tags,
/// and embedded picture count. Strictly offline, zero external execution.
pub struct LoftyAudioAdapter;

impl ParserContract for LoftyAudioAdapter {
    fn meta(&self) -> ParserMeta {
        ParserMeta {
            parser_id: "lofty",
            revision: "0.22",
            feature_set: "adapter-audio",
        }
    }

    fn span_kind(&self) -> SpanKind {
        SpanKind::Role
    }

    fn parse_slice(&self, input: &[u8], _limits: &ResourceLimits) -> NormalizedObservation {
        let meta = self.meta();
        if input.is_empty() {
            return NormalizedObservation {
                meta,
                state: ParseState::Unsupported,
                source_sha256_hex: None,
                attributes: vec![("reason".to_string(), "empty_input".to_string())],
                spans: Vec::new(),
            };
        }

        let probe = match Probe::new(Cursor::new(input)).guess_file_type() {
            Ok(p) => p,
            Err(err) => {
                return NormalizedObservation {
                    meta,
                    state: ParseState::Corrupted,
                    source_sha256_hex: None,
                    attributes: vec![("error".to_string(), err.to_string())],
                    spans: Vec::new(),
                };
            }
        };

        let tagged = match probe.read() {
            Ok(t) => t,
            Err(err) => {
                return NormalizedObservation {
                    meta,
                    state: ParseState::Corrupted,
                    source_sha256_hex: None,
                    attributes: vec![("error".to_string(), err.to_string())],
                    spans: Vec::new(),
                };
            }
        };

        let props = tagged.properties();
        let mut attributes = vec![
            ("file_type".to_string(), format!("{:?}", tagged.file_type())),
            (
                "duration_ms".to_string(),
                props.duration().as_millis().to_string(),
            ),
        ];
        if let Some(sr) = props.sample_rate() {
            attributes.push(("sample_rate_hz".to_string(), sr.to_string()));
        }
        if let Some(ch) = props.channels() {
            attributes.push(("channels".to_string(), ch.to_string()));
        }
        if let Some(br) = props.audio_bitrate() {
            attributes.push(("audio_bitrate_kbps".to_string(), br.to_string()));
        }

        if let Some(tag) = tagged.primary_tag().or_else(|| tagged.first_tag()) {
            if let Some(v) = tag.title() {
                attributes.push(("title".to_string(), v.into_owned()));
            }
            if let Some(v) = tag.artist() {
                attributes.push(("artist".to_string(), v.into_owned()));
            }
            if let Some(v) = tag.album() {
                attributes.push(("album".to_string(), v.into_owned()));
            }
            if let Some(v) = tag.genre() {
                attributes.push(("genre".to_string(), v.into_owned()));
            }
            attributes.push((
                "embedded_picture_count".to_string(),
                tag.picture_count().to_string(),
            ));
        }

        NormalizedObservation {
            meta,
            state: ParseState::Confirmed,
            source_sha256_hex: None,
            attributes,
            spans: Vec::new(),
        }
    }
}
