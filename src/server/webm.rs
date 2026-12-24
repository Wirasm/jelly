//! The smallest WebM file that plays and seeks: one VP9 track. Every element is
//! an id, a size and its content (https://www.matroska.org/technical/elements.html).

pub(super) struct Chunk {
    pub(super) ms: u64,
    /// Can be shown without the ones before it.
    pub(super) key: bool,
    pub(super) data: Vec<u8>,
}

fn element(id: u32, content: &[u8]) -> Vec<u8> {
    let id = id.to_be_bytes();
    let mut out = id[id.iter().position(|b| *b != 0).unwrap_or(3)..].to_vec();
    // A size of eight bytes: its first byte is only the mark that says so.
    out.extend((content.len() as u64 | 1 << 56).to_be_bytes());
    out.extend(content);
    out
}

fn number(id: u32, n: u64) -> Vec<u8> {
    element(id, &n.to_be_bytes())
}

/// `chunks` in order, the first a key one, as a file that lasts `ms`.
pub(super) fn webm(width: u32, height: u32, ms: u64, chunks: &[Chunk]) -> Vec<u8> {
    let header = element(0x1A45DFA3, &[element(0x4282, b"webm"), number(0x4287, 4), number(0x4285, 2)].concat());
    let info = element(0x1549A966, &[number(0x2AD7B1, 1_000_000), element(0x4489, &(ms as f64).to_be_bytes()), element(0x4D80, b"jelly"), element(0x5741, b"jelly")].concat());
    let picture = element(0xE0, &[number(0xB0, width.into()), number(0xBA, height.into())].concat());
    let tracks = element(0x1654AE6B, &element(0xAE, &[number(0xD7, 1), number(0x73C5, 1), number(0x83, 1), element(0x86, b"V_VP9"), picture].concat()));
    // A cluster starts at every key chunk, so a player can start at any of them.
    let clusters: Vec<(u64, Vec<u8>)> = chunks.chunk_by(|_, next| !next.key).map(|part| {
        let start = part[0].ms;
        let blocks = part.iter().flat_map(|c| {
            let mut block = vec![0x81];
            block.extend(((c.ms - start) as i16).to_be_bytes());
            block.push(if c.key { 0x80 } else { 0 });
            block.extend(&c.data);
            element(0xA3, &block)
        });
        (start, element(0x1F43B675, &number(0xE7, start).into_iter().chain(blocks).collect::<Vec<u8>>()))
    }).collect();
    // The cues say where each cluster is, and come first, so a player finds them. Their
    // own length does not depend on what they say.
    let cues = |first: usize| {
        let mut at = first;
        element(0x1C53BB6B, &clusters.iter().flat_map(|(start, cluster)| {
            let cue = element(0xBB, &[number(0xB3, *start), element(0xB7, &[number(0xF7, 1), number(0xF1, at as u64)].concat())].concat());
            at += cluster.len();
            cue
        }).collect::<Vec<u8>>())
    };
    let first = info.len() + tracks.len() + cues(0).len();
    let segment = [info, tracks, cues(first), clusters.iter().flat_map(|(_, c)| c.iter().copied()).collect()].concat();
    [header, element(0x18538067, &segment)].concat()
}
