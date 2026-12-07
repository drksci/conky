//! The component room with the engine: Wasmtime, with the component model, async calls and fuel.

use std::sync::Arc;

use conky_cell::Cell;
use conky_link::Endpoint;
use conky_plug::Plugs;
use conky_port::{Answerers, Board, Incoming, Kind as PortKind};
use conky_wall::Onward;
use conky_wire::{Message, Reason, Receiver, Wired};

use wasmtime::{
    Config, Engine, Store,
    component::{Component, Linker},
};

use lock::Lock;

use crate::{Error, Kind, Program, Report, Result, Room, Rooms, Said};

mod lock;

mod bindings {
    wasmtime::component::bindgen!({
        path: "wit/room.wit",
        world: "cell",
        imports: { default: async },
        exports: { default: async },
    });
}

use bindings::conky::room::board::{self, Hop};

/// How many units of fuel a call runs before it yields to its caller.
const YIELD_EVERY: u64 = 10_000;

/// What a program half reaches: the cell it is the program of.
struct State<E: Endpoint> {
    cell: Arc<Cell<E>>,
    onward: Onward,
}

/// The one instance of a program half, behind one lock for the whole cell. It is none once the
/// program half has trapped.
struct Guest<E: Endpoint> {
    store: Store<State<E>>,
    program: bindings::Cell,
}

type Shared<E> = Arc<Lock<Option<Guest<E>>>>;

impl<E: Endpoint> board::Host for State<E> {
    async fn describe(&mut self) -> String {
        self.cell.description().to_text()
    }

    async fn send(&mut self, port: String, body: Vec<u8>) -> core::result::Result<(), String> {
        let description = self.cell.description();
        let plugs = Plugs::of(&description).map_err(|e| e.to_string())?;
        let Some(output) = plugs.outputs().iter().find(|o| o.port().name() == port) else {
            let outputs: Vec<String> = plugs
                .outputs()
                .iter()
                .map(|o| format!("{} {}", o.short_name(), o.port().name()))
                .collect();
            return Err(format!(
                "`{port}` is not an output of this cell: send on one of its outputs ({})",
                if outputs.is_empty() {
                    "none".to_owned()
                } else {
                    outputs.join("; ")
                }
            ));
        };
        if output
            .plug()
            .is_some_and(|plug| plug.identity() == self.cell.identity())
        {
            return Err(format!(
                "a program half cannot send to its own cell, because `{port}` is plugged to the cell itself and the send would wait on itself: plug `{port}` to another cell"
            ));
        }
        let wired = conky_wire::open(
            &self.cell,
            &port,
            self.onward.settings(),
            self.onward.deadline(),
        )
        .await
        .map_err(|e| e.to_string())?;
        match wired {
            Wired::Default(defaulted) => Err(defaulted.to_string()),
            Wired::Open(mut sender, _) => {
                if let Err(e) = sender.send(Message::new(body)).await {
                    sender.close().await;
                    return Err(e.to_string());
                }
                sender
                    .finish(self.onward.deadline())
                    .await
                    .map_err(|e| e.to_string())
            }
        }
    }
}

/// The engine: the component model, async calls and fuel on.
fn engine() -> Result<Engine> {
    let mut config = Config::new();
    config.wasm_component_model(true).consume_fuel(true);
    Engine::new(&config).map_err(|e| not_a_program("", &e))
}

fn not_a_program(digest: &str, why: &wasmtime::Error) -> Error {
    Error::NotAProgram {
        digest: digest.to_owned(),
        why: one_line(why),
    }
}

/// An error in one line.
fn one_line(e: &wasmtime::Error) -> String {
    format!("{e:#}")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Runs the program half: the digest is known to be right. The component is compiled, checked
/// against the linker that defines the board and makes every other import a trap, and
/// instantiated in a store with the most fuel and a yield every 10,000 units.
pub(crate) async fn run<E: Endpoint>(
    cell: &Arc<Cell<E>>,
    onward: &Onward,
    report: Option<Report>,
    program: &Program,
    bytes: &[u8],
    rooms: &Rooms,
) -> Result<(Answerers<E>, Room)> {
    let name = cell.name().to_owned();
    if !rooms.offers_component() {
        return Ok((
            Answerers::new(),
            Room {
                kind: Kind::None,
                line: format!(
                    "the program half of `{name}` does not run: the machine offers no room that runs a component, so list `- kind: component` under `rooms` in its local document"
                ),
            },
        ));
    }
    let digest = program.digest();
    let fail = |e: wasmtime::Error| not_a_program(digest, &e);
    let engine = engine()?;
    let component = Component::new(&engine, bytes).map_err(fail)?;
    let mut linker: Linker<State<E>> = Linker::new(&engine);
    board::add_to_linker::<State<E>, wasmtime::component::HasSelf<State<E>>>(&mut linker, |s| s)
        .map_err(fail)?;
    linker
        .define_unknown_imports_as_traps(&component)
        .map_err(fail)?;
    let pre =
        bindings::CellPre::new(linker.instantiate_pre(&component).map_err(fail)?).map_err(|e| {
            Error::NotAProgram {
                digest: digest.to_owned(),
                why: format!("it lacks what the interface needs ({})", one_line(&e)),
            }
        })?;
    let mut store = Store::new(
        &engine,
        State {
            cell: cell.clone(),
            onward: onward.clone(),
        },
    );
    store.set_fuel(u64::MAX).map_err(fail)?;
    store
        .fuel_async_yield_interval(Some(YIELD_EVERY))
        .map_err(fail)?;
    let instance = pre.instantiate_async(&mut store).await.map_err(fail)?;
    let guest: Shared<E> = Arc::new(Lock::new(Some(Guest {
        store,
        program: instance,
    })));
    let board = Board::of(&cell.description())?;
    let answerers = board
        .of_kind(PortKind::In)
        .fold(Answerers::new(), |answerers, port| {
            let (cell, guest, report) = (cell.clone(), guest.clone(), report.clone());
            answerers.at(port.name().to_owned(), move |incoming| {
                answer(incoming, cell.clone(), guest.clone(), report.clone())
            })
        });
    Ok((
        answerers,
        Room {
            kind: Kind::Component,
            line: format!("the program half of `{name}` is confined to its board"),
        },
    ))
}

/// One stream at an input: each message is handed to `take` in order, and `done` follows the
/// last. An error refuses the stream with `room`; a trap does too and stops the cell.
async fn answer<E: Endpoint>(
    incoming: Incoming<<E::Connection as conky_link::Connection>::Stream>,
    cell: Arc<Cell<E>>,
    guest: Shared<E>,
    report: Option<Report>,
) {
    let (port, opener) = (incoming.port.clone(), incoming.opener);
    let say = |said: Said| {
        if let Some(report) = &report {
            report(&said);
        }
    };
    let mut receiver = Receiver::new(incoming, cell.identity()).holding_done();
    loop {
        let message = match receiver.receive().await {
            Ok(Some(message)) => message,
            Ok(None) => {
                receiver.done().await;
                return;
            }
            Err(_) => return,
        };
        let hops: Vec<Hop> = message
            .hops()
            .iter()
            .map(|hop| Hop {
                from: hop.from.to_string(),
                to: hop.to.to_string(),
            })
            .collect();
        let mut held = guest.lock().await;
        let Some(running) = held.as_mut() else {
            drop(held);
            let _ = receiver
                .refuse_with(Reason::Room, "the program half was stopped")
                .await;
            return;
        };
        let Guest { store, program } = running;
        let taken = program.call_take(store, &port, message.body(), &hops).await;
        match taken {
            Ok(Ok(())) => {}
            Ok(Err(text)) => {
                drop(held);
                say(Said::Message {
                    port: port.clone(),
                    opener,
                    text: text.clone(),
                });
                let _ = receiver.refuse_with(Reason::Room, text).await;
                return;
            }
            Err(e) => {
                *held = None;
                drop(held);
                say(Said::Stopped {
                    reason: format!("the program half trapped: {}", one_line(&e)),
                });
                let _ = receiver
                    .refuse_with(Reason::Room, "the program half was stopped")
                    .await;
                cell.stop().await;
                return;
            }
        }
    }
}
