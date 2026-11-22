use redb::TableDefinition;

pub(crate) const TYPE_INDEX: TableDefinition<(&str, u64), ()> = TableDefinition::new("type_index");
