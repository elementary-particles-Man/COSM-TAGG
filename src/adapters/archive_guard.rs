use std::io::{Cursor, Read};
use std::path::Component;
use crate::parser_contract::{NormalizedObservation, ParseState, ParserContract, ParserMeta, ResourceLimits};

pub struct SafeArchiveGuardAdapter;

impl ParserContract for SafeArchiveGuardAdapter {
    fn meta(&self) -> ParserMeta {
        ParserMeta {
            parser_id: "zip+tar",
            revision: "2.2+0.4",
            feature_set: "adapter-archive",
        }
    }

    fn parse_slice(&self, input: &[u8], limits: &ResourceLimits) -> NormalizedObservation {
        let meta = self.meta();
        if let Ok(mut za) = zip::ZipArchive::new(Cursor::new(input)) {
            let mut attrs = Vec::new();
            let mut total_read = 0usize;
            for i in 0..za.len().min(limits.max_results) {
                if let Ok(mut f) = za.by_index(i) {
                    if f.is_symlink() || f.enclosed_name().is_none() {
                        attrs.push(("rejected_entry".to_string(), f.name().to_string()));
                        continue;
                    }
                    let remain = limits.max_read_bytes.saturating_sub(total_read);
                    if remain == 0 {
                        return NormalizedObservation {
                            meta,
                            state: ParseState::ResourceLimitExceeded,
                            source_sha256_hex: None,
                            attributes: attrs,
                            spans: Vec::new(),
                        };
                    }
                    let mut buf = Vec::new();
                    if f.by_ref().take(remain as u64).read_to_end(&mut buf).is_ok() {
                        total_read += buf.len();
                        attrs.push(("accepted_entry".to_string(), f.name().to_string()));
                    }
                }
            }
            if !attrs.is_empty() {
                return NormalizedObservation {
                    meta,
                    state: ParseState::Confirmed,
                    source_sha256_hex: None,
                    attributes: attrs,
                    spans: Vec::new(),
                };
            }
        }

        let mut ta = tar::Archive::new(Cursor::new(input));
        if let Ok(entries) = ta.entries() {
            let mut attrs = Vec::new();
            for e in entries.take(limits.max_results).flatten() {
                let is_safe = e.path().map(|p| {
                    !p.is_absolute() && !p.components().any(|c| matches!(c, Component::ParentDir))
                }).unwrap_or(false);
                let etype = e.header().entry_type();
                if !is_safe || etype.is_symlink() || etype.is_hard_link() {
                    attrs.push(("rejected_tar_entry".to_string(), "unsafe_or_link".to_string()));
                } else {
                    attrs.push(("accepted_tar_entry".to_string(), "ok".to_string()));
                }
            }
            if !attrs.is_empty() {
                return NormalizedObservation {
                    meta,
                    state: ParseState::Confirmed,
                    source_sha256_hex: None,
                    attributes: attrs,
                    spans: Vec::new(),
                };
            }
        }

        NormalizedObservation {
            meta,
            state: ParseState::Unsupported,
            source_sha256_hex: None,
            attributes: Vec::new(),
            spans: Vec::new(),
        }
    }
}
