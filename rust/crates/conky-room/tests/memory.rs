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
    the_starter_s_own_code,
    answerers_for_a_cell_in_a_room,
    no_bytes_handed_in,
    a_machine_that_offers_no_component_room,
);
