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
const WS_OVERLAPPED: DWORD = 0x0000_0000;
const WS_CAPTION: DWORD = 0x00C0_0000;
const WS_SYSMENU: DWORD = 0x0008_0000;
const WS_MINIMIZEBOX: DWORD = 0x0002_0000;
const WS_EX_TOPMOST: DWORD = 0x0000_0008;
const WS_EX_TRANSPARENT: DWORD = 0x0000_0020;
const WS_EX_TOOLWINDOW: DWORD = 0x0000_0080;
const WS_EX_LAYERED: DWORD = 0x0008_0000;
const WS_EX_NOACTIVATE: DWORD = 0x0800_0000;

const SW_HIDE: i32 = 0;
const SW_SHOW: i32 = 5;
const SPI_GETWORKAREA: UINT = 0x0030;

const WM_DESTROY: UINT = 0x0002;
const WM_PAINT: UINT = 0x000F;
const WM_CLOSE: UINT = 0x0010;
const WM_SETICON: UINT = 0x0080;
const WM_TIMER: UINT = 0x0113;
const WM_COMMAND: UINT = 0x0111;
const WM_LBUTTONUP: UINT = 0x0202;
const WM_RBUTTONUP: UINT = 0x0205;
const WM_APP: UINT = 0x8000;
const WM_TRAYICON: UINT = WM_APP + 1;

const ICON_SMALL: WPARAM = 0;
const ICON_BIG: WPARAM = 1;
const IDC_ARROW: *const u16 = 32512 as *const u16;
const TRANSPARENT_BK: i32 = 1;
const DT_LEFT: UINT = 0x0000_0000;
const DT_CENTER: UINT = 0x0000_0001;
const DT_RIGHT: UINT = 0x0000_0002;
const DT_VCENTER: UINT = 0x0000_0004;
const DT_SINGLELINE: UINT = 0x0000_0020;
const FW_NORMAL: i32 = 400;
const FW_SEMIBOLD: i32 = 600;
const FW_BOLD: i32 = 700;
const DEFAULT_CHARSET: DWORD = 1;
const CLEARTYPE_QUALITY: DWORD = 5;
const PS_SOLID: i32 = 0;
const NULL_BRUSH: i32 = 5;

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
const ID_COLOR_CUSTOM: usize = 1016;
const ID_RESET: usize = 1020;
const ID_QUIT: usize = 1099;

const SM_XVIRTUALSCREEN: i32 = 76;
const SM_YVIRTUALSCREEN: i32 = 77;
const SM_CXVIRTUALSCREEN: i32 = 78;
const SM_CYVIRTUALSCREEN: i32 = 79;

const COLOR_PRESETS: &[(&str, &str)] = &[
    ("Color: Red", "#ff0000"),
    ("Color: Dark Blue", "#0f46d2"),
    ("Color: Cyan", "#00d4ff"),
    ("Color: Orange", "#ff5a00"),
    ("Color: Green", "#00c853"),
    ("Color: Purple", "#9c27b0"),
];

const PANEL_W: i32 = 320;
const PANEL_H: i32 = 304;

#[repr(C)]
#[derive(Clone, Copy)]
struct RECT {
    left: LONG,
    top: LONG,
    right: LONG,
    bottom: LONG,
}

#[repr(C)]
struct PAINTSTRUCT {
    hdc: HDC,
    f_erase: BOOL,
    rc_paint: RECT,
    f_restore: BOOL,
    f_inc_update: BOOL,
    rgb_reserved: [BYTE; 32],
}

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
    fn ShowWindow(h_wnd: HWND, n_cmd_show: i32) -> BOOL;
    fn IsWindowVisible(h_wnd: HWND) -> BOOL;
    fn InvalidateRect(h_wnd: HWND, lp_rect: *const RECT, b_erase: BOOL) -> BOOL;
    fn BeginPaint(h_wnd: HWND, lp_paint: *mut PAINTSTRUCT) -> HDC;
    fn EndPaint(h_wnd: HWND, lp_paint: *const PAINTSTRUCT) -> BOOL;
    fn FillRect(hdc: HDC, lprc: *const RECT, hbr: HBRUSH) -> i32;
    fn DrawTextW(
        hdc: HDC,
        lpch_text: *const u16,
        cch_text: i32,
        lprc: *mut RECT,
        format: UINT,
    ) -> i32;
    fn LoadCursorW(h_instance: HINSTANCE, lp_cursor_name: *const u16) -> HCURSOR;
    fn SendMessageW(h_wnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT;
    fn AdjustWindowRectEx(
        lp_rect: *mut RECT,
        dw_style: DWORD,
        b_menu: BOOL,
        dw_ex_style: DWORD,
    ) -> BOOL;
    fn SystemParametersInfoW(
        ui_action: UINT,
        ui_param: UINT,
        pv_param: *mut c_void,
        f_win_ini: UINT,
    ) -> BOOL;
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
    fn CreateSolidBrush(color: DWORD) -> HBRUSH;
    fn CreatePen(i_style: i32, c_width: i32, color: DWORD) -> HGDIOBJ;
    fn GetStockObject(i: i32) -> HGDIOBJ;
    fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    fn SetTextColor(hdc: HDC, color: DWORD) -> DWORD;
    fn RoundRect(
        hdc: HDC,
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
        width: i32,
        height: i32,
    ) -> BOOL;
    fn Ellipse(hdc: HDC, left: i32, top: i32, right: i32, bottom: i32) -> BOOL;
    fn CreateFontW(
        c_height: i32,
        c_width: i32,
        c_escapement: i32,
        c_orientation: i32,
        c_weight: i32,
        b_italic: DWORD,
        b_underline: DWORD,
        b_strike_out: DWORD,
        i_char_set: DWORD,
        i_out_precision: DWORD,
        i_clip_precision: DWORD,
        i_quality: DWORD,
        i_pitch_and_family: DWORD,
        psz_face_name: *const u16,
    ) -> HGDIOBJ;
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

const CC_RGBINIT: DWORD = 0x0000_0001;
const CC_FULLOPEN: DWORD = 0x0000_0002;

#[repr(C)]
struct CHOOSECOLORW {
    l_struct_size: DWORD,
    hwnd_owner: HWND,
    h_instance: HWND,
    rgb_result: DWORD,
    lp_cust_colors: *mut DWORD,
    flags: DWORD,
    l_cust_data: LPARAM,
    lpfn_hook: *mut c_void,
    lp_template_name: *const u16,
}

#[link(name = "comdlg32")]
extern "system" {
    fn ChooseColorW(lpcc: *mut CHOOSECOLORW) -> BOOL;
}

#[link(name = "shell32")]
extern "system" {
    fn Shell_NotifyIconW(dw_message: DWORD, lp_data: *const NOTIFYICONDATAW) -> BOOL;
}

struct AppState {
    overlay_hwnd: HWND,
    panel_hwnd: HWND,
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
    custom_colors: [DWORD; 16],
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

#[inline]
fn colorref(r: u8, g: u8, b: u8) -> DWORD {
    (r as DWORD) | ((g as DWORD) << 8) | ((b as DWORD) << 16)
}

unsafe fn update_tray_icon(state: &mut AppState) {
    let old_icon = state.tray_data.h_icon;
    let new_icon = create_tray_icon(state.settings.rgb());
    state.tray_data.h_icon = new_icon;
    Shell_NotifyIconW(NIM_MODIFY, &state.tray_data);
    if !state.panel_hwnd.is_null() {
        SendMessageW(state.panel_hwnd, WM_SETICON, ICON_SMALL, new_icon as LPARAM);
        SendMessageW(state.panel_hwnd, WM_SETICON, ICON_BIG, new_icon as LPARAM);
        InvalidateRect(state.panel_hwnd, null(), 0);
    }
    if !old_icon.is_null() {
        DestroyIcon(old_icon);
    }
}

unsafe fn repaint_panel(state: &AppState) {
    if !state.panel_hwnd.is_null() {
        InvalidateRect(state.panel_hwnd, null(), 0);
    }
}

unsafe fn toggle_panel_window(state: &AppState) {
    if state.panel_hwnd.is_null() {
        return;
    }
    if IsWindowVisible(state.panel_hwnd) != 0 {
        ShowWindow(state.panel_hwnd, SW_HIDE);
    } else {
        InvalidateRect(state.panel_hwnd, null(), 0);
        ShowWindow(state.panel_hwnd, SW_SHOW);
        SetForegroundWindow(state.panel_hwnd);
    }
}

unsafe fn open_custom_color_dialog(owner: HWND) {
    if APP_STATE.is_null() {
        return;
    }
    let (cr, cg, cb) = (*APP_STATE).settings.rgb();
    let mut custom_colors = (*APP_STATE).custom_colors;
    let mut cc = CHOOSECOLORW {
        l_struct_size: size_of::<CHOOSECOLORW>() as DWORD,
        hwnd_owner: owner,
        h_instance: null_mut(),
        rgb_result: colorref(cr, cg, cb),
        lp_cust_colors: custom_colors.as_mut_ptr(),
        flags: CC_RGBINIT | CC_FULLOPEN,
        l_cust_data: 0,
        lpfn_hook: null_mut(),
        lp_template_name: null(),
    };
    SetForegroundWindow(owner);
    let picked = ChooseColorW(&mut cc) != 0;
    if !APP_STATE.is_null() {
        let st = &mut *APP_STATE;
        st.custom_colors = custom_colors;
        if picked {
            let c = cc.rgb_result;
            let nr = (c & 0xFF) as u8;
            let ng = ((c >> 8) & 0xFF) as u8;
            let nb = ((c >> 16) & 0xFF) as u8;
            st.settings.color = format!("#{:02x}{:02x}{:02x}", nr, ng, nb);
            st.settings.save();
            update_tray_icon(st);
        }
    }
}

fn swatch_rect(index: usize) -> RECT {
    let start_x = 24;
    let spacing = 46;
    let cx = start_x + (index as i32) * spacing + 16;
    let cy = 92;
    RECT {
        left: cx - 15,
        top: cy - 15,
        right: cx + 15,
        bottom: cy + 15,
    }
}

const CUSTOM_BTN_RECT: RECT = RECT {
    left: 20,
    top: 120,
    right: PANEL_W - 20,
    bottom: 152,
};
const ROW_TAIL_RECT: RECT = RECT {
    left: 20,
    top: 164,
    right: PANEL_W - 20,
    bottom: 194,
};
const ROW_DUST_RECT: RECT = RECT {
    left: 20,
    top: 196,
    right: PANEL_W - 20,
    bottom: 226,
};
const ROW_AUTO_RECT: RECT = RECT {
    left: 20,
    top: 228,
    right: PANEL_W - 20,
    bottom: 258,
};
const RESET_BTN_RECT: RECT = RECT {
    left: 20,
    top: 266,
    right: 154,
    bottom: 292,
};
const QUIT_BTN_RECT: RECT = RECT {
    left: 166,
    top: 266,
    right: PANEL_W - 20,
    bottom: 292,
};

fn pt_in_rect(r: RECT, x: i32, y: i32) -> bool {
    x >= r.left && x < r.right && y >= r.top && y < r.bottom
}

unsafe fn draw_rounded_box(hdc: HDC, r: RECT, radius: i32, fill: DWORD, border: DWORD) {
    let br = CreateSolidBrush(fill);
    let pen = CreatePen(PS_SOLID, 1, border);
    let old_br = SelectObject(hdc, br);
    let old_pen = SelectObject(hdc, pen);
    RoundRect(hdc, r.left, r.top, r.right, r.bottom, radius, radius);
    SelectObject(hdc, old_br);
    SelectObject(hdc, old_pen);
    DeleteObject(br);
    DeleteObject(pen);
}

unsafe fn draw_toggle_row(
    hdc: HDC,
    r: RECT,
    label: &str,
    on: bool,
    accent: DWORD,
    font: HGDIOBJ,
) {
    let mut tr = RECT {
        left: r.left + 2,
        top: r.top,
        right: r.right - 52,
        bottom: r.bottom,
    };
    SelectObject(hdc, font);
    SetTextColor(hdc, colorref(230, 232, 240));
    let w = wide(label);
    DrawTextW(hdc, w.as_ptr(), -1, &mut tr, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

    // Pill switch on the right
    let pill = RECT {
        left: r.right - 42,
        top: r.top + 5,
        right: r.right,
        bottom: r.bottom - 5,
    };
    let bg = if on { accent } else { colorref(58, 60, 72) };
    draw_rounded_box(hdc, pill, 20, bg, bg);

    let knob_x = if on { pill.right - 17 } else { pill.left + 3 };
    let knob_br = CreateSolidBrush(colorref(255, 255, 255));
    let null_pen = CreatePen(PS_SOLID, 1, colorref(255, 255, 255));
    let old_b = SelectObject(hdc, knob_br);
    let old_p = SelectObject(hdc, null_pen);
    Ellipse(hdc, knob_x, pill.top + 3, knob_x + 14, pill.bottom - 3);
    SelectObject(hdc, old_b);
    SelectObject(hdc, old_p);
    DeleteObject(knob_br);
    DeleteObject(null_pen);
}

unsafe fn paint_panel(hwnd: HWND, state: &AppState) {
    let mut ps: PAINTSTRUCT = zeroed();
    let hdc = BeginPaint(hwnd, &mut ps);

    // Dark sleek background
    let bg_rect = RECT {
        left: 0,
        top: 0,
        right: PANEL_W,
        bottom: PANEL_H,
    };
    let bg_br = CreateSolidBrush(colorref(24, 24, 31));
    FillRect(hdc, &bg_rect, bg_br);
    DeleteObject(bg_br);
    SetBkMode(hdc, TRANSPARENT_BK);

    let face = wide("Segoe UI");
    let title_font = CreateFontW(
        -18, 0, 0, 0, FW_BOLD, 0, 0, 0, DEFAULT_CHARSET, 0, 0, CLEARTYPE_QUALITY, 0, face.as_ptr(),
    );
    let label_font = CreateFontW(
        -11, 0, 0, 0, FW_SEMIBOLD, 0, 0, 0, DEFAULT_CHARSET, 0, 0, CLEARTYPE_QUALITY, 0, face.as_ptr(),
    );
    let body_font = CreateFontW(
        -13, 0, 0, 0, FW_NORMAL, 0, 0, 0, DEFAULT_CHARSET, 0, 0, CLEARTYPE_QUALITY, 0, face.as_ptr(),
    );

    let (ar, ag, ab) = state.settings.rgb();
    let accent = colorref(ar, ag, ab);

    // Title
    let old_font = SelectObject(hdc, title_font);
    SetTextColor(hdc, colorref(245, 246, 250));
    let mut title_rc = RECT {
        left: 20,
        top: 14,
        right: 190,
        bottom: 42,
    };
    let t_str = wide("Cursor Tail");
    DrawTextW(hdc, t_str.as_ptr(), -1, &mut title_rc, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

    // Active color pill preview + hex in header right
    let dot_br = CreateSolidBrush(accent);
    let dot_pen = CreatePen(PS_SOLID, 1, colorref(255, 255, 255));
    let ob = SelectObject(hdc, dot_br);
    let op = SelectObject(hdc, dot_pen);
    Ellipse(hdc, 214, 21, 228, 35);
    SelectObject(hdc, ob);
    SelectObject(hdc, op);
    DeleteObject(dot_br);
    DeleteObject(dot_pen);

    SelectObject(hdc, label_font);
    SetTextColor(hdc, colorref(170, 174, 188));
    let mut hex_rc = RECT {
        left: 232,
        top: 14,
        right: PANEL_W - 20,
        bottom: 42,
    };
    let hex_str = wide(&state.settings.color.to_uppercase());
    DrawTextW(hdc, hex_str.as_ptr(), -1, &mut hex_rc, DT_RIGHT | DT_VCENTER | DT_SINGLELINE);

    // Section label: COLOR
    let mut col_lbl = RECT {
        left: 20,
        top: 52,
        right: PANEL_W - 20,
        bottom: 70,
    };
    SetTextColor(hdc, colorref(138, 142, 158));
    let cl_str = wide("COLOR");
    DrawTextW(hdc, cl_str.as_ptr(), -1, &mut col_lbl, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

    // 6 Preset Swatches
    let mut matched_preset = false;
    for (i, &(_, hex)) in COLOR_PRESETS.iter().enumerate() {
        let rc = swatch_rect(i);
        let (pr, pg, pb) = settings::hex_to_rgb(hex);
        let is_active = state.settings.color.eq_ignore_ascii_case(hex);
        if is_active {
            matched_preset = true;
            let ring_pen = CreatePen(PS_SOLID, 2, colorref(255, 255, 255));
            let null_br = GetStockObject(NULL_BRUSH);
            let old_b = SelectObject(hdc, null_br);
            let old_p = SelectObject(hdc, ring_pen);
            Ellipse(hdc, rc.left - 3, rc.top - 3, rc.right + 3, rc.bottom + 3);
            SelectObject(hdc, old_b);
            SelectObject(hdc, old_p);
            DeleteObject(ring_pen);
        }
        let s_br = CreateSolidBrush(colorref(pr, pg, pb));
        let s_pen = CreatePen(PS_SOLID, 1, colorref(50, 52, 64));
        let old_b = SelectObject(hdc, s_br);
        let old_p = SelectObject(hdc, s_pen);
        Ellipse(hdc, rc.left, rc.top, rc.right, rc.bottom);
        SelectObject(hdc, old_b);
        SelectObject(hdc, old_p);
        DeleteObject(s_br);
        DeleteObject(s_pen);
    }

    // Custom Color Button
    let custom_border = if !matched_preset {
        accent
    } else {
        colorref(62, 64, 78)
    };
    draw_rounded_box(hdc, CUSTOM_BTN_RECT, 8, colorref(36, 37, 47), custom_border);
    SelectObject(hdc, body_font);
    SetTextColor(hdc, colorref(240, 242, 248));
    let mut cb_rc = CUSTOM_BTN_RECT;
    let cb_str = if !matched_preset {
        wide(&format!("Custom Color... ({})", state.settings.color))
    } else {
        wide("Custom Color...")
    };
    DrawTextW(hdc, cb_str.as_ptr(), -1, &mut cb_rc, DT_CENTER | DT_VCENTER | DT_SINGLELINE);

    // Toggles
    draw_toggle_row(hdc, ROW_TAIL_RECT, "Cursor Tail", !state.paused, accent, body_font);
    draw_toggle_row(hdc, ROW_DUST_RECT, "Trail Dust", state.settings.sparks, accent, body_font);
    draw_toggle_row(
        hdc,
        ROW_AUTO_RECT,
        "Start with Windows",
        state.settings.autostart,
        accent,
        body_font,
    );

    // Bottom buttons
    draw_rounded_box(hdc, RESET_BTN_RECT, 6, colorref(36, 37, 47), colorref(60, 62, 74));
    SetTextColor(hdc, colorref(205, 208, 220));
    let mut r_rc = RESET_BTN_RECT;
    let r_str = wide("Reset");
    DrawTextW(hdc, r_str.as_ptr(), -1, &mut r_rc, DT_CENTER | DT_VCENTER | DT_SINGLELINE);

    draw_rounded_box(hdc, QUIT_BTN_RECT, 6, colorref(52, 28, 32), colorref(110, 48, 56));
    SetTextColor(hdc, colorref(255, 165, 170));
    let mut q_rc = QUIT_BTN_RECT;
    let q_str = wide("Quit");
    DrawTextW(hdc, q_str.as_ptr(), -1, &mut q_rc, DT_CENTER | DT_VCENTER | DT_SINGLELINE);

    SelectObject(hdc, old_font);
    DeleteObject(title_font);
    DeleteObject(label_font);
    DeleteObject(body_font);
    EndPaint(hwnd, &ps);
}

unsafe extern "system" fn panel_wnd_proc(
    hwnd: HWND,
    msg: UINT,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    match msg {
        WM_PAINT => {
            if !APP_STATE.is_null() {
                paint_panel(hwnd, &*APP_STATE);
            }
            0
        }
        WM_LBUTTONUP => {
            if !APP_STATE.is_null() {
                let x = (l_param & 0xFFFF) as i16 as i32;
                let y = ((l_param >> 16) & 0xFFFF) as i16 as i32;

                // Check color preset swatches
                for (i, &(_, hex)) in COLOR_PRESETS.iter().enumerate() {
                    if pt_in_rect(swatch_rect(i), x, y) {
                        let st = &mut *APP_STATE;
                        st.settings.color = hex.to_string();
                        st.settings.save();
                        update_tray_icon(st);
                        return 0;
                    }
                }

                if pt_in_rect(CUSTOM_BTN_RECT, x, y) {
                    open_custom_color_dialog(hwnd);
                    return 0;
                }

                let st = &mut *APP_STATE;
                if pt_in_rect(ROW_TAIL_RECT, x, y) {
                    st.paused = !st.paused;
                    if st.paused {
                        st.renderer.clear_state();
                    }
                    repaint_panel(st);
                } else if pt_in_rect(ROW_DUST_RECT, x, y) {
                    st.settings.sparks = !st.settings.sparks;
                    st.settings.save();
                    repaint_panel(st);
                } else if pt_in_rect(ROW_AUTO_RECT, x, y) {
                    st.settings.autostart = !st.settings.autostart;
                    set_windows_autostart(st.settings.autostart);
                    st.settings.save();
                    repaint_panel(st);
                } else if pt_in_rect(RESET_BTN_RECT, x, y) {
                    st.settings = Settings::default();
                    set_windows_autostart(st.settings.autostart);
                    st.settings.save();
                    update_tray_icon(st);
                } else if pt_in_rect(QUIT_BTN_RECT, x, y) {
                    let overlay = st.overlay_hwnd;
                    DestroyWindow(overlay);
                }
            }
            0
        }
        WM_CLOSE => {
            // Hide instead of quitting so cursor tail keeps running in the background
            ShowWindow(hwnd, SW_HIDE);
            0
        }
        _ => DefWindowProcW(hwnd, msg, w_param, l_param),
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
    let mut matched_preset = false;
    for &(id, label, hex) in colors {
        let is_match = state.settings.color.eq_ignore_ascii_case(hex);
        if is_match {
            matched_preset = true;
        }
        let flag = if is_match {
            MF_STRING | MF_CHECKED
        } else {
            MF_STRING | MF_UNCHECKED
        };
        AppendMenuW(menu, flag, id, wide(label).as_ptr());
    }

    let custom_flag = if !matched_preset {
        MF_STRING | MF_CHECKED
    } else {
        MF_STRING | MF_UNCHECKED
    };
    let custom_label = if !matched_preset {
        format!("Custom Color... ({})", state.settings.color)
    } else {
        "Custom Color...".to_string()
    };
    AppendMenuW(menu, custom_flag, ID_COLOR_CUSTOM, wide(&custom_label).as_ptr());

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
                } else if event == WM_LBUTTONUP {
                    toggle_panel_window(state);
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
                        repaint_panel(state);
                    }
                    ID_TOGGLE_SPARKS => {
                        state.settings.sparks = !state.settings.sparks;
                        state.settings.save();
                        repaint_panel(state);
                    }
                    ID_TOGGLE_AUTOSTART => {
                        state.settings.autostart = !state.settings.autostart;
                        set_windows_autostart(state.settings.autostart);
                        state.settings.save();
                        repaint_panel(state);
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
                    ID_COLOR_CUSTOM => {
                        open_custom_color_dialog(hwnd);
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
                if !state.panel_hwnd.is_null() {
                    DestroyWindow(state.panel_hwnd);
                }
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

        // Create small settings window (hidden initially, opens on tray icon left-click)
        let panel_class = wide("CursorTailSettingsPanel");
        let panel_wc = WNDCLASSW {
            style: 0,
            lpfn_wnd_proc: Some(panel_wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance,
            h_icon: tray_icon,
            h_cursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbr_background: null_mut(),
            lpsz_menu_name: null(),
            lpsz_class_name: panel_class.as_ptr(),
        };
        RegisterClassW(&panel_wc);

        let panel_style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
        let mut adj = RECT {
            left: 0,
            top: 0,
            right: PANEL_W,
            bottom: PANEL_H,
        };
        AdjustWindowRectEx(&mut adj, panel_style, 0, 0);
        let win_w = adj.right - adj.left;
        let win_h = adj.bottom - adj.top;

        let mut work = RECT {
            left: 0,
            top: 0,
            right: 1280,
            bottom: 720,
        };
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut work as *mut _ as *mut c_void, 0);
        let panel_x = (work.right - win_w - 16).max(work.left);
        let panel_y = (work.bottom - win_h - 16).max(work.top);

        let panel_title = wide("Cursor Tail Animation");
        let panel_hwnd = CreateWindowExW(
            WS_EX_TOPMOST,
            panel_class.as_ptr(),
            panel_title.as_ptr(),
            panel_style,
            panel_x,
            panel_y,
            win_w,
            win_h,
            null_mut(),
            null_mut(),
            h_instance,
            null_mut(),
        );
        if !panel_hwnd.is_null() {
            SendMessageW(panel_hwnd, WM_SETICON, ICON_SMALL, tray_icon as LPARAM);
            SendMessageW(panel_hwnd, WM_SETICON, ICON_BIG, tray_icon as LPARAM);
        }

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
            overlay_hwnd: hwnd,
            panel_hwnd,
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
            custom_colors: [0x00FF_FFFF; 16],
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
