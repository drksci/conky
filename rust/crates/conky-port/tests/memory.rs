//! The suite against the memory body, and the scenarios only the memory body can hold.
mod common;

use common::*;
use conky_link::{Connection, Endpoint, Error as LinkError, Settings, StreamReader, StreamWriter};
use conky_port::{LABEL, open};

macro_rules! suite {
    ($($name:ident),* $(,)?) => {$(
        #[tokio::test]
        async fn $name() {
            common::$name(&Memory::new()).await;
        }
    )*};
}

suite!(
    the_same_listing_on_the_memory_body,
    a_cell_that_declares_no_ports,
    a_listing_that_is_not_a_board,
    an_answerer_for_a_declared_input,
    an_answerer_for_a_port_the_board_does_not_declare,
    an_input_with_no_answerer,
    a_stream_is_opened_and_answered,
    a_bare_endpoint_opens_a_port,
    an_opener_that_does_not_wait,
    the_same_exchange_over_both_bodies,
    a_megabyte_through_a_port,
    labels_that_differ,
    bytes_that_are_not_the_type,
    a_port_the_cell_does_not_have,
    the_wrong_type,
    a_port_that_takes_nothing_in,
    the_board_comes_back_with_the_refusal,
    a_first_line_that_is_not_one,
    a_refusal_that_names_another_identity,
    an_answer_that_is_neither,
    a_label_that_is_not_a_port,
    bytes_behind_a_refused_first_line,
    each_answerer_gets_its_own_streams,
    an_opener_that_is_not_admitted,
    a_wall_port_is_answered_as_an_input_is,
    a_wall_port_with_no_answerer,
    from_a_wall_port_to_an_input,
    an_opener_the_port_does_not_admit,
    an_input_with_no_list,
    admitted_while_running,
    a_refusal_reported,
    from_an_output_to_an_input,
    from_a_slot_to_an_input,
    opening_from_a_port_that_is_not_an_output,
    an_output_of_another_type,
    opening_from_a_stopped_cell,
    two_streams_on_one_connection,
    an_endpoint_that_has_no_board,
    an_error_after_a_refusal,
    a_refusal_after_a_rewrite,
);

#[tokio::test]
async fn a_stalled_opener_and_a_second_one() {
    let body = Memory::new();
    let log = Log::default();
    let (cell, life) = greeter(&body, 1, &[2, 3], &log).await;
    let first = plain(&body, 2, Settings::new()).await;
    let connection = first
        .dial(cell.identity(), &cell.addresses(), LABEL, DIAL)
        .await
        .unwrap();
    connection.link().stall();
    let mut stream = connection.open_stream().await.unwrap();
    stream.write(b"greet text/plain\n").await.unwrap();
    let second = plain(&body, 3, Settings::new()).await;
    let mut opened = open(
        &second,
        dial(cell.identity(), &cell.addresses()),
        "greet",
        "text/plain",
        patience(),
    )
    .await
    .unwrap();
    opened.stream.finish().await.unwrap();
    assert_eq!(opened.stream.read_to_end().await.unwrap(), b"hi");
    connection.link().resume();
    cell.stop().await;
    life.await.unwrap();
}

#[tokio::test]
async fn cut_in_the_middle_of_a_ports_stream() {
    let body = Memory::new();
    let log = Log::default();
    let (cell, life) = greeter(&body, 1, &[2], &log).await;
    let asker = plain(&body, 2, Settings::new()).await;
    let connection = asker
        .dial(cell.identity(), &cell.addresses(), LABEL, DIAL)
        .await
        .unwrap();
    // The first line, the answer and half of what follows pass, and then the link is cut. Bytes
    // are counted over the connection, both ways.
    let line = b"greet text/plain\n";
    connection.link().cut_after(line.len() as u64 + 3 + 50);
    let mut stream = connection.open_stream().await.unwrap();
    stream.write(line).await.unwrap();
    let mut said = [0u8; 3];
    assert_eq!(stream.read(&mut said).await.unwrap(), Some(3));
    let _ = stream.write(&[7u8; 100]).await;
    let _ = stream.finish().await;
    let answerer = tokio::time::timeout(std::time::Duration::from_secs(5), async {
        loop {
            if let Some(seen) = log.lock().unwrap().first().cloned() {
                return seen;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    assert_eq!(answerer.read, Err(LinkError::LinkLost));
    assert_eq!(stream.read_to_end().await, Err(LinkError::LinkLost));
    cell.stop().await;
    life.await.unwrap();
}

#[tokio::test]
async fn the_thirty_third_stream_waits_for_a_place() {
    let body = Memory::new();
    let (cell, life) = greeter(&body, 1, &[2], &Log::default()).await;
    let asker = plain(&body, 2, Settings::new()).await;
    let connection = asker
        .dial(cell.identity(), &cell.addresses(), LABEL, DIAL)
        .await
        .unwrap();
    let mut held = Vec::new();
    for _ in 0..conky_port::MAX_STREAMS {
        let mut stream = connection.open_stream().await.unwrap();
        stream.write(b"greet text/plain\n").await.unwrap();
        held.push(stream);
    }
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    let mut waiting = connection.open_stream().await.unwrap();
    waiting.write(b"ask text/plain\n").await.unwrap();
    let mut byte = [0u8; 1];
    let read = waiting.read_within(&mut byte, impatience()).await;
    assert_eq!(read, Err(LinkError::TimedOut));
    let mut done = held.pop().unwrap();
    done.finish().await.unwrap();
    assert_eq!(done.read_to_end().await.unwrap(), b"ok\nhi");
    assert!(
        waiting
            .read_within(&mut byte, patience())
            .await
            .unwrap()
            .is_some()
    );
    cell.stop().await;
    life.await.unwrap();
}
