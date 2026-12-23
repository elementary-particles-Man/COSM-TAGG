use std::io::Cursor;

use image::{ImageReader, Limits};

use crate::parser_contract::{
    NormalizedObservation, ParseState, ParserContract, ParserMeta, ResourceLimits, SpanKind,
};

/// Safe deterministic image header/dimension/color-space adapter backed by `image` (0.25.10, MIT OR Apache-2.0).
///
/// Reuses `image` already present in `Cargo.lock` (zero new dependencies).
/// Supports PNG, JPEG, GIF, BMP, TIFF, WebP (and additional enabled formats) strictly offline
/// with dimension/allocation guards (`Limits`).
pub struct ImageMetaAdapter {
    pub max_dimension: u32,
}

impl Default for ImageMetaAdapter {
    fn default() -> Self {
        Self {
            max_dimension: 16_384,
        }
    }
}

impl ParserContract for ImageMetaAdapter {
    fn meta(&self) -> ParserMeta {
        ParserMeta {
            parser_id: "image",
            revision: "0.25.10",
            feature_set: "adapter-image",
        }
    }

    fn span_kind(&self) -> SpanKind {
        SpanKind::Role
    }

    fn parse_slice(&self, input: &[u8], limits: &ResourceLimits) -> NormalizedObservation {
        let meta = self.meta();
        let reader = match ImageReader::new(Cursor::new(input)).with_guessed_format() {
            Ok(r) => r,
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

        let Some(format) = reader.format() else {
            return NormalizedObservation {
                meta,
                state: ParseState::Unsupported,
                source_sha256_hex: None,
                attributes: vec![("reason".to_string(), "unknown_image_format".to_string())],
                spans: Vec::new(),
            };
        };

        let mut img_limits = Limits::default();
        img_limits.max_image_width = Some(self.max_dimension);
        img_limits.max_image_height = Some(self.max_dimension);
        img_limits.max_alloc = Some(limits.max_read_bytes as u64);

        let mut reader = reader;
        reader.limits(img_limits);

        let (width, height) = match reader.into_dimensions() {
            Ok(d) => d,
            Err(err) => {
                let msg = err.to_string();
                let state = if msg.to_lowercase().contains("limit") {
                    ParseState::ResourceLimitExceeded
                } else {
                    ParseState::Corrupted
                };
                return NormalizedObservation {
                    meta,
                    state,
                    source_sha256_hex: None,
                    attributes: vec![
                        ("image_format".to_string(), format!("{format:?}")),
                        ("error".to_string(), msg),
                    ],
                    spans: Vec::new(),
                };
            }
        };

        if width > self.max_dimension || height > self.max_dimension {
            return NormalizedObservation {
                meta,
                state: ParseState::ResourceLimitExceeded,
                source_sha256_hex: None,
                attributes: vec![
                    ("image_format".to_string(), format!("{format:?}")),
                    ("width".to_string(), width.to_string()),
                    ("height".to_string(), height.to_string()),
                ],
                spans: Vec::new(),
            };
        }

        // Probe color type only when decoded safely within limits.
        let mut color_attrs = Vec::new();
        let mut reader2 = match ImageReader::new(Cursor::new(input)).with_guessed_format() {
            Ok(r) => r,
            Err(_) => {
                return NormalizedObservation {
                    meta,
                    state: ParseState::Corrupted,
                    source_sha256_hex: None,
                    attributes: Vec::new(),
                    spans: Vec::new(),
                };
            }
        };
        let mut img_limits2 = Limits::default();
        img_limits2.max_image_width = Some(self.max_dimension);
        img_limits2.max_image_height = Some(self.max_dimension);
        img_limits2.max_alloc = Some(limits.max_read_bytes as u64);
        reader2.limits(img_limits2);

        if let Ok(decoded) = reader2.decode() {
            let ct = decoded.color();
            color_attrs.push(("color_type".to_string(), format!("{ct:?}")));
            color_attrs.push(("has_alpha".to_string(), ct.has_alpha().to_string()));
        }

        let mut attributes = vec![
            ("image_format".to_string(), format!("{format:?}")),
            ("width".to_string(), width.to_string()),
            ("height".to_string(), height.to_string()),
            ("content_analysis".to_string(), "metadata_only_no_ai".to_string()),
        ];
        attributes.extend(color_attrs);

        NormalizedObservation {
            meta,
            state: ParseState::Confirmed,
            source_sha256_hex: None,
            attributes,
            spans: Vec::new(),
        }
    }
}
