# retro-sdl

A small, game-agnostic platform layer on SDL3 for ports of old games (a companion of
[retro-wgpu](https://github.com/MissingTheDao/retro-wgpu) and
[retro-gl11](https://github.com/MissingTheDao/retro-gl11)).

- `gamepad`: the first connected gamepad with hot-plug, its state in SDL's own units and button
  order, its controller family (for button glyphs), rumble, and virtual gamepads for headless
  tests.

SDL is only driven through its subsystem update functions (`SDL_UpdateGamepads`), never
`SDL_PumpEvents`, so a host application's own window messages are not taken away.

Feature `static` builds SDL3 from source and links it statically.

No game data or game code is in this crate.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option. Copyright (c) 2026 The retro-sdl contributors. SDL3 is under the Zlib licence.
