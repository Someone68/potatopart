use std::collections::BTreeMap;

use color_eyre::eyre::{Ok, OptionExt, Result, eyre};
use gpt::{disk::LogicalBlockSize, partition::Partition};
use uuid::Uuid;

#[derive(Debug)]
enum Operation {
    NewTable,
    Create {
        guid: Uuid,
        start: u64,
        size: u64,
        name: String,
    },
    Delete {
        guid: Uuid,
    },
    Format {
        guid: Uuid,
    },
}

pub type PartTable = BTreeMap<u32, Partition>;

pub struct Pending {
    original: Option<PartTable>,
    size: u64,
    lbs: LogicalBlockSize,
    operations: Vec<Operation>,
}

impl Pending {
    pub fn new(original: Option<PartTable>, disk_size: u64, lbs: LogicalBlockSize) -> Self {
        Self {
            original,
            size: disk_size,
            lbs,
            operations: Vec::new(),
        }
    }

    pub fn push(&mut self, op: Operation) -> Result<()> {
        self.operations.push(op);
        if let Err(e) = self.layout() {
            self.operations.pop();
            return Err(e);
        }
        Ok(())
    }

    pub fn layout(&self) -> Result<PartTable> {
        let mut table = self.original.clone();
        for op in &self.operations {
            if let Operation::NewTable = op {
                table = Some(PartTable::new());
                continue;
            }
            let t = table
                .as_mut()
                .ok_or_eyre("Not GPT. Overwrite with new table first.")?;
            match op {
                Operation::NewTable => unreachable!(),
                Operation::Create {
                    guid,
                    start,
                    size,
                    name,
                } => self.create(t, *guid, *start, *size, name)?,
                Operation::Delete { guid } => {
                    let id = find(t, *guid)?;
                    t.remove(&id);
                }
                Operation::Format { guid } => {
                    find(t, *guid)?;
                }
            }
        }
        Ok(table.unwrap_or_default())
    }

    pub fn create(
        &self,
        t: &mut PartTable,
        guid: Uuid,
        start: u64,
        size: u64,
        name: &str,
    ) -> Result<()> {
        todo!();
    }

    pub fn write_data(&self, path: &str) -> Result<()> {
        todo!();
    }
}

fn find(t: &PartTable, guid: Uuid) -> Result<u32> {
    t.iter()
        .find(|(_, p)| p.part_guid == guid)
        .map(|(id, _)| *id)
        .ok_or_else(|| eyre!("no such partition"))
}
