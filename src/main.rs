#![windows_subsystem = "windows"]

mod renderer;
mod settings;

use renderer::TailRenderer;
use settings::Settings;
use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use std::time::Instant;

type HWND = *mut c_void;
type HINSTANCE = *mut c_void;
type HICON = *mut c_void;
type HCURSOR = *mut c_void;
type HBRUSH = *mut c_void;
type HMENU = *mut c_void;
type HDC = *mut c_void;
type HBITMAP = *mut c_void;
type HGDIOBJ = *mut c_void;
type HKEY = *mut c_void;
type WPARAM = usize;
type LPARAM = isize;
type LRESULT = isize;
type BOOL = i32;
type UINT = u32;
type DWORD = u32;
type LONG = i32;
type WORD = u16;
type BYTE = u8;

const WS_POPUP: DWORD = 0x8000_0000;
const WS_VISIBLE: DWORD = 0x1000_0000;
const WS_EX_TOPMOST: DWORD = 0x0000_0008;
const WS_EX_TRANSPARENT: DWORD = 0x0000_0020;
const WS_EX_TOOLWINDOW: DWORD = 0x0000_0080;
const WS_EX_LAYERED: DWORD = 0x0008_0000;
const WS_EX_NOACTIVATE: DWORD = 0x0800_0000;

const SM_XVIRTUALSCREEN: i32 = 76;
const SM_YVIRTUALSCREEN: i32 = 77;
const SM_CXVIRTUALSCREEN: i32 = 78;
const SM_CYVIRTUALSCREEN: i32 = 79;

const WM_DESTROY: UINT = 0x0002;
const WM_TIMER: UINT = 0x0113;
const WM_COMMAND: UINT = 0x0111;
const WM_APP: UINT = 0x8000;
const WM_TRAYICON: UINT = WM_APP + 1;
const WM_RBUTTONUP: UINT = 0x0205;
const WM_LBUTTONDBLCLK: UINT = 0x0203;

const NIM_ADD: DWORD = 0x0000_0000;
const NIM_MODIFY: DWORD = 0x0000_0001;
const NIM_DELETE: DWORD = 0x0000_0002;
const NIF_MESSAGE: UINT = 0x0000_0001;
const NIF_ICON: UINT = 0x0000_0002;
const NIF_TIP: UINT = 0x0000_0004;

const MF_STRING: UINT = 0x0000_0000;
const MF_SEPARATOR: UINT = 0x0000_0800;
const MF_CHECKED: UINT = 0x0000_0008;
const MF_UNCHECKED: UINT = 0x0000_0000;
const TPM_RIGHTBUTTON: UINT = 0x0002;
const TPM_BOTTOMALIGN: UINT = 0x0020;

const BI_RGB: DWORD = 0;
const DIB_RGB_COLORS: UINT = 0;
const AC_SRC_OVER: BYTE = 0x00;
const AC_SRC_ALPHA: BYTE = 0x01;
const ULW_ALPHA: DWORD = 0x0000_0002;

const VK_LBUTTON: i32 = 0x01;
const IDI_APPLICATION: *const u16 = 32512 as *const u16;

const TIMER_ID: usize = 1;
const TIMER_INTERVAL_MS: UINT = 16; // ~60 FPS

const ID_TOGGLE_PAUSE: usize = 1001;
const ID_TOGGLE_SPARKS: usize = 1002;
const ID_TOGGLE_AUTOSTART: usize = 1003;
const ID_COLOR_RED: usize = 1010;
const ID_COLOR_BLUE: usize = 1011;
const ID_COLOR_CYAN: usize = 1012;
const ID_COLOR_ORANGE: usize = 1013;
const ID_COLOR_GREEN: usize = 1014;
const ID_COLOR_PURPLE: usize = 1015;
const ID_RESET: usize = 1020;
const ID_QUIT: usize = 1099;

#[repr(C)]
#[derive(Clone, Copy)]
struct POINT {
    x: LONG,
    y: LONG,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct SIZE {
    cx: LONG,
    cy: LONG,
}

#[repr(C)]
struct MSG {
    hwnd: HWND,
    message: UINT,
    w_param: WPARAM,
    l_param: LPARAM,
    time: DWORD,
    pt: POINT,
}

#[repr(C)]
struct WNDCLASSW {
    style: UINT,
    lpfn_wnd_proc: Option<unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT>,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: HINSTANCE,
    h_icon: HICON,
    h_cursor: HCURSOR,
    hbr_background: HBRUSH,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
}

#[repr(C)]
struct BITMAPINFOHEADER {
    bi_size: DWORD,
    bi_width: LONG,
    bi_height: LONG,
    bi_planes: WORD,
    bi_bit_count: WORD,
    bi_compression: DWORD,
    bi_size_image: DWORD,
    bi_x_pels_per_meter: LONG,
    bi_y_pels_per_meter: LONG,
    bi_clr_used: DWORD,
    bi_clr_important: DWORD,
}

#[repr(C)]
struct BITMAPINFO {
    bmi_header: BITMAPINFOHEADER,
    bmi_colors: [DWORD; 1],
}

#[repr(C)]
struct BLENDFUNCTION {
    blend_op: BYTE,
    blend_flags: BYTE,
    source_constant_alpha: BYTE,
    alpha_format: BYTE,
}

#[repr(C)]
struct ICONINFO {
    f_icon: BOOL,
    x_hotspot: DWORD,
    y_hotspot: DWORD,
    hbm_mask: HBITMAP,
    hbm_color: HBITMAP,
}

#[repr(C)]
struct NOTIFYICONDATAW {
    cb_size: DWORD,
    h_wnd: HWND,
    u_id: UINT,
    u_flags: UINT,
    u_callback_message: UINT,
    h_icon: HICON,
    sz_tip: [u16; 128],
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(lp_module_name: *const u16) -> HINSTANCE;
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassW(lp_wnd_class: *const WNDCLASSW) -> WORD;
    fn CreateWindowExW(
        dw_ex_style: DWORD,
        lp_class_name: *const u16,
        lp_window_name: *const u16,
        dw_style: DWORD,
        x: i32,
        y: i32,
        n_width: i32,
        n_height: i32,
        h_wnd_parent: HWND,
        h_menu: HMENU,
        h_instance: HINSTANCE,
        lp_param: *mut c_void,
    ) -> HWND;
    fn DefWindowProcW(h_wnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT;
    fn GetMessageW(lp_msg: *mut MSG, h_wnd: HWND, min: UINT, max: UINT) -> BOOL;
    fn TranslateMessage(lp_msg: *const MSG) -> BOOL;
    fn DispatchMessageW(lp_msg: *const MSG) -> LRESULT;
    fn PostQuitMessage(n_exit_code: i32);
    fn DestroyWindow(h_wnd: HWND) -> BOOL;
    fn GetSystemMetrics(n_index: i32) -> i32;
    fn GetCursorPos(lp_point: *mut POINT) -> BOOL;
    fn GetAsyncKeyState(v_key: i32) -> i16;
    fn SetTimer(h_wnd: HWND, n_id_event: usize, u_elapse: UINT, lp_timer_func: *mut c_void) -> usize;
    fn KillTimer(h_wnd: HWND, u_id_event: usize) -> BOOL;
    fn LoadIconW(h_instance: HINSTANCE, lp_icon_name: *const u16) -> HICON;
    fn CreateIconIndirect(piconinfo: *const ICONINFO) -> HICON;
    fn DestroyIcon(h_icon: HICON) -> BOOL;
    fn GetDC(h_wnd: HWND) -> HDC;
    fn ReleaseDC(h_wnd: HWND, h_dc: HDC) -> i32;
    fn UpdateLayeredWindow(
        h_wnd: HWND,
        hdc_dst: HDC,
        ppt_dst: *const POINT,
        psize: *const SIZE,
        hdc_src: HDC,
        ppt_src: *const POINT,
        cr_key: DWORD,
        pblend: *const BLENDFUNCTION,
        dw_flags: DWORD,
    ) -> BOOL;
    fn CreatePopupMenu() -> HMENU;
    fn AppendMenuW(h_menu: HMENU, u_flags: UINT, u_id_new_item: usize, lp_new_item: *const u16) -> BOOL;
    fn TrackPopupMenu(
        h_menu: HMENU,
        u_flags: UINT,
        x: i32,
        y: i32,
        n_reserved: i32,
        h_wnd: HWND,
        prc_rect: *const c_void,
    ) -> BOOL;
    fn DestroyMenu(h_menu: HMENU) -> BOOL;
    fn SetForegroundWindow(h_wnd: HWND) -> BOOL;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateCompatibleDC(hdc: HDC) -> HDC;
    fn DeleteDC(hdc: HDC) -> BOOL;
    fn CreateBitmap(
        n_width: i32,
        n_height: i32,
        n_planes: UINT,
        n_bit_count: UINT,
        lp_bits: *const c_void,
    ) -> HBITMAP;
    fn CreateDIBSection(
        hdc: HDC,
        pbmi: *const BITMAPINFO,
        usage: UINT,
        ppv_bits: *mut *mut c_void,
        h_section: *mut c_void,
        offset: DWORD,
    ) -> HBITMAP;
    fn SelectObject(hdc: HDC, h: HGDIOBJ) -> HGDIOBJ;
    fn DeleteObject(ho: HGDIOBJ) -> BOOL;
}

const HKEY_CURRENT_USER: HKEY = 0x8000_0001u32 as usize as HKEY;
const KEY_SET_VALUE: DWORD = 0x0002;
const REG_SZ: DWORD = 1;
const RUN_REG_PATH: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_VALUE_NAME: &str = "CursorTailRust";

#[link(name = "advapi32")]
extern "system" {
    fn RegOpenKeyExW(
        h_key: HKEY,
        lp_sub_key: *const u16,
        ul_options: DWORD,
        sam_desired: DWORD,
        phk_result: *mut HKEY,
    ) -> i32;
    fn RegSetValueExW(
        h_key: HKEY,
        lp_value_name: *const u16,
        reserved: DWORD,
        dw_type: DWORD,
        lp_data: *const u8,
        cb_data: DWORD,
    ) -> i32;
    fn RegDeleteValueW(h_key: HKEY, lp_value_name: *const u16) -> i32;
    fn RegCloseKey(h_key: HKEY) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    fn Shell_NotifyIconW(dw_message: DWORD, lp_data: *const NOTIFYICONDATAW) -> BOOL;
}

struct AppState {
    origin_x: i32,
    origin_y: i32,
    width: i32,
    height: i32,
    mem_dc: HDC,
    bitmap: HBITMAP,
    old_bitmap: HGDIOBJ,
    pixels: *mut u32,
    renderer: TailRenderer,
    settings: Settings,
    start_time: Instant,
    paused: bool,
    prev_lbutton: bool,
    tray_data: NOTIFYICONDATAW,
}

static mut APP_STATE: *mut AppState = null_mut();

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn dist_to_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> (f32, f32) {
    let abx = bx - ax;
    let aby = by - ay;
    let len_sq = abx * abx + aby * aby;
    let t = if len_sq > 0.0 {
        (((px - ax) * abx + (py - ay) * aby) / len_sq).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let cx = ax + t * abx;
    let cy = ay + t * aby;
    ((px - cx).hypot(py - cy), t)
}

unsafe fn create_tray_icon((ar, ag, ab): (u8, u8, u8)) -> HICON {
    let size: i32 = 32;
    let mut pixels = vec![0u32; (size * size) as usize];

    // Quadratic curve control points for a simple sleek comet tail
    let p0 = (7.5f32, 23.0f32);
    let p1 = (13.0f32, 13.0f32);
    let p2 = (22.0f32, 9.5f32);
    let segs = 16;

    for y in 0..size {
        for x in 0..size {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;

            // Subtle dark rounded badge so icon pops on both light and dark taskbars
            let dc = (px - 16.0).hypot(py - 16.0);
            let badge_a = ((15.0 - dc) / 1.0).clamp(0.0, 1.0) * 0.92;

            let mut r = 20.0 * badge_a;
            let mut g = 20.0 * badge_a;
            let mut b = 26.0 * badge_a;
            let mut a = badge_a;

            // Subtle border ring
            let ring = (1.0 - (dc - 13.8).abs() / 0.9).clamp(0.0, 1.0) * 0.18;
            r += 255.0 * ring;
            g += 255.0 * ring;
            b += 255.0 * ring;
            a = a.max(ring);

            // Tail glow + crisp tapering core along quadratic curve
            let mut best_glow = 0.0f32;
            let mut best_core = 0.0f32;
            let mut prev = p0;
            for i in 1..=segs {
                let u = i as f32 / segs as f32;
                let inv = 1.0 - u;
                let curr = (
                    inv * inv * p0.0 + 2.0 * inv * u * p1.0 + u * u * p2.0,
                    inv * inv * p0.1 + 2.0 * inv * u * p1.1 + u * u * p2.1,
                );
                let (d, t_seg) = dist_to_segment(px, py, prev.0, prev.1, curr.0, curr.1);
                let progress = ((i - 1) as f32 + t_seg) / segs as f32;
                let radius = 0.5 + 2.8 * progress * progress;

                let core = ((radius + 0.7 - d) / 1.0).clamp(0.0, 1.0) * (0.25 + 0.75 * progress);
                let glow = ((radius + 3.6 - d) / 4.2).clamp(0.0, 1.0);
                let glow = glow * glow * 0.55 * progress;

                if core > best_core {
                    best_core = core;
                }
                if glow > best_glow {
                    best_glow = glow;
                }
                prev = curr;
            }

            // Head dot + white specular center
            let dh = (px - p2.0).hypot(py - p2.1);
            let head_glow = ((7.0 - dh) / 5.5).clamp(0.0, 1.0);
            let head_glow = head_glow * head_glow * 0.6;
            let head = ((3.4 - dh) / 0.9).clamp(0.0, 1.0);
            let white = ((1.8 - dh) / 0.9).clamp(0.0, 1.0) * 0.92;

            let accent_glow = best_glow.max(head_glow);
            let accent_core = best_core.max(head);

            // Blend accent glow & core over badge (straight alpha for 32-bit DIB icon)
            let blend_rgb = (ar as f32, ag as f32, ab as f32);
            if accent_glow > 0.0 {
                let k = accent_glow;
                r = r * (1.0 - k) + blend_rgb.0 * k;
                g = g * (1.0 - k) + blend_rgb.1 * k;
                b = b * (1.0 - k) + blend_rgb.2 * k;
                a = a.max(k);
            }
            if accent_core > 0.0 {
                let k = accent_core;
                r = r * (1.0 - k) + blend_rgb.0 * k;
                g = g * (1.0 - k) + blend_rgb.1 * k;
                b = b * (1.0 - k) + blend_rgb.2 * k;
                a = a.max(k);
            }
            if white > 0.0 {
                let k = white;
                r = r * (1.0 - k) + 255.0 * k;
                g = g * (1.0 - k) + 255.0 * k;
                b = b * (1.0 - k) + 255.0 * k;
                a = a.max(k);
            }

            let out_a = (a.clamp(0.0, 1.0) * 255.0).round() as u32;
            let out_r = r.clamp(0.0, 255.0).round() as u32;
            let out_g = g.clamp(0.0, 255.0).round() as u32;
            let out_b = b.clamp(0.0, 255.0).round() as u32;
            pixels[(y * size + x) as usize] = (out_a << 24) | (out_r << 16) | (out_g << 8) | out_b;
        }
    }

    let screen_dc = GetDC(null_mut());
    let bmi = BITMAPINFO {
        bmi_header: BITMAPINFOHEADER {
            bi_size: size_of::<BITMAPINFOHEADER>() as DWORD,
            bi_width: size,
            bi_height: -size, // top-down DIB
            bi_planes: 1,
            bi_bit_count: 32,
            bi_compression: BI_RGB,
            bi_size_image: 0,
            bi_x_pels_per_meter: 0,
            bi_y_pels_per_meter: 0,
            bi_clr_used: 0,
            bi_clr_important: 0,
        },
        bmi_colors: [0],
    };

    let mut bits: *mut c_void = null_mut();
    let hbm_color = CreateDIBSection(screen_dc, &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
    ReleaseDC(null_mut(), screen_dc);
    if hbm_color.is_null() || bits.is_null() {
        return LoadIconW(null_mut(), IDI_APPLICATION);
    }

    std::ptr::copy_nonoverlapping(pixels.as_ptr(), bits as *mut u32, pixels.len());

    let mask_bytes = vec![0u8; ((size * size) / 8) as usize];
    let hbm_mask = CreateBitmap(size, size, 1, 1, mask_bytes.as_ptr() as *const c_void);

    let icon_info = ICONINFO {
        f_icon: 1,
        x_hotspot: 0,
        y_hotspot: 0,
        hbm_mask,
        hbm_color,
    };
    let hicon = CreateIconIndirect(&icon_info);
    DeleteObject(hbm_color);
    DeleteObject(hbm_mask);

    if hicon.is_null() {
        LoadIconW(null_mut(), IDI_APPLICATION)
    } else {
        hicon
    }
}

unsafe fn update_tray_icon(state: &mut AppState) {
    let old_icon = state.tray_data.h_icon;
    state.tray_data.h_icon = create_tray_icon(state.settings.rgb());
    Shell_NotifyIconW(NIM_MODIFY, &state.tray_data);
    if !old_icon.is_null() {
        DestroyIcon(old_icon);
    }
}

unsafe fn set_windows_autostart(enabled: bool) {
    let sub_key = wide(RUN_REG_PATH);
    let val_name = wide(RUN_VALUE_NAME);
    let mut hkey: HKEY = null_mut();
    if RegOpenKeyExW(HKEY_CURRENT_USER, sub_key.as_ptr(), 0, KEY_SET_VALUE, &mut hkey) != 0 {
        return;
    }
    if enabled {
        if let Ok(exe) = std::env::current_exe() {
            let quoted = format!("\"{}\"", exe.to_string_lossy());
            let data = wide(&quoted);
            let byte_len = (data.len() * size_of::<u16>()) as DWORD;
            RegSetValueExW(
                hkey,
                val_name.as_ptr(),
                0,
                REG_SZ,
                data.as_ptr() as *const u8,
                byte_len,
            );
        }
    } else {
        RegDeleteValueW(hkey, val_name.as_ptr());
    }
    RegCloseKey(hkey);
}

unsafe fn show_tray_menu(hwnd: HWND, state: &AppState) {
    let menu = CreatePopupMenu();
    if menu.is_null() {
        return;
    }

    let pause_label = if state.paused { "Resume Tail" } else { "Pause Tail" };
    AppendMenuW(menu, MF_STRING, ID_TOGGLE_PAUSE, wide(pause_label).as_ptr());

    let sparks_flag = if state.settings.sparks {
        MF_STRING | MF_CHECKED
    } else {
        MF_STRING | MF_UNCHECKED
    };
    AppendMenuW(menu, sparks_flag, ID_TOGGLE_SPARKS, wide("Trail Dust").as_ptr());

    let auto_flag = if state.settings.autostart {
        MF_STRING | MF_CHECKED
    } else {
        MF_STRING | MF_UNCHECKED
    };
    AppendMenuW(menu, auto_flag, ID_TOGGLE_AUTOSTART, wide("Start with Windows").as_ptr());

    AppendMenuW(menu, MF_SEPARATOR, 0, null());

    let colors: &[(usize, &str, &str)] = &[
        (ID_COLOR_RED, "Color: Red", "#ff0000"),
        (ID_COLOR_BLUE, "Color: Dark Blue", "#0f46d2"),
        (ID_COLOR_CYAN, "Color: Cyan", "#00d4ff"),
        (ID_COLOR_ORANGE, "Color: Orange", "#ff5a00"),
        (ID_COLOR_GREEN, "Color: Green", "#00c853"),
        (ID_COLOR_PURPLE, "Color: Purple", "#9c27b0"),
    ];
    for &(id, label, hex) in colors {
        let flag = if state.settings.color.eq_ignore_ascii_case(hex) {
            MF_STRING | MF_CHECKED
        } else {
            MF_STRING | MF_UNCHECKED
        };
        AppendMenuW(menu, flag, id, wide(label).as_ptr());
    }

    AppendMenuW(menu, MF_SEPARATOR, 0, null());
    AppendMenuW(menu, MF_STRING, ID_RESET, wide("Reset Defaults").as_ptr());
    AppendMenuW(menu, MF_STRING, ID_QUIT, wide("Quit").as_ptr());

    let mut pt = POINT { x: 0, y: 0 };
    GetCursorPos(&mut pt);
    SetForegroundWindow(hwnd);
    TrackPopupMenu(menu, TPM_RIGHTBUTTON | TPM_BOTTOMALIGN, pt.x, pt.y, 0, hwnd, null());
    DestroyMenu(menu);
}

unsafe fn push_frame(hwnd: HWND, state: &mut AppState) {
    let screen_dc = GetDC(null_mut());
    let pt_dst = POINT {
        x: state.origin_x,
        y: state.origin_y,
    };
    let size = SIZE {
        cx: state.width,
        cy: state.height,
    };
    let pt_src = POINT { x: 0, y: 0 };
    let blend = BLENDFUNCTION {
        blend_op: AC_SRC_OVER,
        blend_flags: 0,
        source_constant_alpha: 255,
        alpha_format: AC_SRC_ALPHA,
    };
    UpdateLayeredWindow(
        hwnd,
        screen_dc,
        &pt_dst,
        &size,
        state.mem_dc,
        &pt_src,
        0,
        &blend,
        ULW_ALPHA,
    );
    ReleaseDC(null_mut(), screen_dc);
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: UINT,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    match msg {
        WM_TIMER => {
            if !APP_STATE.is_null() {
                let state = &mut *APP_STATE;
                let now_ms = state.start_time.elapsed().as_secs_f32() * 1000.0;

                let mut pt = POINT { x: 0, y: 0 };
                GetCursorPos(&mut pt);
                let rel_x = (pt.x - state.origin_x) as f32;
                let rel_y = (pt.y - state.origin_y) as f32;

                let lbutton_down = (GetAsyncKeyState(VK_LBUTTON) as u16 & 0x8000) != 0;
                if lbutton_down && !state.prev_lbutton && !state.paused {
                    state.renderer.trigger_click(rel_x, rel_y, &state.settings, now_ms);
                }
                state.prev_lbutton = lbutton_down;

                let buf_len = (state.width as usize) * (state.height as usize);
                let buf = std::slice::from_raw_parts_mut(state.pixels, buf_len);
                let dirty = state.renderer.update_and_draw(
                    buf,
                    state.width,
                    state.height,
                    (rel_x, rel_y),
                    state.paused,
                    &state.settings,
                    now_ms,
                );
                if dirty {
                    push_frame(hwnd, state);
                }
            }
            0
        }
        WM_TRAYICON => {
            if !APP_STATE.is_null() {
                let state = &mut *APP_STATE;
                let event = l_param as UINT;
                if event == WM_RBUTTONUP {
                    show_tray_menu(hwnd, state);
                } else if event == WM_LBUTTONDBLCLK {
                    state.paused = !state.paused;
                    if state.paused {
                        state.renderer.clear_state();
                    }
                }
            }
            0
        }
        WM_COMMAND => {
            if !APP_STATE.is_null() {
                let state = &mut *APP_STATE;
                let cmd = w_param & 0xFFFF;
                match cmd {
                    ID_TOGGLE_PAUSE => {
                        state.paused = !state.paused;
                        if state.paused {
                            state.renderer.clear_state();
                        }
                    }
                    ID_TOGGLE_SPARKS => {
                        state.settings.sparks = !state.settings.sparks;
                        state.settings.save();
                    }
                    ID_TOGGLE_AUTOSTART => {
                        state.settings.autostart = !state.settings.autostart;
                        set_windows_autostart(state.settings.autostart);
                        state.settings.save();
                    }
                    ID_COLOR_RED => {
                        state.settings.color = "#ff0000".to_string();
                        state.settings.save();
                        update_tray_icon(state);
                    }
                    ID_COLOR_BLUE => {
                        state.settings.color = "#0f46d2".to_string();
                        state.settings.save();
                        update_tray_icon(state);
                    }
                    ID_COLOR_CYAN => {
                        state.settings.color = "#00d4ff".to_string();
                        state.settings.save();
                        update_tray_icon(state);
                    }
                    ID_COLOR_ORANGE => {
                        state.settings.color = "#ff5a00".to_string();
                        state.settings.save();
                        update_tray_icon(state);
                    }
                    ID_COLOR_GREEN => {
                        state.settings.color = "#00c853".to_string();
                        state.settings.save();
                        update_tray_icon(state);
                    }
                    ID_COLOR_PURPLE => {
                        state.settings.color = "#9c27b0".to_string();
                        state.settings.save();
                        update_tray_icon(state);
                    }
                    ID_RESET => {
                        state.settings = Settings::default();
                        set_windows_autostart(state.settings.autostart);
                        state.settings.save();
                        update_tray_icon(state);
                    }
                    ID_QUIT => {
                        DestroyWindow(hwnd);
                    }
                    _ => {}
                }
            }
            0
        }
        WM_DESTROY => {
            KillTimer(hwnd, TIMER_ID);
            if !APP_STATE.is_null() {
                let state = Box::from_raw(APP_STATE);
                APP_STATE = null_mut();
                Shell_NotifyIconW(NIM_DELETE, &state.tray_data);
                if !state.tray_data.h_icon.is_null() {
                    DestroyIcon(state.tray_data.h_icon);
                }
                SelectObject(state.mem_dc, state.old_bitmap);
                DeleteObject(state.bitmap);
                DeleteDC(state.mem_dc);
            }
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, w_param, l_param),
    }
}

fn main() {
    unsafe {
        let h_instance = GetModuleHandleW(null());
        let class_name = wide("CursorTailRustOverlay");
        let title = wide("Cursor Tail Animation");

        let wc = WNDCLASSW {
            style: 0,
            lpfn_wnd_proc: Some(wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance,
            h_icon: LoadIconW(null_mut(), IDI_APPLICATION),
            h_cursor: null_mut(),
            hbr_background: null_mut(),
            lpsz_menu_name: null(),
            lpsz_class_name: class_name.as_ptr(),
        };
        RegisterClassW(&wc);

        let origin_x = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let origin_y = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let width = GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1);
        let height = GetSystemMetrics(SM_CYVIRTUALSCREEN).max(1);

        let ex_style =
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        let hwnd = CreateWindowExW(
            ex_style,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_POPUP | WS_VISIBLE,
            origin_x,
            origin_y,
            width,
            height,
            null_mut(),
            null_mut(),
            h_instance,
            null_mut(),
        );
        if hwnd.is_null() {
            return;
        }

        let screen_dc = GetDC(null_mut());
        let mem_dc = CreateCompatibleDC(screen_dc);

        let bmi = BITMAPINFO {
            bmi_header: BITMAPINFOHEADER {
                bi_size: size_of::<BITMAPINFOHEADER>() as DWORD,
                bi_width: width,
                bi_height: -height, // top-down DIB
                bi_planes: 1,
                bi_bit_count: 32,
                bi_compression: BI_RGB,
                bi_size_image: 0,
                bi_x_pels_per_meter: 0,
                bi_y_pels_per_meter: 0,
                bi_clr_used: 0,
                bi_clr_important: 0,
            },
            bmi_colors: [0],
        };

        let mut bits: *mut c_void = null_mut();
        let bitmap = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        ReleaseDC(null_mut(), screen_dc);

        if bitmap.is_null() || bits.is_null() {
            DeleteDC(mem_dc);
            return;
        }
        let old_bitmap = SelectObject(mem_dc, bitmap);

        let settings = Settings::load();
        set_windows_autostart(settings.autostart);
        let tray_icon = create_tray_icon(settings.rgb());

        let mut tray_data: NOTIFYICONDATAW = zeroed();
        tray_data.cb_size = size_of::<NOTIFYICONDATAW>() as DWORD;
        tray_data.h_wnd = hwnd;
        tray_data.u_id = 1;
        tray_data.u_flags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        tray_data.u_callback_message = WM_TRAYICON;
        tray_data.h_icon = tray_icon;
        let tip = wide("Cursor Tail Animation (Rust)");
        let copy_len = tip.len().min(tray_data.sz_tip.len());
        tray_data.sz_tip[..copy_len].copy_from_slice(&tip[..copy_len]);
        Shell_NotifyIconW(NIM_ADD, &tray_data);

        let state = Box::new(AppState {
            origin_x,
            origin_y,
            width,
            height,
            mem_dc,
            bitmap,
            old_bitmap,
            pixels: bits as *mut u32,
            renderer: TailRenderer::new(0xC0FF_EE42_1337_BEEF),
            settings,
            start_time: Instant::now(),
            paused: false,
            prev_lbutton: false,
            tray_data,
        });
        APP_STATE = Box::into_raw(state);

        // Push initial transparent frame
        push_frame(hwnd, &mut *APP_STATE);

        SetTimer(hwnd, TIMER_ID, TIMER_INTERVAL_MS, null_mut());

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
