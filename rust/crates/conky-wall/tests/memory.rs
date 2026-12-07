//! The suite against the memory body.
mod common;

use common::*;

macro_rules! suite {
    ($($name:ident),* $(,)?) => {$(
        #[tokio::test]
        async fn $name() {
            common::$name(&Memory::new()).await;
        }
    )*};
}

suite!(
    a_cell_outside_cannot_open_a_held_cells_port,
    a_cell_outside_cannot_ask_a_held_cell,
    a_held_cell_reaches_its_holder_and_the_cells_beside_it,
    a_held_cell_cannot_wire_straight_out,
    a_cell_its_holder_does_not_hold,
    a_held_cell_opens_a_wall_port_of_its_holder,
    a_held_cell_at_a_port_that_does_not_admit_it,
    held_after_the_start,
    through_the_wall_inward,
    through_the_wall_outward,
    messages_cross_in_order,
    an_answerer_offered_for_a_wall_port,
    an_opener_the_wall_does_not_admit,
    admitted_at_one_socket_only,
    admitted_while_running,
    a_wall_port_with_no_plug,
    a_held_cell_that_is_not_running,
    the_report_of_an_opener_not_admitted,
    the_report_of_a_crossing_that_cannot_go_on,
    two_walls_deep,
    refused_at_the_inner_wall,
    the_inner_holder_cannot_be_skipped,
    an_error_about_a_wall_port,
    the_exit_test,
);
