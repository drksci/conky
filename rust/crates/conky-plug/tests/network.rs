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
    a_plugged_slot_is_opened,
    a_port_that_is_not_a_slot,
    a_stopped_cell,
    re_pointed_while_running,
    an_empty_slot_is_opened,
    a_plugged_cell_that_is_not_running,
    a_plugged_port_of_another_type,
    a_plugged_cell_that_does_not_answer_in_time,
    the_default_settings,
    known_over_a_link,
    an_error_about_a_slot,
    a_default_said_in_one_line,
    no_address_in_the_description,
);

#[tokio::test]
async fn the_middleman_across_the_link() {
    if loopback() {
        common::the_middleman(&Network).await;
    }
}
