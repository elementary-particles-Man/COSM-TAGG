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
