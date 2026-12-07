//! The suite against the memory body, and the scenarios that need the memory body's link.
mod common;

use common::*;
use conky_link::Error as LinkError;
use conky_wire::{Error, Message};

macro_rules! suite {
    ($($name:ident),* $(,)?) => {$(
        #[tokio::test]
        async fn $name() {
            common::$name(&Memory::new()).await;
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
    a_loop_is_stopped,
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
    the_exit_test,
);

/// The link under the wire is cut after one message: the memory body's link can be cut on
/// purpose, and the network body's cannot.
#[tokio::test]
async fn cut_after_one_message() {
    let body = Memory::new();
    let (src, src_life, dst, dst_life, mut events, settings) = cut_rig(&body).await;
    let (mut sender, _) = wire_of(&*src, &settings).await;
    sender.send(Message::new(b"a".to_vec())).await.unwrap();
    let Event::Got(message) = next(&mut events).await else {
        panic!("no message");
    };
    assert_eq!(message.body(), b"a");
    sender.connection().link().cut();
    assert_eq!(
        next(&mut events).await,
        Event::Failed(Error::Link(LinkError::LinkLost))
    );
    let err = sender.send(Message::new(b"b".to_vec())).await;
    assert_eq!(err, Err(Error::Link(LinkError::LinkLost)));
    assert_eq!(
        sender.finish(patience()).await,
        Err(Error::Link(LinkError::LinkLost))
    );
    stop::<Memory>(&src, src_life).await;
    stop::<Memory>(&dst, dst_life).await;
}

async fn cut_rig(
    body: &Memory,
) -> (
    std::sync::Arc<conky_cell::Cell<<Memory as Body>::E>>,
    tokio::task::JoinHandle<()>,
    std::sync::Arc<conky_cell::Cell<<Memory as Body>::E>>,
    tokio::task::JoinHandle<()>,
    Events,
    conky_plug::Settings,
) {
    let directory = Directory::new();
    let (to, events) = channel();
    let src = source::<Memory>(1, "src");
    let src_life = serving(body, &src, &[], conky_port::Answerers::new()).await;
    let dst = taker::<Memory>(2, "dst");
    let dst_life = serving(body, &dst, &[1], wire_taker::<Memory>("take", id(2), &to)).await;
    directory.note(&*dst);
    conky_plug::plug(&*src, "news", &plug_to(2, "take")).unwrap();
    let settings = directory.settings(std::sync::Arc::default());
    (src, src_life, dst, dst_life, events, settings)
}
