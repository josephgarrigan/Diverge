//! A run's event stream, read.

use diverge_sdk::MAX_VALUE_SIZE;

/// One event of the stream.
#[derive(Debug, PartialEq, Eq)]
pub enum Event {
    /// Its data, as the program wrote it.
    Data(Vec<u8>),
    /// Its data is over [`MAX_VALUE_SIZE`], and was not kept.
    TooLarge,
}

/// The reader of a `text/event-stream`, of which only the data matters
/// here. The rules, the standard's:
///
/// 1. A line ends at a line feed, a carriage return, or the two as
///    one, wherever the pieces the stream arrives in are cut. A byte
///    order mark before the first line is no part of it.
/// 2. A line `data`, with what follows its colon and at most one space,
///    is data; several in one event are joined with a line feed. Every
///    other field, and a comment, is passed over.
/// 3. An empty line ends the event. One with no data is none, and so is
///    one whose data is empty, which is no chunk; one the stream ends in
///    the middle of is none either.
///
/// And two of its own:
///
/// 4. **Each byte is read once.** What an event costs is its size,
///    however many pieces it arrives in.
/// 5. **No more than the limit is kept.** What is past it is let go as it
///    arrives, and the event is [`Event::TooLarge`].
#[derive(Default)]
pub struct Events {
    /// The line under way: as much of it as rule 5 keeps.
    line: Vec<u8>,
    /// The line under way was cut by rule 5.
    cut: bool,
    /// The event's data so far, where it has any.
    data: Option<Vec<u8>>,
    /// The event is over the limit.
    over: bool,
    /// The last line ended at a carriage return, which a line feed next
    /// belongs to.
    returned: bool,
    /// The first line has ended.
    begun: bool,
}

/// The longest a line's part before its data is: `data`, the colon, the
/// space, and a byte order mark.
const FIELD: usize = 9;

/// The byte order mark, in UTF-8.
const MARK: &[u8] = b"\xEF\xBB\xBF";

impl Events {
    /// One piece of the stream, and the events it ends, in order.
    pub fn read(&mut self, mut piece: &[u8]) -> Vec<Event> {
        let mut events = Vec::new();
        if self.returned && !piece.is_empty() {
            self.returned = false;
            piece = piece.strip_prefix(b"\n").unwrap_or(piece);
        }
        while let Some(end) = piece.iter().position(|byte| matches!(byte, b'\n' | b'\r')) {
            self.keep(&piece[..end]);
            events.extend(self.end());
            let returned = piece[end] == b'\r';
            piece = &piece[end + 1..];
            if returned {
                match piece.strip_prefix(b"\n") {
                    Some(rest) => piece = rest,
                    None => self.returned = piece.is_empty(),
                }
            }
        }
        self.keep(piece);
        events
    }

    /// More of the line under way: rule 5.
    fn keep(&mut self, bytes: &[u8]) {
        let room = (MAX_VALUE_SIZE + FIELD).saturating_sub(self.line.len());
        self.cut |= bytes.len() > room;
        self.line.extend_from_slice(&bytes[..bytes.len().min(room)]);
    }

    /// The line under way has ended: rules 2 and 3, and the event it
    /// ends, where it does.
    fn end(&mut self) -> Option<Event> {
        let whole = std::mem::take(&mut self.line);
        let cut = std::mem::take(&mut self.cut);
        let mut line = whole.as_slice();
        if !std::mem::replace(&mut self.begun, true) {
            line = line.strip_prefix(MARK).unwrap_or(line);
        }
        if line.is_empty() {
            let data = self.data.take().filter(|data| !data.is_empty());
            return match std::mem::take(&mut self.over) {
                true => Some(Event::TooLarge),
                false => data.map(Event::Data),
            };
        }
        let value = match line.strip_prefix(b"data") {
            Some([]) => &[],
            Some([b':', b' ', value @ ..]) | Some([b':', value @ ..]) => value,
            _ => return None,
        };
        let held = self.data.as_ref().map_or(0, |data| data.len() + 1);
        if cut || self.over || held + value.len() > MAX_VALUE_SIZE {
            self.over = true;
            self.data = None;
            return None;
        }
        match &mut self.data {
            Some(data) => {
                data.push(b'\n');
                data.extend_from_slice(value);
            }
            None => self.data = Some(value.to_vec()),
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(pieces: &[&[u8]]) -> Vec<Event> {
        let mut events = Events::default();
        pieces.iter().flat_map(|piece| events.read(piece)).collect()
    }

    fn data(text: &str) -> Event {
        Event::Data(text.as_bytes().to_vec())
    }

    #[test]
    fn rules_1_to_3() {
        let stream = "\u{feff}data: a\n\n: note\ndata:b\r\nevent: x\r\ndata:  c\r\n\r\ndata\n\nid: 1\n\ndata: d\r\rdata: \u{1F600}\n\ndata: cut";
        let wanted = vec![data("a"), data("b\n c"), data("d"), data("\u{1F600}")];
        assert_eq!(all(&[stream.as_bytes()]), wanted);
        for size in 1..6 {
            assert_eq!(all(&stream.as_bytes().chunks(size).collect::<Vec<_>>()), wanted, "in pieces of {size}");
        }
    }

    #[test]
    fn rule_5() {
        let line = |size: usize| [b"data: ".as_slice(), &vec![b'x'; size], b"\n"].concat();
        let read = |lines: &[Vec<u8>]| {
            let stream = [lines.concat(), b"\ndata: next\n\n".to_vec()].concat();
            let mut events = Events::default();
            let read: Vec<Event> = stream.chunks(1 << 16).flat_map(|piece| events.read(piece)).collect();
            assert_eq!(read.last(), Some(&data("next")));
            assert_eq!(read.len(), 2);
            matches!(&read[0], Event::TooLarge)
        };
        assert!(!read(&[line(MAX_VALUE_SIZE)]));
        assert!(read(&[line(MAX_VALUE_SIZE + 1)]));
        assert!(read(&[line(MAX_VALUE_SIZE * 2), line(1)]));
        assert!(!read(&[line(MAX_VALUE_SIZE - 2), line(1)]));
        assert!(read(&[line(MAX_VALUE_SIZE - 1), line(1)]));
    }
}
