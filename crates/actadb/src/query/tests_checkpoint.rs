use super::{Checkpoint, Query};

#[test]
fn debug_output_hides_query_and_position() {
    let checkpoint = Checkpoint::new(Query::event_types(["A"]), 7);
    assert_eq!(format!("{checkpoint:?}"), "Checkpoint { .. }");
}
