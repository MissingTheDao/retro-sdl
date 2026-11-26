//! retro-sdl: the SDL3 platform layer shared by the retro-* crates. Game-agnostic.
//!
//! - [`gamepad`]: the first connected gamepad (hot-plug), its state in SDL's own units and
//!   button order, its controller family (for button glyphs), rumble, and virtual gamepads for
//!   headless tests.
//!
//! SDL is only ever driven through its subsystem update functions (`SDL_UpdateGamepads`), never
//! `SDL_PumpEvents`, so a host application's own window messages are not taken away.

pub mod gamepad;
