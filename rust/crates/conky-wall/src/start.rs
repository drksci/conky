//! Starting a cell through the wall.

use std::sync::Arc;

use conky_cell::{Admitting, Cell, Description, Life};
use conky_link::{Endpoint, Identity, Secret, Settings};
use conky_port::{Answerers, Board, Kind, Reason, Refusal as PortRefusal};

use crate::{Error, Onward, Refusal, Report, Result, Wall, Why, socket, wall::holds_of};

/// Starts `cell` through the wall.
///
/// The wall is read from the cell's description, and the wall port of every `wall` entry is
/// answered by the wall. An answerer for a wall port, or for a port that is not an input, is
/// refused, and so is a description whose wall cannot be read.
///
/// With `holder`, the description of the cell's holder, the cell is held. The holder's `holds`
/// must list it. At the link it then admits exactly the holder, the cells beside it and the cells
/// it holds, whatever its own `admit` lists name, and dials only those; which of its ports each
/// may open is still decided by each port's `admit`. The set is read from the holder's
/// description now and is not read again, except that the cells the cell itself holds are read at
/// each connection. With no holder, the cell admits what its lists name, as the port layer says,
/// and the cells its description's `holds` lists, read at each connection, so that a cell it
/// holds can reach it.
///
/// `onward` is how the wall goes on from a wall port, and `report` is handed each crossing
/// refused at a wall port, by its list or because it cannot go on. The rest is the port layer's
/// start.
pub async fn start<E: Endpoint>(
    cell: &Arc<Cell<E>>,
    holder: Option<&Description>,
    settings: Settings,
    open: impl AsyncFnOnce(&Secret, Settings) -> conky_link::Result<E>,
    answerers: Answerers<E>,
    onward: Onward,
    report: Option<Report>,
) -> Result<conky_cell::Life> {
    let description = cell.description();
    let wall = Wall::of(&description)?;
    let board = Board::of(&description)?;
    let listing = |board: &Board| -> Vec<String> {
        board
            .ports()
            .iter()
            .filter(|p| matches!(p.kind(), Kind::In | Kind::Wall))
            .filter_map(|p| Some(format!("{} {}", board.short_name(p)?, p.name())))
            .collect()
    };
    for port in answerers.ports() {
        let declared = board.ports().iter().find(|p| p.name() == port);
        match declared.map(conky_port::Port::kind) {
            Some(Kind::Wall) => {
                return Err(Error::AnswererForWallPort {
                    port: port.to_owned(),
                    ports: listing(&board),
                });
            }
            Some(Kind::In) => {}
            _ => {
                return Err(Error::NotAnInput {
                    port: port.to_owned(),
                    ports: listing(&board),
                });
            }
        }
    }
    let inside = match holder {
        Some(holder) => Some(inside_of(&description, holder)?),
        None => None,
    };
    let settings = inside
        .iter()
        .flatten()
        .fold(settings, |settings, identity| settings.dial(*identity));
    let admitting: Admitting = match inside {
        Some(inside) => Arc::new(move |description, _| {
            let mut list = inside.clone();
            add_held(description, &mut list);
            list
        }),
        None => Arc::new(|description, mut list| {
            add_held(description, &mut list);
            list
        }),
    };
    let answerers = wall.ports().iter().fold(answerers, |answerers, slot| {
        let (cell, onward, report) = (cell.clone(), onward.clone(), report.clone());
        answerers.at(slot.port().name(), move |incoming| {
            socket::cross(incoming, cell.clone(), onward.clone(), report.clone())
        })
    });
    let walls: Vec<String> = wall
        .ports()
        .iter()
        .map(|slot| slot.port().name().to_owned())
        .collect();
    let refused: Option<conky_port::Report> = report.map(|report| -> conky_port::Report {
        Arc::new(move |refusal: &PortRefusal| {
            if refusal.reason == Reason::Admit && walls.contains(&refusal.port) {
                report(&Refusal {
                    port: refusal.port.clone(),
                    opener: refusal.opener,
                    tried: None,
                    why: Why::NotAdmitted,
                });
            }
        })
    });
    let life: Life =
        conky_port::start_with(cell, settings, open, answerers, refused, admitting).await?;
    Ok(life)
}

/// The identities a held cell admits and dials: its holder, the cells beside it and the cells it
/// holds. The holder's `holds` must list the cell.
fn inside_of(own: &Description, holder: &Description) -> Result<Vec<Identity>> {
    let beside = holds_of(holder)?;
    if !beside.contains(&own.identity()) {
        return Err(Error::NotHeldBy {
            cell: own.identity(),
            holder: holder.identity(),
        });
    }
    let mut inside = vec![holder.identity()];
    inside.extend(beside.into_iter().filter(|i| *i != own.identity()));
    add_held(own, &mut inside);
    Ok(inside)
}

/// Adds the cells the description's `holds` lists, as it is now. A `holds` that cannot be read
/// adds nobody.
fn add_held(description: &Description, list: &mut Vec<Identity>) {
    for identity in holds_of(description).unwrap_or_default() {
        if !list.contains(&identity) {
            list.push(identity);
        }
    }
}
