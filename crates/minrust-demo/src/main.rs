//! Minimal Linux/X11 window for trying the prototype renderer.

use std::ffi::CString;
use std::os::raw::{c_char, c_int, c_long, c_uint, c_ulong};
use std::ptr;
use std::time::Duration;

use mindustry::content::{
    blocks::Blocks, items::Items, liquids::Liquids, status_effects::StatusEffects,
};
use mindustry::game::team;
use mindustry::graphics::{CpuRenderer, WorldRenderer};
use mindustry::world::World;

#[repr(C, align(8))]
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
    fn XCreateGC(
        display: *mut std::ffi::c_void,
        window: c_ulong,
        mask: c_ulong,
        values: *mut std::ffi::c_void,
    ) -> *mut std::ffi::c_void;
    fn XFreeGC(display: *mut std::ffi::c_void, gc: *mut std::ffi::c_void) -> c_int;
    fn XSetForeground(
        display: *mut std::ffi::c_void,
        gc: *mut std::ffi::c_void,
        color: c_ulong,
    ) -> c_int;
    fn XFillRectangle(
        display: *mut std::ffi::c_void,
        window: c_ulong,
        gc: *mut std::ffi::c_void,
        x: c_int,
        y: c_int,
        width: c_uint,
        height: c_uint,
    ) -> c_int;
    fn XDrawString(
        display: *mut std::ffi::c_void,
        window: c_ulong,
        gc: *mut std::ffi::c_void,
        x: c_int,
        y: c_int,
        text: *const c_char,
        length: c_int,
    ) -> c_int;
    fn XFlush(display: *mut std::ffi::c_void) -> c_int;
    fn XPending(display: *mut std::ffi::c_void) -> c_int;
    fn XNextEvent(display: *mut std::ffi::c_void, event: *mut XEvent) -> c_int;
    fn XDestroyWindow(display: *mut std::ffi::c_void, window: c_ulong) -> c_int;
    fn XCloseDisplay(display: *mut std::ffi::c_void) -> c_int;
}

const EXPOSURE_MASK: c_long = 1 << 15;
const KEY_PRESS_MASK: c_long = 1 << 0;
const STRUCTURE_NOTIFY_MASK: c_long = 1 << 17;
const BUTTON_PRESS_MASK: c_long = 1 << 2;
const BUTTON_RELEASE_MASK: c_long = 1 << 3;
const POINTER_MOTION_MASK: c_long = 1 << 6;
const KEY_PRESS: u8 = 2;
const EXPOSE: u8 = 12;
const BUTTON_PRESS: u8 = 4;
const MOTION_NOTIFY: u8 = 6;
const BUTTON_RELEASE: u8 = 5;
const DESTROY_NOTIFY: u8 = 17;

const WINDOW_WIDTH: c_uint = 720;
const WINDOW_HEIGHT: c_uint = 560;
const MAP_X: i32 = 24;
const MAP_Y: i32 = 96;
const TILE_PIXELS: i32 = 8;

fn set_color(display: *mut std::ffi::c_void, gc: *mut std::ffi::c_void, rgb: c_ulong) {
    unsafe { XSetForeground(display, gc, rgb) };
}

fn draw_text(
    display: *mut std::ffi::c_void,
    window: c_ulong,
    gc: *mut std::ffi::c_void,
    x: c_int,
    y: c_int,
    text: &str,
    color: c_ulong,
) {
    let text = CString::new(text).unwrap_or_else(|_| CString::new("?").unwrap());
    set_color(display, gc, color);
    unsafe {
        XDrawString(
            display,
            window,
            gc,
            x,
            y,
            text.as_ptr(),
            text.as_bytes().len() as c_int,
        )
    };
}

fn draw_button(
    display: *mut std::ffi::c_void,
    window: c_ulong,
    gc: *mut std::ffi::c_void,
    x: c_int,
    y: c_int,
    label: &str,
    active: bool,
) {
    set_color(display, gc, if active { 0x4f78a8 } else { 0x343b48 });
    unsafe { XFillRectangle(display, window, gc, x, y, 150, 42) };
    draw_text(display, window, gc, x + 18, y + 26, label, 0xffffff);
}

fn draw_map(
    display: *mut std::ffi::c_void,
    window: c_ulong,
    gc: *mut std::ffi::c_void,
    image: &mindustry::graphics::RgbaImage,
    hover: Option<(i32, i32)>,
) {
    for tile_y in 0..40usize {
        for tile_x in 0..64usize {
            if let Some([r, g, b, _]) = image.pixel(tile_x * 8 + 4, tile_y * 8 + 4) {
                set_color(
                    display,
                    gc,
                    ((r as c_ulong) << 16) | ((g as c_ulong) << 8) | b as c_ulong,
                );
                unsafe {
                    XFillRectangle(
                        display,
                        window,
                        gc,
                        MAP_X + tile_x as c_int * TILE_PIXELS,
                        MAP_Y + tile_y as c_int * TILE_PIXELS,
                        8,
                        8,
                    )
                };
            }
        }
    }
    if let Some((x, y)) = hover {
        set_color(display, gc, 0xffffff);
        unsafe {
            XFillRectangle(
                display,
                window,
                gc,
                MAP_X + x * TILE_PIXELS,
                MAP_Y + y * TILE_PIXELS,
                2,
                8,
            );
            XFillRectangle(
                display,
                window,
                gc,
                MAP_X + x * TILE_PIXELS + 6,
                MAP_Y + y * TILE_PIXELS,
                2,
                8,
            );
            XFillRectangle(
                display,
                window,
                gc,
                MAP_X + x * TILE_PIXELS,
                MAP_Y + y * TILE_PIXELS,
                8,
                2,
            );
            XFillRectangle(
                display,
                window,
                gc,
                MAP_X + x * TILE_PIXELS,
                MAP_Y + y * TILE_PIXELS + 6,
                8,
                2,
            );
        }
    }
}

fn draw_ui(
    display: *mut std::ffi::c_void,
    window: c_ulong,
    gc: *mut std::ffi::c_void,
    paused: bool,
    ticks: u64,
    image: &mindustry::graphics::RgbaImage,
    selected: &str,
    remove_mode: bool,
    rotation: i32,
    hover: Option<(i32, i32)>,
) {
    set_color(display, gc, 0x171b22);
    unsafe { XFillRectangle(display, window, gc, 0, 0, WINDOW_WIDTH, WINDOW_HEIGHT) };
    draw_text(
        display,
        window,
        gc,
        28,
        38,
        "MINRUST  /  PROTOTYPE",
        0x8bc4ff,
    );
    draw_text(
        display,
        window,
        gc,
        28,
        70,
        "Headless simulation + native X11 UI shell",
        0xc9d1dc,
    );

    draw_map(display, window, gc, image, hover);
    draw_text(display, window, gc, 548, 132, "WORLD STATUS", 0x8bc4ff);
    draw_text(
        display,
        window,
        gc,
        548,
        166,
        "Map: 64 x 40 tiles",
        0xe7ebf0,
    );
    draw_text(
        display,
        window,
        gc,
        548,
        194,
        &format!("Simulation: {}", if paused { "PAUSED" } else { "RUNNING" }),
        0xe7ebf0,
    );
    draw_text(
        display,
        window,
        gc,
        548,
        222,
        &format!("Ticks: {ticks}"),
        0xe7ebf0,
    );
    draw_text(display, window, gc, 548, 254, "BUILD", 0xabb6c5);

    draw_button(
        display,
        window,
        gc,
        548,
        290,
        "Conveyor",
        selected == "conveyor",
    );
    draw_button(
        display,
        window,
        gc,
        548,
        340,
        "Junction",
        selected == "junction",
    );
    draw_text(
        display,
        window,
        gc,
        548,
        410,
        &format!(
            "Selected: {}",
            if remove_mode { "delete" } else { selected }
        ),
        0xc9d1dc,
    );
    draw_text(
        display,
        window,
        gc,
        548,
        430,
        &format!("Rotation: {rotation}"),
        0xc9d1dc,
    );

    draw_button(
        display,
        window,
        gc,
        28,
        450,
        if paused { "Resume" } else { "Pause" },
        !paused,
    );
    draw_button(display, window, gc, 196, 450, "Step tick", false);
    draw_button(display, window, gc, 364, 450, "Reset", false);
    draw_button(display, window, gc, 532, 450, "Delete", remove_mode);
    draw_button(display, window, gc, 548, 390, "Rotate [R]", false);
    draw_text(
        display,
        window,
        gc,
        28,
        510,
        "Select a block on the right, then click the map  |  Esc: quit",
        0x9ca8b8,
    );
    unsafe { XFlush(display) };
}

fn reset_demo_world(
    world: &mut World,
    blocks: &Blocks,
    derelict: &std::sync::Arc<mindustry::game::Team>,
) {
    for y in 0..world.tiles.height {
        for x in 0..world.tiles.width {
            world.set_block(x, y, blocks.air_floor().block.clone(), derelict.clone(), 0);
        }
    }
    for x in 8..56 {
        world.set_block(x, 20, blocks.conveyor.clone(), derelict.clone(), 0);
    }
    for y in 8..32 {
        world.set_block(32, y, blocks.junction.clone(), derelict.clone(), 0);
    }
}

fn main() {
    let mut loader = mindustry::ctype::ContentLoader::new();
    let items = Items::load(&mut loader);
    let status = StatusEffects::load(&mut loader);
    let liquids = Liquids::load(&mut loader, &status);
    let blocks = Blocks::load(&mut loader, &items, &liquids);
    let mut world = World::new(64, 40, blocks.air_floor());
    let derelict = team(0).clone();
    for x in 8..56 {
        world.set_block(x, 20, blocks.conveyor.clone(), derelict.clone(), 0);
    }
    for y in 8..32 {
        world.set_block(32, y, blocks.junction.clone(), derelict.clone(), 0);
    }
    let mut frame = WorldRenderer::default().render(&world);
    let mut image = CpuRenderer::render(&frame, 512, 320);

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
            WINDOW_WIDTH,
            WINDOW_HEIGHT,
            1,
            XBlackPixel(display, screen),
            XWhitePixel(display, screen),
        )
    };
    let title = CString::new("minrust prototype UI — Esc to quit").unwrap();
    let gc = unsafe { XCreateGC(display, window, 0, ptr::null_mut()) };
    unsafe {
        XStoreName(display, window, title.as_ptr());
        XSelectInput(
            display,
            window,
            EXPOSURE_MASK
                | KEY_PRESS_MASK
                | BUTTON_PRESS_MASK
                | BUTTON_RELEASE_MASK
                | POINTER_MOTION_MASK
                | STRUCTURE_NOTIFY_MASK,
        );
        XMapWindow(display, window);
    }
    let mut paused = false;
    let mut ticks = 0u64;
    let mut last_tick = std::time::Instant::now();
    let mut selected = "conveyor";
    let mut remove_mode = false;
    let mut rotation = 0;
    let mut hover = None;
    let mut dragging = false;
    let mut drag_button = 0u8;
    let mut last_drag_tile = None;
    draw_ui(
        display,
        window,
        gc,
        paused,
        ticks,
        &image,
        selected,
        remove_mode,
        rotation,
        hover,
    );
    println!(
        "minrust prototype window opened. CPU frame has {} RGBA bytes.",
        image.pixels.len()
    );

    println!("UI is interactive. Click Pause/Resume; Esc closes the window.");
    loop {
        while unsafe { XPending(display) } > 0 {
            let mut event = XEvent { bytes: [0; 192] };
            unsafe { XNextEvent(display, &mut event) };
            match event.bytes[0] {
                EXPOSE => draw_ui(
                    display,
                    window,
                    gc,
                    paused,
                    ticks,
                    &image,
                    selected,
                    remove_mode,
                    rotation,
                    hover,
                ),
                MOTION_NOTIFY => {
                    let x = i32::from_ne_bytes(event.bytes[64..68].try_into().unwrap());
                    let y = i32::from_ne_bytes(event.bytes[68..72].try_into().unwrap());
                    hover =
                        if (MAP_X..MAP_X + 512).contains(&x) && (MAP_Y..MAP_Y + 320).contains(&y) {
                            Some(((x - MAP_X) / TILE_PIXELS, (y - MAP_Y) / TILE_PIXELS))
                        } else {
                            None
                        };
                    if dragging {
                        if let Some((tile_x, tile_y)) = hover {
                            if last_drag_tile == Some((tile_x, tile_y)) {
                                continue;
                            }
                            last_drag_tile = Some((tile_x, tile_y));
                            let block = if selected == "junction" {
                                blocks.junction.clone()
                            } else {
                                blocks.conveyor.clone()
                            };
                            if remove_mode || drag_button == 3 {
                                world.set_block(
                                    tile_x,
                                    tile_y,
                                    blocks.air_floor().block.clone(),
                                    derelict.clone(),
                                    0,
                                );
                            } else {
                                world.set_block(tile_x, tile_y, block, derelict.clone(), rotation);
                            }
                            frame = WorldRenderer::default().render(&world);
                            image = CpuRenderer::render(&frame, 512, 320);
                        }
                    }
                    draw_ui(
                        display,
                        window,
                        gc,
                        paused,
                        ticks,
                        &image,
                        selected,
                        remove_mode,
                        rotation,
                        hover,
                    );
                }
                KEY_PRESS => {
                    // XKeyEvent.keycode is byte 84 on the supported x86_64 X11 ABI;
                    // use Space as a portable keycode-independent visual shortcut via
                    // the mouse buttons for now. Escape exits.
                    let keycode = event.bytes[84];
                    if keycode == 9 {
                        unsafe {
                            XFreeGC(display, gc);
                            XDestroyWindow(display, window);
                            XCloseDisplay(display);
                        }
                        return;
                    }
                    if keycode == 27 {
                        rotation = (rotation + 1) % 4;
                    }
                    paused = !paused;
                    draw_ui(
                        display,
                        window,
                        gc,
                        paused,
                        ticks,
                        &image,
                        selected,
                        remove_mode,
                        rotation,
                        hover,
                    );
                }
                BUTTON_PRESS => {
                    let x = i32::from_ne_bytes(event.bytes[64..68].try_into().unwrap());
                    let y = i32::from_ne_bytes(event.bytes[68..72].try_into().unwrap());
                    let button = event.bytes[84];
                    if (MAP_X..MAP_X + 512).contains(&x) && (MAP_Y..MAP_Y + 320).contains(&y) {
                        dragging = true;
                        drag_button = button;
                        let tile_x = (x - MAP_X) / TILE_PIXELS;
                        let tile_y = (y - MAP_Y) / TILE_PIXELS;
                        last_drag_tile = Some((tile_x, tile_y));
                        let block = if selected == "junction" {
                            blocks.junction.clone()
                        } else {
                            blocks.conveyor.clone()
                        };
                        if remove_mode || button == 3 {
                            world.set_block(
                                tile_x,
                                tile_y,
                                blocks.air_floor().block.clone(),
                                derelict.clone(),
                                0,
                            );
                        } else {
                            world.set_block(tile_x, tile_y, block, derelict.clone(), rotation);
                        }
                        frame = WorldRenderer::default().render(&world);
                        image = CpuRenderer::render(&frame, 512, 320);
                    } else if (548..698).contains(&x) && (290..332).contains(&y) {
                        selected = "conveyor";
                        remove_mode = false;
                    } else if (548..698).contains(&x) && (340..382).contains(&y) {
                        selected = "junction";
                        remove_mode = false;
                    } else if (548..698).contains(&x) && (390..432).contains(&y) {
                        rotation = (rotation + 1) % 4;
                    } else if (532..682).contains(&x) && (450..492).contains(&y) {
                        remove_mode = !remove_mode;
                    } else if (28..178).contains(&x) && (450..492).contains(&y) {
                        paused = !paused;
                    } else if (196..346).contains(&x) && (450..492).contains(&y) {
                        world.update_buildings();
                        ticks += 1;
                        paused = true;
                        frame = WorldRenderer::default().render(&world);
                        image = CpuRenderer::render(&frame, 512, 320);
                    } else if (364..514).contains(&x) && (450..492).contains(&y) {
                        ticks = 0;
                        paused = true;
                        reset_demo_world(&mut world, &blocks, &derelict);
                        frame = WorldRenderer::default().render(&world);
                        image = CpuRenderer::render(&frame, 512, 320);
                    }
                    draw_ui(
                        display,
                        window,
                        gc,
                        paused,
                        ticks,
                        &image,
                        selected,
                        remove_mode,
                        rotation,
                        hover,
                    );
                }
                BUTTON_RELEASE => {
                    dragging = false;
                    drag_button = 0;
                    last_drag_tile = None;
                }
                DESTROY_NOTIFY => unsafe {
                    XFreeGC(display, gc);
                    XDestroyWindow(display, window);
                    XCloseDisplay(display);
                    return;
                },
                _ => {}
            }
        }
        if !paused && last_tick.elapsed() >= Duration::from_millis(500) {
            world.update_buildings();
            ticks += 1;
            last_tick = std::time::Instant::now();
            frame = WorldRenderer::default().render(&world);
            image = CpuRenderer::render(&frame, 512, 320);
            draw_ui(
                display,
                window,
                gc,
                paused,
                ticks,
                &image,
                selected,
                remove_mode,
                rotation,
                hover,
            );
        }
        std::thread::sleep(Duration::from_millis(16));
    }
}
