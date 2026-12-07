//! What answers at a wall port: one crossing, from the stream the port layer let through.

use std::sync::Arc;

use conky_cell::Cell;
use conky_link::{Connection, Endpoint};
use conky_plug::Why as PlugWhy;
use conky_port::Incoming;
use conky_wire::{Error as WireError, Reason, Receiver, Wired};

use crate::{Onward, Refusal, Report, Why};

/// Carries one crossing: opens a wire on the same wall port, and sends on each message the
/// stream brings, in order, with one hop added from the wall port. A crossing that cannot go on is
/// refused to the opener with `wall` or `hops`, before any message when no wire could be opened,
/// and handed to the report. At the end the wire on is finished, and the opener is told `done`
/// only when that finish succeeded, and `refused: wall` otherwise.
pub(crate) async fn cross<E: Endpoint>(
    incoming: Incoming<<E::Connection as Connection>::Stream>,
    cell: Arc<Cell<E>>,
    onward: Onward,
    report: Option<Report>,
) {
    let port = incoming.port.clone();
    let opener = incoming.opener;
    let mut receiver = Receiver::new(incoming, cell.identity()).holding_done();
    let tell = |tried, why| {
        if let Some(report) = &report {
            report(&Refusal {
                port: port.clone(),
                opener,
                tried,
                why,
            });
        }
    };
    let wired = conky_wire::open(&cell, &port, &onward.settings, (onward.deadline)()).await;
    let mut sender = match wired {
        Ok(Wired::Open(sender, _)) => sender,
        Ok(Wired::Default(defaulted)) => {
            let why = match defaulted.why {
                PlugWhy::Failed(e) => Why::NotOpened(e),
                _ => Why::NoPlug,
            };
            tell(defaulted.tried, why);
            let detail = format!("the wall port `{port}` could not go on");
            let _ = receiver.refuse_with(Reason::Wall, detail).await;
            return;
        }
        Err(e) => {
            tell(None, Why::NotSent(e));
            let detail = format!("the wall port `{port}` could not open a wire on");
            let _ = receiver.refuse_with(Reason::Wall, detail).await;
            return;
        }
    };
    loop {
        match receiver.receive().await {
            Ok(Some(message)) => {
                if let Err(e) = sender.send(message).await {
                    let reason = match e {
                        WireError::TooManyHops { .. } => Reason::Hops,
                        _ => Reason::Wall,
                    };
                    tell(plug_of(&cell, &port), Why::NotSent(e));
                    let detail = format!("the wall port `{port}` could not send the message on");
                    let _ = receiver.refuse_with(reason, detail).await;
                    sender.close().await;
                    return;
                }
            }
            Ok(None) => {
                // `done` goes to the opener only when what lies beyond has taken every message,
                // so a crossing is not cut short when the opener closes its connection.
                match sender.finish((onward.deadline)()).await {
                    Ok(()) => receiver.done().await,
                    Err(e) => {
                        tell(plug_of(&cell, &port), Why::NotFinished(e));
                        let detail =
                            format!("what lies beyond `{port}` did not take every message");
                        let _ = receiver.refuse_with(Reason::Wall, detail).await;
                    }
                }
                return;
            }
            // The opener's own frame was refused, or its link failed: nothing is said further.
            Err(_) => {
                sender.close().await;
                return;
            }
        }
    }
}

/// The plug the wall port holds now.
fn plug_of<E: Endpoint>(cell: &Cell<E>, port: &str) -> Option<conky_plug::Plug> {
    crate::Wall::of(&cell.description())
        .ok()?
        .ports()
        .iter()
        .find(|slot| slot.port().name() == port)?
        .plug()
        .cloned()
}
