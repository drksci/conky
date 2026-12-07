//! The component room's scenarios against the network body. Needs the feature `wasmtime`.
#![cfg(feature = "wasmtime")]
mod common;

use common::*;

macro_rules! suite {
    ($($name:ident),* $(,)?) => {$(
        #[tokio::test]
        async fn $name() {
            if !loopback() {
                return;
            }
            common::$name(&Network).await;
        }
    )*};
}

suite!(
    a_component_that_does_not_answer_the_interface,
    bytes_that_are_not_the_program,
    an_error_about_the_program_s_bytes,
    a_component_room,
    a_message_taken_and_sent_on,
    messages_taken_in_order,
    the_hops_a_message_took_are_handed_in,
    a_send_on_an_empty_output,
    a_send_on_a_port_that_is_not_an_output,
    a_send_to_its_own_cell,
    a_program_half_that_describes_itself,
    a_component_that_tries_to_read_a_file,
    a_component_that_tries_to_open_a_socket,
    a_component_that_imports_what_it_never_calls,
    a_message_refused_by_the_program_half,
    a_trap,
    a_program_half_in_a_loop,
    a_guest_written_in_c,
    a_held_program_half_cannot_send_straight_out,
    a_held_program_half_through_its_holder_s_wall,
    the_exit_test,
);
