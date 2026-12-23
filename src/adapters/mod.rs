#[cfg(feature = "adapter-infer")]
pub mod format_infer;

#[cfg(feature = "adapter-markdown")]
pub mod markdown_pageindex;

#[cfg(feature = "adapter-media")]
pub mod media_exif;

#[cfg(feature = "adapter-dict")]
pub mod dict_matcher;

#[cfg(feature = "adapter-archive")]
pub mod archive_guard;

#[cfg(feature = "adapter-fuzzy")]
pub mod fuzzy_strsim;

#[cfg(feature = "adapter-yake")]
pub mod keyword_yake;

#[cfg(feature = "adapter-pdf")]
pub mod pdf_extract;

#[cfg(feature = "adapter-vibrato")]
pub mod ja_vibrato;

#[cfg(feature = "adapter-vaporetto")]
pub mod ja_vaporetto;

#[cfg(feature = "adapter-xml")]
pub mod xml_stream;

#[cfg(feature = "adapter-office")]
pub mod office_doc;

#[cfg(feature = "adapter-mail")]
pub mod mail_eml;

#[cfg(feature = "adapter-image")]
pub mod image_meta;

#[cfg(feature = "adapter-audio")]
pub mod audio_lofty;

#[cfg(feature = "adapter-video")]
pub mod video_ffmpeg;

#[cfg(feature = "adapter-nsfw")]
pub mod nsfw_ort;
