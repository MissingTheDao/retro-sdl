//! Gamepads through SDL3's gamepad API (positional mapping: south / east / west / north are the
//! Xbox A / B / X / Y positions on every supported pad).

use sdl3_sys::everything::*;
use std::ffi::CStr;

/// Axes in SDL's units: sticks −32768..=32767 (Y +down), triggers 0..=32767.
pub const LEFT_X: usize = 0;
pub const LEFT_Y: usize = 1;
pub const RIGHT_X: usize = 2;
pub const RIGHT_Y: usize = 3;
pub const LEFT_TRIGGER: usize = 4;
pub const RIGHT_TRIGGER: usize = 5;

/// Buttons in SDL's order (SDL_GamepadButton 0..=14).
pub const SOUTH: usize = 0;
pub const EAST: usize = 1;
pub const WEST: usize = 2;
pub const NORTH: usize = 3;
pub const BACK: usize = 4;
pub const GUIDE: usize = 5;
pub const START: usize = 6;
pub const LEFT_STICK: usize = 7;
pub const RIGHT_STICK: usize = 8;
pub const LEFT_SHOULDER: usize = 9;
pub const RIGHT_SHOULDER: usize = 10;
pub const DPAD_UP: usize = 11;
pub const DPAD_DOWN: usize = 12;
pub const DPAD_LEFT: usize = 13;
pub const DPAD_RIGHT: usize = 14;
pub const BUTTONS: usize = 15;

/// One reading of a gamepad.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
    pub axes: [i16; 6],
    pub buttons: [bool; BUTTONS],
}

/// Which kind of controller this is (for button glyphs and labels).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Xbox,
    PlayStation,
    Nintendo,
    GameCube,
    /// A pad SDL cannot classify (positional Xbox layout with neutral labels).
    Generic,
}

/// SDL_GamepadType value → family (SDL 3.4 numbering: XBOX360 2, XBOXONE 3, PS3–PS5 4–6,
/// Switch Pro / Joy-Cons 7–10, GameCube 11, Steam 12).
pub fn family_from_sdl_type(t: i32) -> Family {
    match t {
        2 | 3 | 12 => Family::Xbox,
        4..=6 => Family::PlayStation,
        7..=10 => Family::Nintendo,
        11 => Family::GameCube,
        _ => Family::Generic,
    }
}

fn err() -> String {
    unsafe { CStr::from_ptr(SDL_GetError()).to_string_lossy().into_owned() }
}

fn init() -> Result<(), String> {
    unsafe {
        SDL_SetHint(SDL_HINT_JOYSTICK_ALLOW_BACKGROUND_EVENTS, c"1".as_ptr());
        if !SDL_InitSubSystem(SDL_INIT_GAMEPAD) {
            return Err(format!("SDL_InitSubSystem(GAMEPAD): {}", err()));
        }
    }
    Ok(())
}

const AXES: [SDL_GamepadAxis; 6] = [SDL_GAMEPAD_AXIS_LEFTX, SDL_GAMEPAD_AXIS_LEFTY, SDL_GAMEPAD_AXIS_RIGHTX, SDL_GAMEPAD_AXIS_RIGHTY, SDL_GAMEPAD_AXIS_LEFT_TRIGGER, SDL_GAMEPAD_AXIS_RIGHT_TRIGGER];

/// The first connected gamepad, re-acquired on hot-plug. Use from one thread.
pub struct Pads {
    pad: *mut SDL_Gamepad,
    name: String,
    /// called with connect / disconnect messages
    log: Option<fn(std::fmt::Arguments)>,
}

// SDL gamepads are used from one thread; the owner moves the struct there.
unsafe impl Send for Pads {}

impl Pads {
    /// Initialises SDL's gamepad subsystem and opens the first pad, if any.
    pub fn open(log: Option<fn(std::fmt::Arguments)>) -> Result<Pads, String> {
        init()?;
        let mut p = Pads { pad: core::ptr::null_mut(), name: String::new(), log };
        p.connect();
        Ok(p)
    }

    fn note(&self, a: std::fmt::Arguments) {
        if let Some(l) = self.log {
            l(a);
        }
    }

    fn connect(&mut self) {
        unsafe {
            let mut n = 0;
            let ids = SDL_GetGamepads(&mut n);
            if ids.is_null() {
                return;
            }
            if n > 0 {
                let p = SDL_OpenGamepad(*ids);
                if !p.is_null() {
                    self.pad = p;
                    let nm = SDL_GetGamepadName(p);
                    self.name = if nm.is_null() { "?".into() } else { CStr::from_ptr(nm).to_string_lossy().into_owned() };
                    self.note(format_args!(
                        "SDL gamepad connected: {} ({} present, type {}, triggers at rest {} / {})",
                        self.name,
                        n,
                        SDL_GetGamepadType(p).0,
                        SDL_GetGamepadAxis(p, SDL_GAMEPAD_AXIS_LEFT_TRIGGER),
                        SDL_GetGamepadAxis(p, SDL_GAMEPAD_AXIS_RIGHT_TRIGGER)
                    ));
                }
            }
            SDL_free(ids as *mut core::ffi::c_void);
        }
    }

    /// Updates SDL's gamepads and reads the current one; None while no pad is connected.
    pub fn poll(&mut self) -> Option<Snapshot> {
        unsafe {
            SDL_UpdateGamepads();
            if !self.pad.is_null() && !SDL_GamepadConnected(self.pad) {
                self.note(format_args!("SDL gamepad disconnected: {}", self.name));
                SDL_CloseGamepad(self.pad);
                self.pad = core::ptr::null_mut();
            }
            if self.pad.is_null() {
                self.connect();
                if self.pad.is_null() {
                    return None;
                }
            }
            let p = self.pad;
            let mut s = Snapshot::default();
            for (i, a) in AXES.iter().enumerate() {
                s.axes[i] = SDL_GetGamepadAxis(p, *a);
            }
            for (i, b) in s.buttons.iter_mut().enumerate() {
                *b = SDL_GetGamepadButton(p, SDL_GamepadButton(i as i32));
            }
            Some(s)
        }
    }

    pub fn family(&self) -> Family {
        if self.pad.is_null() { Family::Generic } else { family_from_sdl_type(unsafe { SDL_GetGamepadType(self.pad) }.0) }
    }

    pub fn name(&self) -> Option<&str> {
        (!self.pad.is_null()).then_some(self.name.as_str())
    }

    /// Motor strengths 0..1 (low frequency / left, high frequency / right) for `ms`.
    pub fn rumble(&mut self, lo: f32, hi: f32, ms: u32) {
        if !self.pad.is_null() {
            let f = |v: f32| (v.clamp(0.0, 1.0) * 65535.0).round() as u16;
            unsafe { SDL_RumbleGamepad(self.pad, f(lo), f(hi), ms) };
        }
    }
}

unsafe extern "C" fn virtual_rumble(user: *mut core::ffi::c_void, lo: u16, hi: u16) -> bool {
    if !user.is_null() {
        let log: fn(std::fmt::Arguments) = unsafe { core::mem::transmute(user) };
        log(format_args!("SDL virtual pad rumble low {lo} high {hi}"));
    }
    true
}

/// A virtual gamepad for headless tests: it appears to SDL (and so to [`Pads`]) like a real
/// controller of the given family; its state is set with [`VirtualPad::set`].
pub struct VirtualPad {
    joy: *mut SDL_Joystick,
}

unsafe impl Send for VirtualPad {}

impl VirtualPad {
    /// `log` also receives the rumble values SDL would send to the motors.
    pub fn attach(family: Family, log: Option<fn(std::fmt::Arguments)>) -> Result<VirtualPad, String> {
        init()?;
        unsafe {
            let mut d = SDL_VirtualJoystickDesc { ..Default::default() };
            d.version = core::mem::size_of::<SDL_VirtualJoystickDesc>() as u32;
            d.r#type = SDL_JOYSTICK_TYPE_GAMEPAD.0 as u16;
            d.naxes = SDL_GAMEPAD_AXIS_COUNT.0 as u16;
            d.nbuttons = SDL_GAMEPAD_BUTTON_COUNT.0 as u16;
            d.name = c"retro-sdl virtual test pad".as_ptr();
            // a USB identity SDL classifies like the real controller
            let (vid, pid) = match family {
                Family::PlayStation => (0x054c, 0x0ce6), // DualSense
                Family::Nintendo => (0x057e, 0x2009),    // Switch Pro
                Family::GameCube => (0x057e, 0x0337),    // GameCube adapter
                Family::Generic => (0x1234, 0x5678),
                Family::Xbox => (0x045e, 0x02ea), // Xbox One
            };
            d.vendor_id = vid;
            d.product_id = pid;
            d.Rumble = Some(virtual_rumble);
            d.userdata = log.map_or(core::ptr::null_mut(), |f| f as *mut core::ffi::c_void);
            let id = SDL_AttachVirtualJoystick(&d);
            if id.0 == 0 {
                return Err(format!("SDL_AttachVirtualJoystick: {}", err()));
            }
            let joy = SDL_OpenJoystick(id);
            if joy.is_null() {
                return Err(format!("SDL_OpenJoystick(virtual): {}", err()));
            }
            Ok(VirtualPad { joy })
        }
    }

    /// Sets the virtual pad's state (SDL units; a virtual gamepad's trigger axes are read over
    /// the full raw range, so 0..=32767 is mapped to −32768..=32767 here).
    pub fn set(&mut self, s: &Snapshot) {
        unsafe {
            for (i, v) in s.axes.iter().enumerate() {
                let raw = if i >= LEFT_TRIGGER { ((*v).max(0) as i32 * 65535 / 32767 - 32768).clamp(-32768, 32767) as i16 } else { *v };
                SDL_SetJoystickVirtualAxis(self.joy, AXES[i].0, raw);
            }
            for (i, b) in s.buttons.iter().enumerate() {
                SDL_SetJoystickVirtualButton(self.joy, i as i32, *b);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn families() {
        assert_eq!(family_from_sdl_type(3), Family::Xbox);
        assert_eq!(family_from_sdl_type(12), Family::Xbox, "Steam pads use Xbox labels");
        assert_eq!(family_from_sdl_type(6), Family::PlayStation);
        assert_eq!(family_from_sdl_type(7), Family::Nintendo);
        assert_eq!(family_from_sdl_type(11), Family::GameCube);
        assert_eq!(family_from_sdl_type(0), Family::Generic);
        assert_eq!(BUTTONS, SDL_GAMEPAD_BUTTON_DPAD_RIGHT.0 as usize + 1, "button order is SDL's");
        assert_eq!(SDL_GAMEPAD_BUTTON_LEFT_SHOULDER.0 as usize, LEFT_SHOULDER);
    }
}
