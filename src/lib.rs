//! # ALICE-Text
//!
//! Exception-based text compression library.
//!
//! Send only surprises, not predictions.
//!
//! ALICE-Text compresses structured text such as logs by separating what
//! repeats from what varies. Recognised values (timestamps, dates, IP
//! addresses, UUIDs, numbers, paths, URLs, e-mail addresses, log levels) are
//! taken out of each line into typed columns; the rest of the line, its
//! *skeleton*, keeps numbered placeholders. Skeletons repeat from line to line
//! and the value columns are delta / binary encoded, so the result compresses
//! well with Zstd.
//!
//! ## Principle
//!
//! ```text
//! Input line
//!     ↓
//! Skeleton (values → placeholders) + typed value columns
//!     ↓
//! Skeleton seen before → predicted, only the values are new
//! Skeleton not seen    → exception, the whole skeleton is new
//! ```
//!
//! The compressor itself leaves the repetition of skeletons to Zstd; it does
//! not keep a model across calls.
//!
//! [`law::TextLaw`] keeps the learned skeletons as a law and measures its
//! exception rate (lines with an unseen skeleton / lines) on actual text; it
//! judges new text with the rule order of `alice_zip::law::Verdict`.
//!
//! ## Example
//!
//! ```rust
//! use alice_text::{ALICEText, EncodingMode};
//!
//! let mut alice = ALICEText::new(EncodingMode::Pattern);
//!
//! // Compress
//! let text = "2024-01-15 INFO User logged in from 192.168.1.100";
//! let compressed = alice.compress(text).unwrap();
//!
//! // Decompress
//! let decompressed = alice.decompress(&compressed).unwrap();
//! assert_eq!(text, decompressed);
//! ```

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::cast_lossless,
    clippy::similar_names,
    clippy::many_single_char_names,
    clippy::module_name_repetitions,
    clippy::inline_always,
    clippy::too_many_lines
)]

// The library sets no global allocator: the program that links it chooses one (the CLI in src/bin
// sets mimalloc with the `mimalloc` feature).

#[cfg(feature = "codec")]
pub mod arithmetic_coder;
#[cfg(feature = "codec")]
mod bounded_decode;
#[cfg(feature = "codec")]
pub use bounded_decode::V3_FILE_LIMIT;
#[cfg(feature = "codec")]
pub mod entropy_estimator;
#[cfg(feature = "codec")]
pub mod exception_decoder;
#[cfg(feature = "codec")]
pub mod exception_encoder;
#[cfg(feature = "codec")]
pub mod pattern_learner;

// Tuned (optimized) modules
#[cfg(feature = "codec")]
pub mod columnar_encoder;
#[cfg(feature = "codec")]
mod time_text;
#[cfg(feature = "codec")]
pub mod tuned_compressor;
#[cfg(feature = "codec")]
pub mod tuned_pattern_learner;

// Format v3 and Query Engine
#[cfg(feature = "codec")]
pub mod format_v3;
#[cfg(feature = "codec")]
pub mod query_engine;

// Game dialogue compression and localization
#[cfg(feature = "codec")]
pub mod dialogue;

// Unicode normalization
pub mod unicode_norm;
// the Unicode tables the normalization forms and the case folding read (generated, see the file header)
#[rustfmt::skip]
mod unicode_tables;
pub mod grapheme_break;
pub mod standardized_variants;
pub mod word_break;
pub mod word_list;

// Line-skeleton predictor kept as a law (exception rate as its residual)
#[cfg(feature = "codec")]
pub mod law;
#[cfg(feature = "codec")]
mod wire;

#[cfg(test)]
#[cfg(feature = "codec")]
mod bincode1_fixtures;
#[cfg(test)]
#[cfg(feature = "codec")]
mod time_text_golden;

#[cfg(feature = "codec")]
pub use arithmetic_coder::{ArithmeticDecoder, ArithmeticEncoder};
#[cfg(feature = "codec")]
pub use entropy_estimator::{EntropyEstimate, EntropyEstimator};
#[cfg(feature = "codec")]
pub use exception_decoder::ExceptionDecoder;
#[cfg(feature = "codec")]
pub use exception_encoder::{EncodedText, EncodingMode, ExceptionEncoder, ExceptionHeader};
#[cfg(feature = "codec")]
pub use pattern_learner::{
    LearnedPattern, PatternDatabase, PatternLearner, PatternMatch, PatternType,
};

// Tuned (optimized) exports
#[cfg(feature = "codec")]
pub use columnar_encoder::{ColumnarEncoder, ColumnarPayload, LogLevel, TimestampColumn};
#[cfg(feature = "codec")]
pub use tuned_compressor::{
    compress_tuned, decompress_tuned, CompressionMode, TunedCompressor, TunedHeader, TunedStats,
    TUNED_VERSION,
};
#[cfg(feature = "codec")]
pub use tuned_pattern_learner::{
    OwnedMatch, PatternType as TunedPatternType, TunedMatch, TunedPatternLearner,
};

// Format v3 and Query Engine exports
#[cfg(feature = "codec")]
pub use format_v3::{
    ColumnEntry, ColumnType, CompressionLevel, FormatV3Header, FormatV3Metadata, FormatV3Writer,
    PartialPayload, FORMAT_V3_VERSION,
};
#[cfg(feature = "codec")]
pub use query_engine::{
    compress_v3, decompress_v3, decompress_v3_with_limit, BufferSource, ColumnStats, FileStats,
    MmapSource, Op, QueryBuilder, QueryEngine, QueryResult, QueryRow, QuerySource,
};

pub use standardized_variants::{compat_svs_of, compat_to_svs, is_variation_selector};
pub use unicode_norm::{
    is_ascii_only, is_combining, is_normalized, strip_accents, to_nfc, to_nfd, NormForm,
};

#[cfg(feature = "codec")]
pub use dialogue::{
    DeltaTable, DialogueCompressionMode, DialogueCompressor, DialogueEntry, DialogueTable,
    LocaleId, LocalizationTable, RubyAnnotation, SpeakerDictionary,
};

#[cfg(feature = "codec")]
use std::io::{Read, Write};
#[cfg(feature = "codec")]
use thiserror::Error;

/// ALICE-Text magic bytes
#[cfg(feature = "codec")]
pub const ALICE_TEXT_MAGIC: &[u8; 8] = b"ALICETXT";

/// ALICE-Text version
#[cfg(feature = "codec")]
pub const ALICE_TEXT_VERSION: (u8, u8) = (1, 0);

/// ALICE-Text fingerprint
#[cfg(feature = "codec")]
pub const ALICE_TEXT_FINGERPRINT: &str = "ALICE-TXT-v1.0";

/// Error types for ALICE-Text operations
#[derive(Error, Debug)]
#[cfg(feature = "codec")]
pub enum ALICETextError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Invalid magic: expected ALICETXT")]
    InvalidMagic,

    #[error("Invalid version: {0}.{1}")]
    InvalidVersion(u8, u8),

    #[error("Invalid pattern tag: {0} (expected 0..=12)")]
    InvalidPatternTag(u8),

    #[error("Decompression error: {0}")]
    DecompressionError(String),

    #[error("Encoding error: {0}")]
    EncodingError(String),

    #[error("JSON error: {0}")]
    JsonError(#[from] serde_json::Error),
}

#[cfg(feature = "codec")]
pub type Result<T> = std::result::Result<T, ALICETextError>;

/// Compression statistics
#[derive(Debug, Clone)]
#[cfg(feature = "codec")]
pub struct CompressionStats {
    pub original_size: usize,
    pub compressed_size: usize,
    pub token_count: usize,
    pub exception_count: usize,
    pub pattern_count: usize,
}

#[cfg(feature = "codec")]
impl CompressionStats {
    /// Compression ratio (lower is better)
    #[must_use]
    pub fn compression_ratio(&self) -> f64 {
        if self.original_size == 0 {
            return 0.0;
        }
        self.compressed_size as f64 / self.original_size as f64
    }

    /// Exception rate (lower means more predictable)
    #[must_use]
    pub fn exception_rate(&self) -> f64 {
        if self.token_count == 0 {
            return 0.0;
        }
        self.exception_count as f64 / self.token_count as f64
    }

    /// Space savings percentage
    #[must_use]
    pub fn space_savings(&self) -> f64 {
        1.0 - self.compression_ratio()
    }
}

/// Main ALICE-Text compressor (v2: uses `TunedCompressor` with Zstd + Columnar encoding)
#[cfg(feature = "codec")]
pub struct ALICEText {
    mode: EncodingMode,
    tuned: TunedCompressor,
    legacy_decoder: ExceptionDecoder,
    last_stats: Option<CompressionStats>,
}

#[cfg(feature = "codec")]
impl ALICEText {
    /// Create a new ALICE-Text instance
    #[must_use]
    pub fn new(mode: EncodingMode) -> Self {
        Self {
            mode,
            tuned: TunedCompressor::default_balanced(),
            legacy_decoder: ExceptionDecoder::new(),
            last_stats: None,
        }
    }

    /// Compress text to bytes: `Pattern` uses `TunedCompressor` (v2 container), `NGram` the n-gram
    /// `ExceptionEncoder` (v1 container); `decompress` reads both
    ///
    /// # Errors
    ///
    /// Returns an error if the underlying compression fails.
    pub fn compress(&mut self, text: &str) -> Result<Vec<u8>> {
        if self.mode == EncodingMode::NGram {
            // the n-gram encoder writes the v1 container (version byte 1, mode byte 1), which `decompress`
            // reads through the legacy decoder
            let encoder = ExceptionEncoder::new(EncodingMode::NGram);
            let encoded = encoder.encode(text)?;
            let compressed = encoder.to_bytes(&encoded)?;
            self.last_stats = Some(CompressionStats {
                original_size: text.len(),
                compressed_size: compressed.len(),
                token_count: encoded.token_count,
                exception_count: encoded.exception_count,
                pattern_count: 0,
            });
            return Ok(compressed);
        }
        let compressed = self.tuned.compress(text)?;

        // Update stats from TunedCompressor
        if let Some(stats) = self.tuned.last_stats() {
            self.last_stats = Some(CompressionStats {
                original_size: stats.original_size,
                compressed_size: stats.compressed_size,
                token_count: stats.pattern_count,
                exception_count: 0, // Not tracked in tuned mode
                pattern_count: stats.pattern_count,
            });
        }

        Ok(compressed)
    }

    /// Decompress bytes to text (auto-detects v1 or v2 format)
    ///
    /// # Errors
    ///
    /// Returns an error if the data is invalid or decompression fails.
    pub fn decompress(&self, data: &[u8]) -> Result<String> {
        // Check version byte to determine format
        if data.len() >= 10 && data[8] >= 2 {
            // v2 format (TunedCompressor)
            self.tuned.decompress(data)
        } else {
            // v1 format (legacy LZMA)
            self.legacy_decoder.decode_from_bytes(data)
        }
    }

    /// Compress text and write to writer
    ///
    /// # Errors
    ///
    /// Returns an error if compression or writing to the writer fails.
    ///
    /// # Panics
    ///
    /// Panics if compression succeeds but no stats are recorded (should never happen).
    pub fn compress_to<W: Write>(
        &mut self,
        text: &str,
        writer: &mut W,
    ) -> Result<CompressionStats> {
        let compressed = self.compress(text)?;
        writer.write_all(&compressed)?;
        Ok(self.last_stats.clone().unwrap())
    }

    /// Decompress from reader
    ///
    /// # Errors
    ///
    /// Returns an error if reading or decompression fails.
    pub fn decompress_from<R: Read>(&self, reader: &mut R) -> Result<String> {
        let mut data = Vec::new();
        reader.read_to_end(&mut data)?;
        self.decompress(&data)
    }

    /// Get last compression statistics
    #[must_use]
    pub const fn last_stats(&self) -> Option<&CompressionStats> {
        self.last_stats.as_ref()
    }

    /// Estimate compression for text
    #[must_use]
    pub fn estimate_compression(&self, text: &str) -> EntropyEstimate {
        let estimator = EntropyEstimator::new();
        estimator.estimate(text)
    }
}

#[cfg(feature = "codec")]
impl Default for ALICEText {
    fn default() -> Self {
        Self::new(EncodingMode::Pattern)
    }
}

/// Convenience function to compress text
///
/// # Errors
///
/// Returns an error if the underlying compression fails.
#[cfg(feature = "codec")]
pub fn compress(text: &str, mode: EncodingMode) -> Result<Vec<u8>> {
    let mut alice = ALICEText::new(mode);
    alice.compress(text)
}

/// Convenience function to decompress bytes
///
/// # Errors
///
/// Returns an error if the data is invalid or decompression fails.
#[cfg(feature = "codec")]
pub fn decompress(data: &[u8]) -> Result<String> {
    let alice = ALICEText::default();
    alice.decompress(data)
}

#[cfg(feature = "ffi")]
pub mod ffi;

#[cfg(feature = "ml")]
pub mod ml_bridge;

#[cfg(feature = "python")]
mod python_bindings {
    use super::{ALICEText, EncodingMode};
    use pyo3::prelude::*;
    use pyo3::types::PyModule;

    #[pyclass]
    struct PyALICEText {
        inner: ALICEText,
    }

    #[pymethods]
    impl PyALICEText {
        #[new]
        #[pyo3(signature = (mode = "pattern"))]
        fn new(mode: &str) -> PyResult<Self> {
            let mode = match mode {
                "pattern" => EncodingMode::Pattern,
                "ngram" => EncodingMode::NGram,
                other => {
                    return Err(pyo3::exceptions::PyValueError::new_err(format!(
                        "mode must be \"pattern\" or \"ngram\" (got {other:?})"
                    )))
                }
            };
            Ok(Self {
                inner: ALICEText::new(mode),
            })
        }

        fn compress(&mut self, py: Python<'_>, text: &str) -> PyResult<Vec<u8>> {
            let text_owned = text.to_owned();
            let inner = &mut self.inner;
            py.detach(|| inner.compress(&text_owned))
                .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))
        }

        fn decompress(&self, py: Python<'_>, data: &[u8]) -> PyResult<String> {
            let data_owned = data.to_vec();
            let inner = &self.inner;
            py.detach(|| inner.decompress(&data_owned))
                .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))
        }
    }

    // CPython allocates every object (and the pyclass contents inside it) on a 16-byte boundary; a pyclass
    // whose contents need a larger alignment is undefined behaviour (debug builds abort with a misaligned
    // pointer dereference, release builds run silently on a misaligned address). Hold such data in a Box.
    const _: () = assert!(core::mem::align_of::<PyALICEText>() <= 16);

    #[pymodule]
    fn alice_text(m: &Bound<'_, PyModule>) -> PyResult<()> {
        m.add_class::<PyALICEText>()?;
        Ok(())
    }
}

#[cfg(test)]
#[cfg(feature = "codec")]
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;

    #[test]
    fn test_compress_decompress_roundtrip() {
        let mut alice = ALICEText::new(EncodingMode::Pattern);
        let text = "Hello, World!";

        let compressed = alice.compress(text).unwrap();
        let decompressed = alice.decompress(&compressed).unwrap();

        assert_eq!(text, decompressed);
    }

    #[test]
    fn test_log_compression() {
        let mut alice = ALICEText::new(EncodingMode::Pattern);
        let log = "2024-01-15 10:30:45 INFO User john logged in from 192.168.1.100";

        let compressed = alice.compress(log).unwrap();
        let decompressed = alice.decompress(&compressed).unwrap();

        assert_eq!(log, decompressed);
    }

    #[test]
    fn test_multiline_log() {
        let mut alice = ALICEText::new(EncodingMode::Pattern);
        let logs = "2024-01-15 10:30:45 INFO Server started\n\
                    2024-01-15 10:30:46 INFO Listening on port 8080\n\
                    2024-01-15 10:31:00 WARN High memory usage";

        let compressed = alice.compress(logs).unwrap();
        let decompressed = alice.decompress(&compressed).unwrap();

        assert_eq!(logs, decompressed);
    }

    #[test]
    fn test_compression_stats() {
        let mut alice = ALICEText::new(EncodingMode::Pattern);
        let text = "Test message ".repeat(100);

        alice.compress(&text).unwrap();
        let stats = alice.last_stats().unwrap();

        assert!(stats.original_size > 0);
        assert!(stats.compressed_size > 0);
    }

    #[test]
    fn test_empty_text() {
        let mut alice = ALICEText::new(EncodingMode::Pattern);

        let compressed = alice.compress("").unwrap();
        let decompressed = alice.decompress(&compressed).unwrap();

        assert_eq!("", decompressed);
    }

    #[test]
    fn test_default_constructor() {
        let alice = ALICEText::default();
        assert!(alice.last_stats().is_none());
    }

    #[test]
    fn test_convenience_compress_decompress() {
        let text = "2024-01-15 INFO Convenience function test";
        let compressed = compress(text, EncodingMode::Pattern).unwrap();
        let decompressed = decompress(&compressed).unwrap();
        assert_eq!(text, decompressed);
    }

    #[test]
    fn test_compress_to_writer() {
        let mut alice = ALICEText::new(EncodingMode::Pattern);
        let text = "Test writing to a buffer";
        let mut buffer = Vec::new();
        let stats = alice.compress_to(text, &mut buffer).unwrap();
        assert!(stats.original_size > 0);
        assert!(!buffer.is_empty());

        // Verify we can decompress from the buffer
        let decompressed = alice.decompress(&buffer).unwrap();
        assert_eq!(text, decompressed);
    }

    #[test]
    fn test_decompress_from_reader() {
        let mut alice = ALICEText::new(EncodingMode::Pattern);
        let text = "Test reading from a reader";
        let compressed = alice.compress(text).unwrap();
        let mut reader = std::io::Cursor::new(&compressed);
        let decompressed = alice.decompress_from(&mut reader).unwrap();
        assert_eq!(text, decompressed);
    }

    #[test]
    fn test_estimate_compression() {
        let alice = ALICEText::default();
        let text = "2024-01-15 INFO test\n".repeat(50);
        let estimate = alice.estimate_compression(&text);
        assert!(estimate.original_size > 0);
        assert!(estimate.shannon_entropy > 0.0);
    }

    #[test]
    fn test_compression_stats_methods() {
        let stats = CompressionStats {
            original_size: 1000,
            compressed_size: 500,
            token_count: 100,
            exception_count: 20,
            pattern_count: 10,
        };
        assert!((stats.compression_ratio() - 0.5).abs() < 0.001);
        assert!((stats.exception_rate() - 0.2).abs() < 0.001);
        assert!((stats.space_savings() - 0.5).abs() < 0.001);
    }

    #[test]
    fn test_compression_stats_zero_size() {
        let stats = CompressionStats {
            original_size: 0,
            compressed_size: 0,
            token_count: 0,
            exception_count: 0,
            pattern_count: 0,
        };
        assert_eq!(stats.compression_ratio(), 0.0);
        assert_eq!(stats.exception_rate(), 0.0);
    }

    #[test]
    fn test_magic_and_version_constants() {
        assert_eq!(ALICE_TEXT_MAGIC, b"ALICETXT");
        assert_eq!(ALICE_TEXT_VERSION, (1, 0));
        assert_eq!(ALICE_TEXT_FINGERPRINT, "ALICE-TXT-v1.0");
    }
}
