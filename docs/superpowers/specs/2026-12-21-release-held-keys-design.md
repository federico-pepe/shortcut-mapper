# Release held keys (design)

Phase 1 of `docs/roadmap.md`, first item. Approved by the owner on 2026-12-21.

## Why

When a mapped key goes down, the engine sends the DAW's key down. The DAW sees the key held until the engine sends the key-up. The resolver already remembers each such key and sends the key-up when the real key-up arrives. But if the real key-up never reaches us, the DAW sees the key held forever. This happens when:

- macOS disables the event tap (too slow, or user input) and drops events while it is off,
- the handler panics inside the system callback,
- the user quits the tray while a key is down.

## Goals and non-goals

Goal: no way known to us leaves a sent key stuck while the app is alive or quits normally.
Non-goals: a hard kill (SIGKILL, power loss) cannot be handled. Ctrl-C in `mapper-cli run` is not handled yet.

## Approaches

1. Engine tracks held keys through the resolver and releases them on hook events (chosen). No lock on the key path.
2. A shared list of held keys behind a lock, so the main thread can release without the engine thread. Rejected: it adds a lock to the key path (rule 5), and a hung engine thread means the tap is dead anyway.

## Design

- `Resolver::take_held` returns the native chords whose key-down was sent and not yet released, and forgets all decisions.
- `Engine::release_held` sends a key-up for each of them. `Engine::handle_event` takes a `HookEvent` (`Key` or `Reset`); `Reset` calls `release_held`.
- `InputHook::run` now gives its handler a `HookEvent`. `MacHook` sends `Reset` when the tap is disabled, and again when `run` ends.
- The tray wraps `handle_event` in `catch_unwind`. On a panic it releases held keys and passes the key through, so the panic does not unwind into the system callback. After `run` returns, the engine thread releases held keys.
- On Quit, the tray calls `StopHandle::stop` (it stops the hook's run loop from another thread) and waits up to 2 seconds for the engine thread.

## Left to do

- Real-Mac check of the tap-disabled and quit paths.
- After a release, the user's real key-up passes through to the DAW once. It is harmless: that key was never down for the DAW.
- Ctrl-C in `mapper-cli run`.
