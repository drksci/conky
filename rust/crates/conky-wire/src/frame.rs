//! The frame: the head line `message <hops> <length>`, a line for each hop, and the body.

use conky_link::StreamReader;
use conky_plug::Plug;

use crate::{Hop, MAX_BODY, MAX_HOPS, Message, Reason};

/// The most bytes in a head line, its line feed included.
pub(crate) const MAX_HEAD: usize = 32;

/// The most bytes in a hop line, its line feed included: two plugs of up to 97 bytes, a space and
/// a line feed.
pub(crate) const MAX_HOP_LINE: usize = 196;

/// Why a frame could not be read: it is not one, or the link failed.
#[derive(Debug)]
pub(crate) enum Fault {
    /// Refuse it with this reason, and say this.
    Refuse(Reason, String),
    /// The stream failed, and the link says how.
    Link(conky_link::Error),
}

fn malformed(detail: &str) -> Fault {
    Fault::Refuse(Reason::Malformed, detail.to_owned())
}

/// The bytes of a frame: the message with all of its hops.
pub(crate) fn encode(message: &Message) -> Vec<u8> {
    let mut frame = format!(
        "message {} {}\n",
        message.hops().len(),
        message.body().len()
    )
    .into_bytes();
    for hop in message.hops() {
        frame.extend_from_slice(format!("{} {}\n", hop.from, hop.to).as_bytes());
    }
    frame.extend_from_slice(message.body());
    frame
}

/// Reads one frame. `None` is the end of the stream at the start of a frame, which is how a
/// wire finishes. The reader is read one byte at a time for the lines, so that no byte of the
/// body is taken for a line, and then for exactly the body's length.
pub(crate) async fn read<R: StreamReader>(reader: &mut R) -> Result<Option<Message>, Fault> {
    let Some(head) = line(reader, MAX_HEAD, true).await? else {
        return Ok(None);
    };
    let (hops, length) = head_of(&head)?;
    if hops > MAX_HOPS as u64 {
        return Err(Fault::Refuse(
            Reason::Hops,
            format!("the head declares {hops} hops and the limit is {MAX_HOPS}"),
        ));
    }
    if length > MAX_BODY as u64 {
        return Err(Fault::Refuse(
            Reason::Size,
            format!("the head declares a body of {length} bytes and the limit is 1,048,576"),
        ));
    }
    let mut read_hops = Vec::new();
    for _ in 0..hops {
        let text = line(reader, MAX_HOP_LINE, false)
            .await?
            .ok_or_else(|| malformed("the stream ended inside a message"))?;
        read_hops.push(hop_of(&text)?);
    }
    let body = body(reader, length as usize).await?;
    Ok(Some(Message::with_hops(body, read_hops)))
}

/// A line of at most `max` bytes, the line feed included, without it. `None` is the end of the
/// stream before the first byte, when `start` says that is the end of a message.
async fn line<R: StreamReader>(
    reader: &mut R,
    max: usize,
    start: bool,
) -> Result<Option<String>, Fault> {
    let mut text = Vec::new();
    let mut byte = [0u8; 1];
    while text.len() < max {
        match reader.read(&mut byte).await.map_err(Fault::Link)? {
            Some(_) if byte[0] == b'\n' => {
                return String::from_utf8(text)
                    .map(Some)
                    .map_err(|_| malformed("a line is not text"));
            }
            Some(_) => text.push(byte[0]),
            None if start && text.is_empty() => return Ok(None),
            None => return Err(malformed("the stream ended inside a message")),
        }
    }
    Err(malformed(&format!(
        "a line is longer than {max} bytes without a line feed"
    )))
}

/// A decimal number with no sign and no leading zero. A number too large for 64 bits is the
/// largest, so that the limits refuse it.
fn number(text: &str) -> Option<u64> {
    let canonical = !text.is_empty()
        && text.bytes().all(|b| b.is_ascii_digit())
        && (text == "0" || !text.starts_with('0'));
    canonical.then(|| text.parse().unwrap_or(u64::MAX))
}

fn head_of(head: &str) -> Result<(u64, u64), Fault> {
    head.strip_prefix("message ")
        .and_then(|rest| rest.split_once(' '))
        .and_then(|(hops, length)| Some((number(hops)?, number(length)?)))
        .ok_or_else(|| malformed("the head is not `message <hops> <length>` with plain numbers"))
}

fn hop_of(text: &str) -> Result<Hop, Fault> {
    let hop = text.split_once(' ').and_then(|(from, to)| {
        Some(Hop {
            from: Plug::from_text(from).ok()?,
            to: Plug::from_text(to).ok()?,
        })
    });
    hop.ok_or_else(|| malformed("a hop line is not two plugs with one space between"))
}

async fn body<R: StreamReader>(reader: &mut R, length: usize) -> Result<Vec<u8>, Fault> {
    let mut body = vec![0u8; length];
    let mut have = 0;
    while have < length {
        let room = (length - have).min(64 * 1024);
        match reader
            .read(&mut body[have..have + room])
            .await
            .map_err(Fault::Link)?
        {
            Some(n) => have += n,
            None => return Err(malformed("the stream ended inside a message")),
        }
    }
    Ok(body)
}

#[cfg(test)]
mod tests {
    use core::future::Future;

    use super::*;

    /// A reader over bytes in a vector, then the end, or an error when the bytes run out.
    #[derive(Debug)]
    struct Bytes(Vec<u8>, usize, bool);

    impl StreamReader for Bytes {
        fn read(
            &mut self,
            buf: &mut [u8],
        ) -> impl Future<Output = conky_link::Result<Option<usize>>> + Send {
            let n = buf.len().min(self.0.len() - self.1).min(3);
            buf[..n].copy_from_slice(&self.0[self.1..self.1 + n]);
            self.1 += n;
            let out = if n > 0 {
                Ok(Some(n))
            } else if self.2 {
                Err(conky_link::Error::LinkLost)
            } else {
                Ok(None)
            };
            async move { out }
        }
    }

    fn plug(seed: u8, port: &str) -> Plug {
        let identity = conky_link::Secret::from_bytes([seed; 32]).identity();
        Plug::new(identity, port).unwrap()
    }

    fn hop() -> Hop {
        Hop {
            from: plug(1, "news"),
            to: plug(2, "take"),
        }
    }

    async fn read_all(bytes: Vec<u8>) -> Result<Option<Message>, Fault> {
        read(&mut Bytes(bytes, 0, false)).await
    }

    fn refusal(fault: Fault) -> (Reason, String) {
        match fault {
            Fault::Refuse(reason, said) => (reason, said),
            Fault::Link(e) => panic!("a link error: {e}"),
        }
    }

    #[tokio::test]
    async fn a_frame_is_written_and_read() {
        let mut message = Message::new(b"hello".to_vec());
        message.push_hop(hop());
        let bytes = encode(&message);
        let text = String::from_utf8(bytes.clone()).unwrap();
        assert_eq!(
            text,
            format!("message 1 5\n{} {}\nhello", hop().from, hop().to)
        );
        assert_eq!(read_all(bytes).await.unwrap(), Some(message));
    }

    #[tokio::test]
    async fn two_hops_and_no_body() {
        let mut message = Message::new(Vec::new());
        message.push_hop(hop());
        message.push_hop(Hop {
            from: plug(2, "news"),
            to: plug(3, "take"),
        });
        let bytes = encode(&message);
        assert!(bytes.starts_with(b"message 2 0\n"));
        assert_eq!(read_all(bytes).await.unwrap(), Some(message));
    }

    #[tokio::test]
    async fn the_end_at_the_start_of_a_frame() {
        assert!(read_all(Vec::new()).await.unwrap().is_none());
    }

    #[tokio::test]
    async fn heads_that_are_not_one() {
        let long = "x".repeat(33);
        for head in [
            "message 01 5\n",
            "message 1 05\n",
            "message  1 5\n",
            "message 1 -5\n",
            "message +1 5\n",
            "message 1\n",
            "message 1 5 6\n",
            "msg 1 5\n",
            "message a 5\n",
            "\n",
            long.as_str(),
        ] {
            let (reason, _) = refusal(read_all(head.as_bytes().to_vec()).await.unwrap_err());
            assert_eq!(reason, Reason::Malformed, "{head:?}");
        }
        // 31 bytes and a line feed fit; 32 without a line feed do not.
        let (reason, _) = refusal(read_all(vec![b'x'; 32]).await.unwrap_err());
        assert_eq!(reason, Reason::Malformed);
    }

    #[tokio::test]
    async fn a_hop_line_that_is_not_two_plugs() {
        let good = hop().from.to_text();
        for line in [
            "nothing".to_owned(),
            format!("{good}  {good}"),
            format!("{good} nothing"),
            format!("{good} {good} {good}"),
            format!("{} {}", "x".repeat(200), good),
        ] {
            let bytes = format!("message 1 1\n{line}\nx").into_bytes();
            let (reason, _) = refusal(read_all(bytes).await.unwrap_err());
            assert_eq!(reason, Reason::Malformed, "{line:?}");
        }
    }

    #[tokio::test]
    async fn the_limits_by_their_reason() {
        let (reason, said) = refusal(read_all(b"message 17 1\n".to_vec()).await.unwrap_err());
        assert_eq!(reason, Reason::Hops);
        assert!(said.contains("17"));
        let (reason, _) = refusal(read_all(b"message 1 1048577\n".to_vec()).await.unwrap_err());
        assert_eq!(reason, Reason::Size);
        // A number too large for 64 bits is refused by the limit, not as out of form.
        let huge = b"message 99999999999999999999 1\n".to_vec();
        let (reason, _) = refusal(read_all(huge).await.unwrap_err());
        assert_eq!(reason, Reason::Hops);
        // The limits themselves are allowed.
        let mut at_limit = b"message 16 0\n".to_vec();
        for _ in 0..16 {
            at_limit.extend_from_slice(format!("{} {}\n", hop().from, hop().to).as_bytes());
        }
        assert_eq!(read_all(at_limit).await.unwrap().unwrap().hops().len(), 16);
    }

    #[tokio::test]
    async fn the_stream_ends_inside_a_frame() {
        let line = format!("{} {}\n", hop().from, hop().to);
        for bytes in [
            b"message 1 5".to_vec(),
            format!("message 1 5\n{}", &line[..20]).into_bytes(),
            b"message 1 5\n".to_vec(),
            format!("message 1 5\n{line}hel").into_bytes(),
        ] {
            let (reason, said) = refusal(read_all(bytes).await.unwrap_err());
            assert_eq!(reason, Reason::Malformed);
            assert!(said.contains("ended inside a message"), "{said}");
        }
    }

    #[tokio::test]
    async fn a_failed_stream_is_the_links_error() {
        let mut broken = Bytes(b"message 1 5\n".to_vec(), 0, true);
        let Err(Fault::Link(e)) = read(&mut broken).await else {
            panic!("not a link error");
        };
        assert_eq!(e, conky_link::Error::LinkLost);
    }
}
