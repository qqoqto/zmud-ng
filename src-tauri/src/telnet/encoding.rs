//! 編碼轉換層。
//!
//! 把伺服器送來的 raw bytes(BIG5/GB18030/UTF-8) → UTF-8 String,並把
//! 使用者輸入的 UTF-8 → 伺服器期望的編碼。
//!
//! 關鍵設計:
//! - 使用 `encoding_rs`(Mozilla 出品,Firefox 在用)。它的 SIMD 加速、流式解碼
//!   都是 production-grade,優於我們手刻的版本。
//! - **流式解碼**:BIG5 是雙位元組編碼,封包邊界可能切到字元中間。Decoder 內部
//!   有 buffer,把不完整的字元保留到下次。這是 zMUD 4.62 容易亂碼的根源 —
//!   它沒有處理跨封包字元邊界。
//! - 解碼遇到非法序列時,用 U+FFFD 替代字元(Unicode 替換符 �),不要 panic。

use encoding_rs::{Encoding, Decoder, Encoder, BIG5, UTF_8, GB18030, DecoderResult, EncoderResult};

/// 支援的編碼。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MudEncoding {
    Big5,
    Utf8,
    Gb18030,
}

impl MudEncoding {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "big5" => Some(Self::Big5),
            "utf-8" | "utf8" => Some(Self::Utf8),
            "gb18030" | "gb2312" | "gbk" => Some(Self::Gb18030),
            _ => None,
        }
    }

    fn encoding(&self) -> &'static Encoding {
        match self {
            Self::Big5 => BIG5,
            Self::Utf8 => UTF_8,
            Self::Gb18030 => GB18030,
        }
    }
}

/// 流式解碼器(伺服器 → 客戶端方向)。
///
/// 用法:每次有新 bytes 就呼叫 `decode`,它會把能完整解碼的部分回傳,
/// 不完整的字元保留到下次。
pub struct StreamDecoder {
    decoder: Decoder,
}

impl StreamDecoder {
    pub fn new(encoding: MudEncoding) -> Self {
        Self {
            decoder: encoding.encoding().new_decoder(),
        }
    }

    /// 把 bytes 解碼成 UTF-8 字串。
    /// 不完整的字元會保留到下次呼叫(內部 buffer)。
    pub fn decode(&mut self, input: &[u8]) -> String {
        // encoding_rs 要求預先準備 output buffer。
        // 估算上界:UTF-8 最多 4 byte / char,但 BIG5/GB18030 字元解碼後通常變長 1.5x。
        // 我們給 input.len() * 3 + 32(餘裕)。
        let mut out = String::with_capacity(input.len() * 3 + 32);
        let mut total_read = 0;

        loop {
            let (result, read) = self.decoder.decode_to_string_without_replacement(
                &input[total_read..],
                &mut out,
                false, // last = false,允許保留 pending bytes
            );
            total_read += read;

            match result {
                DecoderResult::InputEmpty => {
                    // 全部讀完,可能還有部分字元在內部 buffer
                    return out;
                }
                DecoderResult::OutputFull => {
                    // out 不夠大,擴容後繼續
                    out.reserve(input.len() * 2 + 32);
                    continue;
                }
                DecoderResult::Malformed(_, _) => {
                    // 非法 byte 序列,用替換字元繼續
                    out.push('\u{FFFD}');
                }
            }
        }
    }

    /// 通知解碼器:資料流結束。處理還在 buffer 裡的不完整字元。
    pub fn finish(&mut self) -> String {
        let mut out = String::new();
        let _ = self.decoder.decode_to_string_without_replacement(&[], &mut out, true);
        out
    }
}

/// 流式編碼器(客戶端 → 伺服器方向)。
pub struct StreamEncoder {
    encoder: Encoder,
}

impl StreamEncoder {
    pub fn new(encoding: MudEncoding) -> Self {
        Self {
            encoder: encoding.encoding().new_encoder(),
        }
    }

    /// 把 UTF-8 字串編碼成目標編碼的 bytes。
    /// 無法編碼的字元用 `?` 替代(避免送出非法序列害死伺服器)。
    pub fn encode(&mut self, input: &str) -> Vec<u8> {
        let mut out = Vec::with_capacity(input.len() * 2 + 16);
        let mut total_read = 0;
        let bytes = input.as_bytes();
        let input_str = std::str::from_utf8(bytes).expect("input must be valid utf-8");

        loop {
            let (result, read) = self.encoder.encode_from_utf8_to_vec_without_replacement(
                &input_str[total_read..],
                &mut out,
                false,
            );
            total_read += read;

            match result {
                EncoderResult::InputEmpty => return out,
                EncoderResult::OutputFull => {
                    out.reserve(input.len() * 2 + 16);
                    continue;
                }
                EncoderResult::Unmappable(_c) => {
                    // 無法在目標編碼中表達的字元 → 用 ? 替代
                    out.push(b'?');
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_utf8_passthrough() {
        let mut d = StreamDecoder::new(MudEncoding::Utf8);
        assert_eq!(d.decode("hello".as_bytes()), "hello");
    }

    #[test]
    fn decodes_big5_chinese() {
        let mut d = StreamDecoder::new(MudEncoding::Big5);
        // 「你好」的 BIG5: 0xA7 0x41 0xA6 0x6E
        let bytes = vec![0xA7, 0x41, 0xA6, 0x6E];
        let out = d.decode(&bytes);
        assert_eq!(out, "你好");
    }

    #[test]
    fn decodes_split_big5_across_calls() {
        // 關鍵測試:把「你好」分兩次餵,中間切到一個字的中間
        let mut d = StreamDecoder::new(MudEncoding::Big5);
        // 「你」第一個 byte
        let r1 = d.decode(&[0xA7]);
        assert_eq!(r1, ""); // 不完整,先存起來
        // 「你」第二個 byte + 「好」整個
        let r2 = d.decode(&[0x41, 0xA6, 0x6E]);
        assert_eq!(r2, "你好");
    }

    #[test]
    fn decodes_invalid_with_replacement() {
        let mut d = StreamDecoder::new(MudEncoding::Big5);
        // 0x81 是合法 BIG5 lead byte,但 0x00 不能當 trail byte → 必然非法
        let out = d.decode(&[0x81, 0x00, b'X']);
        assert!(
            out.contains('\u{FFFD}'),
            "expected replacement char in: {:?}",
            out
        );
        assert!(out.ends_with('X'));
    }

    #[test]
    fn encodes_utf8_to_big5() {
        let mut e = StreamEncoder::new(MudEncoding::Big5);
        let bytes = e.encode("你好");
        assert_eq!(bytes, vec![0xA7, 0x41, 0xA6, 0x6E]);
    }

    #[test]
    fn encodes_unmappable_as_question_mark() {
        let mut e = StreamEncoder::new(MudEncoding::Big5);
        // emoji 在 BIG5 中無對應 → ?
        let bytes = e.encode("hi😀");
        assert!(bytes.starts_with(b"hi"));
        assert!(bytes.ends_with(b"?"));
    }
}
