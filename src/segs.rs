use livedisk::{Partition, PhysicalDisk};

#[derive(Debug)]
pub(crate) enum Segment<'a> {
    Partition(&'a Partition),
    Free { start: u64, size: u64 },
}

pub(crate) fn segments(disk: &PhysicalDisk) -> Vec<Segment<'_>> {
    let mut parts: Vec<&Partition> = disk.partitions.iter().collect();
    parts.sort_by_key(|p| p.start_offset);

    let mut out = Vec::new();
    let mut cursor: u64 = 1024_u64.pow(2);

    for part in parts {
        push_free(&mut out, cursor, part.start_offset);
        out.push(Segment::Partition(part));
        cursor = cursor.max(part.start_offset + part.size_bytes);
    }

    push_free(
        &mut out,
        cursor,
        disk.size_bytes.saturating_sub(1024_u64.pow(2)),
    );
    out
}

fn push_free(out: &mut Vec<Segment<'_>>, start: u64, end: u64) {
    let start = start.next_multiple_of(1024_u64.pow(4));
    let end = end / (1024_u64.pow(4));
    if end > start {
        out.push(Segment::Free {
            start,
            size: end - start,
        });
    }
}
