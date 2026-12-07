//! The test guests: components in the text format, each a few lines, built to the interface by
//! hand so that the canonical ABI is exercised with no toolchain between. The room sees only a
//! component's bytes, so these are as good as a compiled program for what the room does.

/// What a guest does at each input, by the first letter of the port:
///
/// - `t` (`take`): sends the body on `news`; but the body `x` is refused with the error `no`.
/// - `h` (`hops`): sends the hops it was handed on `news`, one per line, `<from> <to>`.
/// - `d` (`describe`): sends what `describe` gives on `news`.
/// - `w` (`wrong`): sends the body on `take`, which is not an output.
/// - `f` followed by `i` (`file`): calls the filesystem import of WASI. Followed by `a` (`fail`):
///   executes `unreachable`.
/// - `n` (`net`): calls the socket import of WASI.
/// - `s` (`spin`): loops for ever.
///
/// The component also imports `wasi:cli/stderr` and never calls it.
const GUEST: &str = r#"
(component
  (type $board (instance
    (type $hop (record (field "from" string) (field "to" string)))
    (export "hop" (type (eq 0)))
    (type (func (result string)))
    (export "describe" (func (type 2)))
    (type (list u8))
    (type (result (error string)))
    (type (func (param "port" string) (param "body" 3) (result 4)))
    (export "send" (func (type 5)))))
  (import "conky:room/board@0.1.0" (instance $b (type $board)))
  (alias export $b "hop" (type $hop))
  (import "hop" (type $hop2 (eq $hop)))
  (import "wasi:filesystem/preopens@0.2.0"
    (instance $fs (export "get-directories" (func (result (list u8))))))
  (import "wasi:sockets/tcp-create-socket@0.2.0"
    (instance $net (export "create-tcp-socket" (func (result u32)))))
  (import "wasi:cli/stderr@0.2.0"
    (instance $err (export "get-stderr" (func (result u32)))))

  (core module $mem
    (memory (export "memory") 4)
    (global $top (mut i32) (i32.const 16384))
    (func (export "cabi_realloc") (param i32 i32 i32 i32) (result i32)
      (local $at i32)
      (local.set $at
        (i32.and
          (i32.add (global.get $top) (i32.sub (local.get 2) (i32.const 1)))
          (i32.sub (i32.const 0) (local.get 2))))
      (global.set $top (i32.add (local.get $at) (local.get 3)))
      (local.get $at)))
  (core instance $mem (instantiate $mem))
  (alias core export $mem "memory" (core memory $memory))
  (alias core export $mem "cabi_realloc" (core func $realloc))

  (alias export $b "describe" (func $describe))
  (alias export $b "send" (func $send))
  (alias export $fs "get-directories" (func $dirs))
  (alias export $net "create-tcp-socket" (func $socket))
  (core func $describe_l (canon lower (func $describe) (memory $memory) (realloc $realloc)))
  (core func $send_l (canon lower (func $send) (memory $memory) (realloc $realloc)))
  (core func $dirs_l (canon lower (func $dirs) (memory $memory) (realloc $realloc)))
  (core func $socket_l (canon lower (func $socket)))
  (core instance $board_i
    (export "describe" (func $describe_l))
    (export "send" (func $send_l)))
  (core instance $fs_i (export "get-directories" (func $dirs_l)))
  (core instance $net_i (export "create-tcp-socket" (func $socket_l)))

  (core module $main
    (import "mem" "memory" (memory 4))
    (import "board" "describe" (func $describe (param i32)))
    (import "board" "send" (func $send (param i32 i32 i32 i32 i32)))
    (import "fs" "get-directories" (func $dirs (param i32)))
    (import "net" "create-tcp-socket" (func $socket (result i32)))
    (data (i32.const 16) "news")
    (data (i32.const 32) "take")
    (data (i32.const 80) "no")
    (func $ok (result i32) (i32.store (i32.const 64) (i32.const 0)) (i32.const 64))
    (func (export "take")
      (param $port i32) (param $plen i32) (param $body i32) (param $blen i32)
      (param $hops i32) (param $nhops i32) (result i32)
      (local $first i32) (local $i i32) (local $e i32) (local $dst i32)
      (local.set $first (i32.load8_u (local.get $port)))
      ;; f: file or fail
      (if (i32.eq (local.get $first) (i32.const 102))
        (then
          (if (i32.eq (i32.load8_u offset=1 (local.get $port)) (i32.const 105))
            (then (call $dirs (i32.const 96)) (return (call $ok))))
          (unreachable)))
      ;; n: net
      (if (i32.eq (local.get $first) (i32.const 110))
        (then (drop (call $socket)) (return (call $ok))))
      ;; s: spin
      (if (i32.eq (local.get $first) (i32.const 115))
        (then (loop $forever (br $forever))))
      ;; d: describe
      (if (i32.eq (local.get $first) (i32.const 100))
        (then
          (call $describe (i32.const 96))
          (call $send (i32.const 16) (i32.const 4)
            (i32.load (i32.const 96)) (i32.load (i32.const 100)) (i32.const 64))
          (return (i32.const 64))))
      ;; w: send on a port that is not an output
      (if (i32.eq (local.get $first) (i32.const 119))
        (then
          (call $send (i32.const 32) (i32.const 4)
            (local.get $body) (local.get $blen) (i32.const 64))
          (return (i32.const 64))))
      ;; h: the hops, one per line
      (if (i32.eq (local.get $first) (i32.const 104))
        (then
          (local.set $dst (i32.const 4096))
          (block $done
            (loop $next
              (br_if $done (i32.ge_u (local.get $i) (local.get $nhops)))
              (local.set $e
                (i32.add (local.get $hops) (i32.shl (local.get $i) (i32.const 4))))
              (memory.copy (local.get $dst)
                (i32.load (local.get $e)) (i32.load offset=4 (local.get $e)))
              (local.set $dst
                (i32.add (local.get $dst) (i32.load offset=4 (local.get $e))))
              (i32.store8 (local.get $dst) (i32.const 32))
              (local.set $dst (i32.add (local.get $dst) (i32.const 1)))
              (memory.copy (local.get $dst)
                (i32.load offset=8 (local.get $e)) (i32.load offset=12 (local.get $e)))
              (local.set $dst
                (i32.add (local.get $dst) (i32.load offset=12 (local.get $e))))
              (i32.store8 (local.get $dst) (i32.const 10))
              (local.set $dst (i32.add (local.get $dst) (i32.const 1)))
              (local.set $i (i32.add (local.get $i) (i32.const 1)))
              (br $next)))
          (call $send (i32.const 16) (i32.const 4)
            (i32.const 4096) (i32.sub (local.get $dst) (i32.const 4096)) (i32.const 64))
          (return (i32.const 64))))
      ;; t: the body `x` is refused, any other is sent on
      (if (i32.and
            (i32.eq (local.get $blen) (i32.const 1))
            (i32.eq (i32.load8_u (local.get $body)) (i32.const 120)))
        (then
          (i32.store (i32.const 64) (i32.const 1))
          (i32.store (i32.const 68) (i32.const 80))
          (i32.store (i32.const 72) (i32.const 2))
          (return (i32.const 64))))
      (call $send (i32.const 16) (i32.const 4)
        (local.get $body) (local.get $blen) (i32.const 64))
      (i32.const 64)))
  (core instance $main (instantiate $main
    (with "mem" (instance $mem))
    (with "board" (instance $board_i))
    (with "fs" (instance $fs_i))
    (with "net" (instance $net_i))))
  (type $list_hop (list $hop2))
  (type $take_t (func (param "port" string) (param "body" (list u8))
    (param "hops" $list_hop) (result (result (error string)))))
  (alias core export $main "take" (core func $take))
  (func $take_f (type $take_t) (canon lift (core func $take) (memory $memory) (realloc $realloc)))
  (export "take" (func $take_f)))
"#;

/// The bytes of the guest.
pub fn guest() -> Vec<u8> {
    wat::parse_str(GUEST).expect("the test guest is a component")
}

/// The bytes of a component that exports nothing, so does not answer the interface.
pub fn empty() -> Vec<u8> {
    wat::parse_str("(component)").unwrap()
}

/// The C fixture: `take` sends each body on `news`, and `file` calls a filesystem import.
pub fn echo_c() -> &'static [u8] {
    include_bytes!("../fixtures/echo-c.wasm")
}
