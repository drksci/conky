//! Starting a cell through the room.

use std::sync::Arc;

use conky_cell::{Cell, Description, Life};
use conky_link::{Endpoint, Secret, Settings};
use conky_port::{Answerers, Board, Kind as PortKind};
use conky_wall::Onward;

use crate::{Error, Kind, Program, Report, Result, Room, Rooms, Said};

/// Starts `cell` through the room, and gives its life and the room used.
///
/// A cell that names no program is started through the wall as it is, with the answerers handed
/// in: its program half is the starter's code, and the room is `unconfined`. A cell that names a
/// program takes no answerers, which are refused, and the bytes handed in must have the digest it
/// names. With no bytes, with no engine in this build, or with no `component` in `rooms`, the cell
/// is still started through the wall with no answerers, so its inputs are refused `unanswered`,
/// and the room is `none` with the reason. The room used is handed to `report` as
/// [`Said::Room`], and each crossing refused at a wall port as [`Said::Refused`].
///
/// `holder`, `settings`, `open` and `onward` are the wall's.
#[allow(clippy::too_many_arguments)]
pub async fn start<E: Endpoint>(
    cell: &Arc<Cell<E>>,
    holder: Option<&Description>,
    settings: Settings,
    open: impl AsyncFnOnce(&Secret, Settings) -> conky_link::Result<E>,
    answerers: Answerers<E>,
    onward: Onward,
    report: Option<Report>,
    rooms: &Rooms,
    bytes: Option<&[u8]>,
) -> Result<(Life, Room)> {
    let description = cell.description();
    let name = description.name().to_owned();
    let program = Program::of(&description)?;
    let wall_report = report.clone().map(|report| -> conky_wall::Report {
        Arc::new(move |refusal| report(&Said::Refused(refusal.clone())))
    });
    let (answerers, room) = match &program {
        None => (
            answerers,
            Room {
                kind: Kind::Unconfined,
                line: format!(
                    "the program half of `{name}` is the starter's code, and nothing holds it: it is unconfined"
                ),
            },
        ),
        Some(program) => {
            if let Some(port) = answerers.ports().next() {
                let board = Board::of(&description)?;
                let inputs = board
                    .of_kind(PortKind::In)
                    .filter_map(|p| Some(format!("{} {}", board.short_name(p)?, p.name())))
                    .collect();
                return Err(Error::AnswererForProgram {
                    port: port.to_owned(),
                    ports: inputs,
                });
            }
            if let Some(bytes) = bytes {
                let given = Program::digest_of(bytes);
                if given != program.digest() {
                    return Err(Error::WrongBytes {
                        named: program.digest().to_owned(),
                        given,
                    });
                }
            }
            let line = match missing(&name, program, bytes.is_some(), rooms) {
                Some(line) => line,
                None => unreachable_without_the_component_room(),
            };
            (
                answerers,
                Room {
                    kind: Kind::None,
                    line,
                },
            )
        }
    };
    let life =
        conky_wall::start(cell, holder, settings, open, answerers, onward, wall_report).await?;
    if let Some(report) = &report {
        report(&Said::Room(room.clone()));
    }
    Ok((life, room))
}

/// Why the program half does not run here, in one line that says what to do, or `None` when
/// nothing is missing.
fn missing(name: &str, program: &Program, has_bytes: bool, rooms: &Rooms) -> Option<String> {
    let digest = program.digest();
    if !has_bytes {
        return Some(format!(
            "the program half of `{name}` does not run: the bytes of {digest} were not handed in, so hand the starter the bytes the description names"
        ));
    }
    if !cfg!(feature = "wasmtime") {
        return Some(format!(
            "the program half of `{name}` does not run: this build has no engine for components, so build with the feature `wasmtime`"
        ));
    }
    if !rooms.offers_component() {
        return Some(format!(
            "the program half of `{name}` does not run: the machine offers no room that runs a component, so list `- kind: component` under `rooms` in its local document"
        ));
    }
    None
}

/// With the feature and everything handed in, the component room runs the program half; it is
/// built by the next part of this layer, and until then the start says so.
fn unreachable_without_the_component_room() -> String {
    "the component room is not built yet: it comes with the next part of this layer".to_owned()
}
