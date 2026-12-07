//! The suite against the network body on loopback. Each test skips with one line where loopback
//! cannot be bound.
mod common;

use common::*;

macro_rules! suite {
    ($($name:ident),* $(,)?) => {$(
        #[tokio::test]
        async fn $name() {
            if loopback() {
                common::$name(&Network).await;
            }
        }
    )*};
}

suite!(
    a_wire_is_opened,
    a_port_that_is_not_an_output,
    a_stopped_cell,
    an_empty_output,
    a_plugged_port_of_another_type,
    the_default_settings,
    a_wire_writes_nothing,
    received_at_an_input,
    a_message_on_the_stream,
    an_empty_body,
    a_body_that_is_too_long,
    an_error_about_an_output,
    one_hop,
    hops_through_a_middle_cell,
    a_last_hop_from_someone_else,
    a_last_hop_to_another_port,
    a_message_with_no_hops,
    a_head_that_is_not_one,
    too_many_hops_declared,
    too_large_a_body_declared,
    a_refusal_said_in_one_line,
    the_stream_ends_inside_a_message,
    three_messages_in_order,
    a_megabyte_message,
    finished_and_read,
    finished_and_refused,
    finished_and_not_answered,
    the_opener_closes_without_finishing,
    re_pointed_while_a_wire_is_open,
    a_wire_from_a_wall_port,
    a_wire_to_a_wall_port,
    an_empty_wall_port,
    refused_at_a_wall,
    refused_after_a_message,
    refused_by_a_room,
    done_held_back_then_written,
    done_held_back_then_refused,
);

#[tokio::test]
async fn the_exit_test_across_the_link() {
    if loopback() {
        common::the_exit_test(&Network).await;
    }
}
