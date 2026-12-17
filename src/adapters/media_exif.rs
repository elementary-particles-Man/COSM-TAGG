use std::io::Cursor;
use crate::parser_contract::{NormalizedObservation, ParseState, ParserContract, ParserMeta, ResourceLimits};

pub struct NomExifMediaAdapter;

impl ParserContract for NomExifMediaAdapter {
    fn meta(&self) -> ParserMeta {
        ParserMeta {
            parser_id: "nom-exif",
            revision: "2.5",
            feature_set: "adapter-media",
        }
    }

    fn parse_slice(&self, input: &[u8], _limits: &ResourceLimits) -> NormalizedObservation {
        let meta = self.meta();
        let mut parser = nom_exif::MediaParser::new();
        let ms = match nom_exif::MediaSource::seekable(Cursor::new(input)) {
            Ok(s) => s,
            Err(_) => {
                return NormalizedObservation {
                    meta,
                    state: ParseState::Unsupported,
                    source_sha256_hex: None,
                    attributes: Vec::new(),
                    spans: Vec::new(),
                };
            }
        };

        let res: Result<nom_exif::ExifIter, _> = parser.parse(ms);
        match res {
            Ok(iter) => {
                let count = iter.count();
                NormalizedObservation {
                    meta,
                    state: ParseState::Confirmed,
                    source_sha256_hex: None,
                    attributes: vec![("exif_entry_count".to_string(), count.to_string())],
                    spans: Vec::new(),
                }
            }
            Err(_) => NormalizedObservation {
                meta,
                state: ParseState::Corrupted,
                source_sha256_hex: None,
                attributes: Vec::new(),
                spans: Vec::new(),
            },
        }
    }
}
