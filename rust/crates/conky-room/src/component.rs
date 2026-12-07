//! The component room: a program half run as a WebAssembly component that reaches only its board.
//!
//! Without the feature `wasmtime`, or on a WebAssembly target, no engine is built, and a program
//! that could run is said to be `none` with the reason. With it, `run` makes the engine, checks
//! the component against the interface, and gives the answerers that call its `take`.

#[cfg(all(feature = "wasmtime", not(target_family = "wasm")))]
mod engine;
#[cfg(all(feature = "wasmtime", not(target_family = "wasm")))]
pub(crate) use engine::run;

/// A build with no engine: a program that could run is said to be `none`.
#[cfg(not(all(feature = "wasmtime", not(target_family = "wasm"))))]
#[allow(clippy::unused_async)]
pub(crate) async fn run<E: conky_link::Endpoint>(
    cell: &std::sync::Arc<conky_cell::Cell<E>>,
    _onward: &conky_wall::Onward,
    _report: Option<crate::Report>,
    _program: &crate::Program,
    _bytes: &[u8],
    _rooms: &crate::Rooms,
) -> crate::Result<(conky_port::Answerers<E>, crate::Room)> {
    Ok((
        conky_port::Answerers::new(),
        crate::Room {
            kind: crate::Kind::None,
            line: format!(
                "the program half of `{}` does not run: this build has no engine for components, so build with the feature `wasmtime`",
                cell.name()
            ),
        },
    ))
}
