use std::ffi::{c_char, c_int, c_void};
#[repr(C)]
pub struct Event(pub [u64; 7]);
#[link(name = "SDL2")]
extern "C" {
    pub fn SDL_Init(flags: u32) -> c_int;
    pub fn SDL_Quit();
    pub fn SDL_GetError() -> *const c_char;
    pub fn SDL_CreateWindow(
        title: *const c_char,
        x: c_int,
        y: c_int,
        w: c_int,
        h: c_int,
        flags: u32,
    ) -> *mut c_void;
    pub fn SDL_DestroyWindow(w: *mut c_void);
    pub fn SDL_GL_SetAttribute(attr: c_int, value: c_int) -> c_int;
    pub fn SDL_GL_CreateContext(w: *mut c_void) -> *mut c_void;
    pub fn SDL_GL_DeleteContext(c: *mut c_void);
    pub fn SDL_GL_GetProcAddress(name: *const c_char) -> *mut c_void;
    pub fn SDL_GL_SwapWindow(w: *mut c_void);
    pub fn SDL_GL_SetSwapInterval(i: c_int) -> c_int;
    pub fn SDL_GL_GetDrawableSize(w: *mut c_void, x: *mut c_int, y: *mut c_int);
    pub fn SDL_PollEvent(e: *mut Event) -> c_int;
    pub fn SDL_GetKeyboardState(n: *mut c_int) -> *const u8;
    pub fn SDL_SetRelativeMouseMode(on: c_int) -> c_int;
    pub fn SDL_GetRelativeMouseState(x: *mut c_int, y: *mut c_int) -> u32;
    pub fn SDL_JoystickAttachVirtual(
        kind: c_int,
        axes: c_int,
        buttons: c_int,
        hats: c_int,
    ) -> c_int;
    pub fn SDL_JoystickDetachVirtual(index: c_int) -> c_int;
    pub fn SDL_JoystickSetVirtualAxis(j: *mut c_void, i: c_int, value: i16) -> c_int;
    pub fn SDL_JoystickSetVirtualButton(j: *mut c_void, i: c_int, value: u8) -> c_int;
    pub fn SDL_JoystickSetVirtualHat(j: *mut c_void, i: c_int, value: u8) -> c_int;
    pub fn SDL_JoystickUpdate();
    pub fn SDL_JoystickName(j: *mut c_void) -> *const c_char;
    pub fn SDL_JoystickNumAxes(j: *mut c_void) -> c_int;
    pub fn SDL_JoystickNumButtons(j: *mut c_void) -> c_int;
    pub fn SDL_JoystickNumHats(j: *mut c_void) -> c_int;
    pub fn SDL_NumJoysticks() -> c_int;
    pub fn SDL_JoystickOpen(index: c_int) -> *mut c_void;
    pub fn SDL_JoystickClose(j: *mut c_void);
    pub fn SDL_JoystickGetAttached(j: *mut c_void) -> c_int;
    pub fn SDL_JoystickGetAxis(j: *mut c_void, i: c_int) -> i16;
    pub fn SDL_JoystickGetButton(j: *mut c_void, i: c_int) -> u8;
    pub fn SDL_JoystickGetHat(j: *mut c_void, i: c_int) -> u8;
}
pub fn error() -> String {
    unsafe {
        std::ffi::CStr::from_ptr(SDL_GetError())
            .to_string_lossy()
            .into_owned()
    }
}
pub unsafe fn key(code: usize) -> bool {
    let mut n = 0;
    let p = SDL_GetKeyboardState(&mut n);
    !p.is_null() && code < n as usize && *p.add(code) != 0
}
pub unsafe fn axis(j: *mut c_void, index: i32) -> f32 {
    if j.is_null() {
        return 0.;
    }
    let a = SDL_JoystickGetAxis(j, index) as f32 / 32768.;
    let d = 0.19;
    if a.abs() <= d {
        0.
    } else {
        a.signum() * ((a.abs() - d) / (1. - d)).min(1.)
    }
}
pub unsafe fn joystick_name(j: *mut c_void) -> String {
    let p = SDL_JoystickName(j);
    if p.is_null() {
        "UNKNOWN".into()
    } else {
        std::ffi::CStr::from_ptr(p).to_string_lossy().into_owned()
    }
}
pub unsafe fn raw_axes(j: *mut c_void) -> Vec<i16> {
    if j.is_null() {
        return Vec::new();
    }
    (0..SDL_JoystickNumAxes(j).clamp(0, 8))
        .map(|i| SDL_JoystickGetAxis(j, i))
        .collect()
}
pub unsafe fn button(j: *mut c_void, index: i32) -> bool {
    !j.is_null() && SDL_JoystickGetButton(j, index) != 0
}

pub unsafe fn input_contract() -> Result<(), String> {
    if SDL_Init(0x200) != 0 {
        return Err(error());
    }
    let index = SDL_JoystickAttachVirtual(1, 6, 8, 1);
    if index < 0 {
        let e = error();
        SDL_Quit();
        return Err(e);
    }
    let j = SDL_JoystickOpen(index);
    if j.is_null() {
        SDL_JoystickDetachVirtual(index);
        SDL_Quit();
        return Err(error());
    }
    let result: Result<(), String> = (|| {
        let profile = crate::input::Mapping::load(None).map_err(|e| e.to_string())?;
        // Xbox/Trimui raw axes: LX,LY,LT,RX,RY,RT. Resting triggers are -32768.
        for (i, v) in [0i16, 0, -32768, 0, 0, -32768].iter().enumerate() {
            SDL_JoystickSetVirtualAxis(j, i as i32, *v);
        }
        SDL_JoystickUpdate();
        let mut triggers = crate::input::Triggers::default();
        assert!(crate::input::xbox_axes(&profile, SDL_JoystickNumAxes(j)));
        assert_eq!(
            triggers.read(true, [axis(j, 2), axis(j, 5)]),
            [false, false]
        );
        let mut yaw = 0.;
        let mut pitch = 0.;
        for _ in 0..300 {
            yaw += axis(j, profile.look_x) * 2.2 / 30.;
            pitch += axis(j, profile.look_y) * 1.8 / 30.;
        }
        if yaw != 0. || pitch != 0. {
            return Err("camera drifts on neutral sticks/resting triggers".into());
        }
        SDL_JoystickSetVirtualAxis(j, 2, 32767);
        SDL_JoystickSetVirtualAxis(j, 5, 32767);
        SDL_JoystickUpdate();
        if axis(j, profile.look_x) != 0. || axis(j, profile.look_y) != 0. {
            return Err("trigger wrongly drives camera".into());
        }
        assert_eq!(triggers.read(true, [axis(j, 2), axis(j, 5)]), [true, true]);
        crate::input::controls_test();
        for (i, v) in [28000i16, -28000, -32768, -22000, 22000, -32768]
            .iter()
            .enumerate()
        {
            SDL_JoystickSetVirtualAxis(j, i as i32, *v);
        }
        SDL_JoystickUpdate();
        if axis(j, profile.move_x) < 0.7
            || axis(j, profile.move_y) > -0.7
            || axis(j, profile.look_x) > -0.5
            || axis(j, profile.look_y) < 0.5
        {
            return Err("six-axis analog mapping failed".into());
        }
        for i in [profile.look_x, profile.look_y] {
            SDL_JoystickSetVirtualAxis(j, i, 0);
        }
        SDL_JoystickUpdate();
        if axis(j, profile.look_x) != 0. || axis(j, profile.look_y) != 0. {
            return Err("camera not neutral after stick release".into());
        }
        let mut old = profile.clone();
        old.version = 1;
        old.look_x = 2;
        old.look_y = 3;
        if !old.apply_device_profile("TRIMUI Player1", 6) || old.look_x != 3 || old.look_y != 4 {
            return Err("legacy config migration failed".into());
        }
        let mut custom = profile.clone();
        custom.look_x = 2;
        custom.look_y = 3;
        if custom.apply_device_profile("TRIMUI Player1", 6) || custom.look_x != 2 {
            return Err("explicit custom mapping overwritten".into());
        }
        let mut four = custom.clone();
        four.version = 1;
        if four.apply_device_profile("TRIMUI", 4) {
            return Err("four-axis profile wrongly migrated".into());
        }
        println!("BRICKRUST_SIX_AXIS_NEUTRAL_TRIGGER_CAMERA_RELEASE_LEGACY_CONFIG_PASS");
        let mapping = crate::input::Mapping::load(None).map_err(|e| e.to_string())?;
        let indices = [
            mapping.jump,
            mapping.dig,
            mapping.place,
            mapping.cycle,
            mapping.help,
            mapping.pause,
            mapping.previous,
            mapping.next,
        ];
        for &pressed in &indices {
            SDL_JoystickSetVirtualButton(j, pressed, 1);
            SDL_JoystickUpdate();
            for &other in &indices {
                if button(j, other) != (other == pressed) {
                    return Err("button press/release mapping failed".into());
                }
            }
            SDL_JoystickSetVirtualButton(j, pressed, 0);
            SDL_JoystickUpdate();
            if button(j, pressed) {
                return Err("button release stuck".into());
            }
        }
        SDL_JoystickSetVirtualHat(j, 0, 6);
        SDL_JoystickUpdate();
        if SDL_JoystickGetHat(j, 0) != 6 {
            return Err("hat mapping failed".into());
        }
        for i in [mapping.help, mapping.pause] {
            SDL_JoystickSetVirtualButton(j, i, 1);
        }
        SDL_JoystickUpdate();
        if !button(j, mapping.help) || !button(j, mapping.pause) {
            return Err("exit combo failed".into());
        }
        Ok(())
    })();
    SDL_JoystickClose(j);
    SDL_JoystickDetachVirtual(index);
    SDL_Quit();
    result?;
    println!("BRICKRUST_STOCK_SDL_VIRTUAL_ANALOG_BUTTON_RELEASE_HAT_COMBO_PASS");
    Ok(())
}
