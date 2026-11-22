use super::{ContextToken, Query};

#[test]
fn debug_output_hides_query_and_position() {
    let token = ContextToken::new(Query::event_types(["A"]), 7);
    assert_eq!(format!("{token:?}"), "ContextToken { .. }");
}
