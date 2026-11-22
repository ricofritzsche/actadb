use redb::TableDefinition;

pub(crate) const RECORDS: TableDefinition<u64, &[u8]> = TableDefinition::new("records");
