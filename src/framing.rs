//! Length-prefixed framing для TLS TCP (4 байта big-endian длина + payload).

use bytes::{Buf, BufMut, BytesMut};
use tokio_util::codec::{Decoder, Encoder};

use crate::error::{Error, Result};

/// Максимальный размер кадра (защита от OOM).
pub const MAX_FRAME_LEN: usize = 16 * 1024 * 1024;

/// Кодек: `[u32 BE length][payload]`.
#[derive(Debug, Default, Clone)]
pub struct LengthPrefixCodec {
    /// Ожидаемая длина тела после чтения заголовка.
    pending_len: Option<usize>,
}

impl LengthPrefixCodec {
    /// Создаёт кодек.
    pub fn new() -> Self {
        Self::default()
    }
}

impl Decoder for LengthPrefixCodec {
    type Item = BytesMut;
    type Error = Error;

    fn decode(&mut self, src: &mut BytesMut) -> Result<Option<Self::Item>> {
        loop {
            if self.pending_len.is_none() {
                if src.len() < 4 {
                    return Ok(None);
                }
                let len = src.get_u32() as usize;
                if len == 0 {
                    continue;
                }
                if len > MAX_FRAME_LEN {
                    return Err(Error::transport(format!(
                        "frame too large: {len} > {MAX_FRAME_LEN}"
                    )));
                }
                self.pending_len = Some(len);
            }

            let len = self.pending_len.expect("pending_len set");
            if src.len() < len {
                return Ok(None);
            }
            self.pending_len = None;
            let data = src.split_to(len);
            return Ok(Some(data));
        }
    }
}

impl Encoder<bytes::Bytes> for LengthPrefixCodec {
    type Error = Error;

    fn encode(&mut self, item: bytes::Bytes, dst: &mut BytesMut) -> Result<()> {
        if item.len() > MAX_FRAME_LEN {
            return Err(Error::transport(format!(
                "frame too large to encode: {}",
                item.len()
            )));
        }
        dst.reserve(4 + item.len());
        dst.put_u32(item.len() as u32);
        dst.extend_from_slice(&item);
        Ok(())
    }
}

/// Кодирует payload в кадр с length prefix.
pub fn encode_frame(payload: &[u8]) -> Result<Vec<u8>> {
    if payload.len() > MAX_FRAME_LEN {
        return Err(Error::transport(format!(
            "frame too large to encode: {}",
            payload.len()
        )));
    }
    let mut out = Vec::with_capacity(4 + payload.len());
    out.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    out.extend_from_slice(payload);
    Ok(out)
}

/// Декодирует полный буфер в список кадров (остаток возвращается).
pub fn decode_frames(input: &[u8]) -> Result<(Vec<Vec<u8>>, Vec<u8>)> {
    let mut src = BytesMut::from(input);
    let mut codec = LengthPrefixCodec::new();
    let mut frames = Vec::new();
    while let Some(frame) = codec.decode(&mut src)? {
        frames.push(frame.to_vec());
    }
    Ok((frames, src.to_vec()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytes::Bytes;

    #[test]
    fn encode_decode_roundtrip() {
        let payload = b"hello-ctrader";
        let frame = encode_frame(payload).unwrap();
        assert_eq!(&frame[..4], &(payload.len() as u32).to_be_bytes());
        let (frames, rest) = decode_frames(&frame).unwrap();
        assert!(rest.is_empty());
        assert_eq!(frames, vec![payload.to_vec()]);
    }

    #[test]
    fn склейка_двух_кадров_в_одном_буфере() {
        let mut buf = encode_frame(b"one").unwrap();
        buf.extend(encode_frame(b"two").unwrap());
        let (frames, rest) = decode_frames(&buf).unwrap();
        assert!(rest.is_empty());
        assert_eq!(frames, vec![b"one".to_vec(), b"two".to_vec()]);
    }

    #[test]
    fn частичный_кадр_остаётся_в_хвосте() {
        let full = encode_frame(b"abcdef").unwrap();
        // 4 байта длины + 2 байта тела из 6 — кадр неполный.
        let (frames, rest) = decode_frames(&full[..6]).unwrap();
        assert!(frames.is_empty());
        // Заголовок уже потреблён кодеком, в хвосте остаётся частичное тело.
        assert_eq!(rest, full[4..6]);
    }

    #[test]
    fn codec_через_encoder() {
        let mut codec = LengthPrefixCodec::new();
        let mut dst = BytesMut::new();
        codec.encode(Bytes::from_static(b"xyz"), &mut dst).unwrap();
        let (frames, _) = decode_frames(&dst).unwrap();
        assert_eq!(frames, vec![b"xyz".to_vec()]);
    }
}
