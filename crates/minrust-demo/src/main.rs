//! Minimal Linux/X11 window for trying the prototype renderer.

use std::ffi::CString;
use std::os::raw::{c_char, c_int, c_long, c_uint, c_ulong};
use std::ptr;
use std::time::{Duration, Instant};

use mindustry::content::{
    blocks::Blocks, items::Items, liquids::Liquids, status_effects::StatusEffects,
};
use mindustry::graphics::{CpuRenderer, WorldRenderer};
use mindustry::world::World;

#[repr(C)]
struct XEvent {
    bytes: [u8; 192],
}

#[link(name = "X11")]
unsafe extern "C" {
    fn XOpenDisplay(name: *const c_char) -> *mut std::ffi::c_void;
    fn XDefaultScreen(display: *mut std::ffi::c_void) -> c_int;
    fn XRootWindow(display: *mut std::ffi::c_void, screen: c_int) -> c_ulong;
    fn XWhitePixel(display: *mut std::ffi::c_void, screen: c_int) -> c_ulong;
    fn XBlackPixel(display: *mut std::ffi::c_void, screen: c_int) -> c_ulong;
    fn XCreateSimpleWindow(
        display: *mut std::ffi::c_void,
        parent: c_ulong,
        x: c_int,
        y: c_int,
        width: c_uint,
        height: c_uint,
        border: c_uint,
        border_pixel: c_ulong,
        background: c_ulong,
    ) -> c_ulong;
    fn XStoreName(display: *mut std::ffi::c_void, window: c_ulong, name: *const c_char) -> c_int;
    fn XSelectInput(display: *mut std::ffi::c_void, window: c_ulong, mask: c_long) -> c_int;
    fn XMapWindow(display: *mut std::ffi::c_void, window: c_ulong) -> c_int;
    fn XPending(display: *mut std::ffi::c_void) -> c_int;
    fn XNextEvent(display: *mut std::ffi::c_void, event: *mut XEvent) -> c_int;
    fn XDestroyWindow(display: *mut std::ffi::c_void, window: c_ulong) -> c_int;
    fn XCloseDisplay(display: *mut std::ffi::c_void) -> c_int;
}

const EXPOSURE_MASK: c_long = 1 << 15;
const KEY_PRESS_MASK: c_long = 1 << 0;
const STRUCTURE_NOTIFY_MASK: c_long = 1 << 17;
const KEY_PRESS: u8 = 2;
const DESTROY_NOTIFY: u8 = 17;

fn main() {
    let mut loader = mindustry::ctype::ContentLoader::new();
    let items = Items::load(&mut loader);
    let status = StatusEffects::load(&mut loader);
    let liquids = Liquids::load(&mut loader, &status);
    let blocks = Blocks::load(&mut loader, &items, &liquids);
    let world = World::new(64, 40, blocks.air_floor());
    let frame = WorldRenderer::default().render(&world);
    let image = CpuRenderer::render(&frame, 512, 320);

    let display = unsafe { XOpenDisplay(ptr::null()) };
    if display.is_null() {
        eprintln!("Could not open X11 display. Set DISPLAY and try again.");
        std::process::exit(1);
    }
    let screen = unsafe { XDefaultScreen(display) };
    let root = unsafe { XRootWindow(display, screen) };
    let window = unsafe {
        XCreateSimpleWindow(
            display,
            root,
            100,
            100,
            512,
            320,
            1,
            XBlackPixel(display, screen),
            XWhitePixel(display, screen),
        )
    };
    let title = CString::new("minrust prototype — Esc to quit").unwrap();
    unsafe {
        XStoreName(display, window, title.as_ptr());
        XSelectInput(
            display,
            window,
            EXPOSURE_MASK | KEY_PRESS_MASK | STRUCTURE_NOTIFY_MASK,
        );
        XMapWindow(display, window);
    }
    println!(
        "minrust prototype window opened. CPU frame has {} RGBA bytes.",
        image.pixels.len()
    );

    let start = Instant::now();
    println!("Press any key or close the window to exit.");
    loop {
        while unsafe { XPending(display) } > 0 {
            let mut event = XEvent { bytes: [0; 192] };
            unsafe { XNextEvent(display, &mut event) };
            match event.bytes[0] {
                KEY_PRESS | DESTROY_NOTIFY => unsafe {
                    XDestroyWindow(display, window);
                    XCloseDisplay(display);
                    return;
                },
                _ => {}
            }
        }
        if start.elapsed() > Duration::from_secs(30) {
            eprintln!("Demo timeout reached; closing window.");
            break;
        }
        std::thread::sleep(Duration::from_millis(16));
    }
    unsafe {
        XDestroyWindow(display, window);
        XCloseDisplay(display);
    }
}
