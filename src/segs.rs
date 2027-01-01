use livedisk::{Partition, PhysicalDisk};

const MIB: u64 = 1024 * 1024;

#[derive(Debug)]
pub(crate) enum Segment<'a> {
    Partition(&'a Partition),
    Free { start: u64, size: u64 },
}

pub(crate) fn segments(partitions: &[Partition], disk_size: u64) -> Vec<Segment<'_>> {
    let mut parts: Vec<&Partition> = partitions.iter().collect();
    parts.sort_by_key(|p| p.start_offset);

    let mut out = Vec::new();
    let mut cursor: u64 = MIB;

    for part in parts {
        push_free(&mut out, cursor, part.start_offset);
        out.push(Segment::Partition(part));
        cursor = cursor.max(part.start_offset + part.size_bytes);
    }

    push_free(&mut out, cursor, disk_size.saturating_sub(1024_u64.pow(2)));
    out
}

fn push_free(out: &mut Vec<Segment<'_>>, start: u64, end: u64) {
    let start = start.next_multiple_of(MIB);
    let end = end / MIB * MIB;
    if end > start {
        out.push(Segment::Free {
            start,
            size: end - start,
        });
    }
}
