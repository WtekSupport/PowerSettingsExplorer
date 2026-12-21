mod win32;

use crate::backup;
use crate::i18n::{self, Lang};
use crate::power::catalog;
use crate::power::catalog_subgroups;
use crate::power::presets::{self, BuiltinPresetId, PresetDefinition};
use crate::power::scan::{scan_all, SettingRef, SubgroupNode};
use crate::power::visibility::{apply_mode, mode_from_attributes, VisibilityMode};
use crate::win::shell::open_power_options;
use crate::win::wide::to_wide;
use std::ffi::c_void;
use std::path::PathBuf;
use std::ptr;
use std::time::{SystemTime, UNIX_EPOCH};
use win32::*;

pub const ID_TREE: i32 = 1001;
pub const ID_TITLE: i32 = 1002;
pub const ID_DESC: i32 = 1003;
pub const ID_VIS_LABEL: i32 = 1004;
pub const ID_VIS_ON: i32 = 1005;
pub const ID_VIS_OFF: i32 = 1015;
pub const ID_VIS_AUTO: i32 = 1016;
pub const ID_LANG_LABEL: i32 = 1006;
pub const ID_LANG: i32 = 1007;
pub const ID_PRESET_LABEL: i32 = 1008;
pub const ID_PRESET: i32 = 1009;
pub const ID_PRESET_APPLY: i32 = 1010;
pub const ID_PRESET_SAVE: i32 = 1011;
pub const ID_PRESET_LOAD: i32 = 1012;
pub const ID_SEARCH: i32 = 1013;
pub const ID_SEARCH_CLEAR: i32 = 1014;
pub const ID_FILTER: i32 = 1017;
pub const ID_EXPAND_ALL: i32 = 1018;
pub const ID_COLLAPSE_ALL: i32 = 1019;
pub const ID_REFRESH: i32 = 1020;
pub const ID_OPEN_POWER: i32 = 1021;
pub const ID_META: i32 = 1022;
pub const ID_COPY_GUID: i32 = 1023;
pub const ID_STATUS_LEFT: i32 = 1024;
pub const ID_STATUS_RIGHT: i32 = 1025;

const CB_ERR: isize = -1;
const BN_CLICKED: u16 = 0;

const WM_TREE_SYNC: UINT = 0x8000 + 42;
const WM_LBUTTONDOWN: UINT = 0x0201;
const WM_KEYUP: UINT = 0x0101;
const WM_KEYDOWN: UINT = 0x0100;
const VK_UP: WPARAM = 0x26;
const VK_DOWN: WPARAM = 0x28;
const VK_LEFT: WPARAM = 0x25;
const VK_RIGHT: WPARAM = 0x27;
const VK_HOME: WPARAM = 0x24;
const VK_END: WPARAM = 0x23;
const VK_PRIOR: WPARAM = 0x21;
const VK_NEXT: WPARAM = 0x22;
const VK_ESCAPE: WPARAM = 0x1B;
const VK_F: WPARAM = 0x46;
const VK_F5: WPARAM = 0x74;
const VK_CONTROL: i32 = 0x11;

// Modern Windows 11-inspired light color palette (COLORREF = 0x00BBGGRR)
const CLR_BG: u32 = 0x00F8_F5_F3; // #F3F5F8
const CLR_TOOLBAR_BG: u32 = 0x00FF_FF_FF; // #FFFFFF
const CLR_CARD_BG: u32 = 0x00FF_FF_FF; // #FFFFFF
const CLR_STATUS_BG: u32 = 0x00F2_EE_EA; // #EAEEF2
const CLR_BORDER: u32 = 0x00E4_DF_D9; // #D9DFE4
const CLR_TEXT: u32 = 0x0028_23_1F; // #1F2328
const CLR_TEXT_MUTED: u32 = 0x0075_68_5C; // #5C6875
const CLR_TEXT_OFF: u32 = 0x008A_7F_75; // #757F8A
const CLR_ACCENT: u32 = 0x00C0_67_00; // #0067C0
const CLR_ACCENT_DARK: u32 = 0x009B_52_00; // #00529B
const CLR_ON: u32 = 0x0041_7C_10; // #107C41
const CLR_ON_BG: u32 = 0x00EC_F4_E6; // #E6F4EC
const CLR_OFF: u32 = 0x0018_23_B4; // #B42318
const CLR_OFF_BG: u32 = 0x00EC_EC_FD; // #FDECEC
const CLR_AUTO: u32 = 0x00C0_67_00; // #0067C0
const CLR_AUTO_BG: u32 = 0x00FC_F2_E8; // #E8F2FC
const CLR_BTN_BG: u32 = 0x00FF_FF_FF; // #FFFFFF
const CLR_BTN_PRESS: u32 = 0x00EE_EA_E6; // #E6EAEE
const CLR_BTN_DIS: u32 = 0x00F3_F1_EE; // #EEF1F3
const CLR_BTN_TEXT_DIS: u32 = 0x00AF_A5_9B; // #9BA5AF

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum FilterMode {
    All,
    On,
    Off,
    Auto,
    CatalogOnly,
}

impl FilterMode {
    fn from_combo_index(i: isize) -> Self {
        match i {
            1 => FilterMode::On,
            2 => FilterMode::Off,
            3 => FilterMode::Auto,
            4 => FilterMode::CatalogOnly,
            _ => FilterMode::All,
        }
    }

    fn combo_index(self) -> usize {
        match self {
            FilterMode::All => 0,
            FilterMode::On => 1,
            FilterMode::Off => 2,
            FilterMode::Auto => 3,
            FilterMode::CatalogOnly => 4,
        }
    }
}

fn is_tree_nav_key(wparam: WPARAM) -> bool {
    matches!(
        wparam,
        VK_UP | VK_DOWN | VK_LEFT | VK_RIGHT | VK_HOME | VK_END | VK_PRIOR | VK_NEXT
    )
}

fn scale(px: i32, dpi: i32) -> i32 {
    ((px as i64 * dpi as i64 + 48) / 96) as i32
}

struct AppState {
    hwnd: HWND,
    dpi: i32,
    // Toolbar
    preset_label: HWND,
    preset_combo: HWND,
    preset_apply: HWND,
    preset_save: HWND,
    preset_load: HWND,
    refresh_btn: HWND,
    open_power_btn: HWND,
    lang_label: HWND,
    lang_combo: HWND,
    // Left pane
    search_edit: HWND,
    search_clear: HWND,
    filter_combo: HWND,
    expand_btn: HWND,
    collapse_btn: HWND,
    tree: HWND,
    // Right pane
    title: HWND,
    meta: HWND,
    copy_guid_btn: HWND,
    vis_label: HWND,
    vis_on_btn: HWND,
    vis_off_btn: HWND,
    vis_auto_btn: HWND,
    desc: HWND,
    // Status bar
    status_left: HWND,
    status_right: HWND,
    // Data
    preset_entries: Vec<PresetListEntry>,
    lang: Lang,
    filter: FilterMode,
    search_query: String,
    nodes: Vec<SubgroupNode>,
    settings_flat: Vec<SettingRef>,
    tree_item_index: Vec<(isize, usize)>,
    tree_group_index: Vec<(isize, usize)>,
    tree_group_counts: Vec<(isize, usize)>,
    root_item: isize,
    selected_index: Option<usize>,
    selected_group: Option<usize>,
    suppress_lang_apply: bool,
    suppress_filter_apply: bool,
    suppress_search_event: bool,
    last_status: String,
    // Layout cached rects for custom painting
    toolbar_h: i32,
    status_h: i32,
    desc_card_rc: RECT,
    divider_y: i32,
    // GDI resources
    font_body: HFONT,
    font_bold: HFONT,
    font_title: HFONT,
    font_small: HFONT,
    br_bg: isize,
    br_toolbar: isize,
    br_status: isize,
    br_border: isize,
    br_card: isize,
}

#[derive(Clone)]
enum PresetListEntry {
    Builtin(BuiltinPresetId),
    User(PathBuf),
}

unsafe fn state_mut(hwnd: HWND) -> Option<&'static mut AppState> {
    let p = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState;
    if p.is_null() {
        None
    } else {
        Some(&mut *p)
    }
}

fn with_state<F, R>(hwnd: HWND, f: F) -> R
where
    F: FnOnce(&mut AppState) -> R,
{
    unsafe { f(state_mut(hwnd).expect("AppState")) }
}

fn msg_box(hwnd: HWND, text: &str, title: &str, flags: u32) -> i32 {
    let t = to_wide(text);
    let c = to_wide(title);
    unsafe { MessageBoxW(hwnd, t.as_ptr(), c.as_ptr(), flags) }
}

fn set_text(hwnd: HWND, text: &str) {
    let w = to_wide(text);
    unsafe { SetWindowTextW(hwnd, w.as_ptr()) };
}

fn get_window_text(hwnd: HWND) -> String {
    let len = unsafe { GetWindowTextLengthW(hwnd) };
    if len <= 0 {
        return String::new();
    }
    let mut buf = vec![0u16; (len + 1) as usize];
    let copied = unsafe { GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
    if copied <= 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buf[..copied as usize])
}

fn copy_to_clipboard(hwnd: HWND, text: &str) -> bool {
    let wide = to_wide(text);
    let bytes = wide.len() * 2;
    unsafe {
        if OpenClipboard(hwnd) == 0 {
            return false;
        }
        EmptyClipboard();
        let mem = GlobalAlloc(GMEM_MOVEABLE, bytes);
        if mem == 0 {
            CloseClipboard();
            return false;
        }
        let ptr = GlobalLock(mem) as *mut u16;
        if ptr.is_null() {
            CloseClipboard();
            return false;
        }
        ptr::copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
        GlobalUnlock(mem);
        SetClipboardData(CF_UNICODETEXT, mem);
        CloseClipboard();
    }
    true
}

fn rtf_escape(s: &str, out: &mut String) {
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '{' => out.push_str("\\{"),
            '}' => out.push_str("\\}"),
            '\r' => {}
            '\n' => out.push_str("\\line "),
            c if (c as u32) < 128 => out.push(c),
            c => {
                let mut buf = [0u16; 2];
                for unit in c.encode_utf16(&mut buf) {
                    let signed = *unit as i16;
                    out.push_str(&format!("\\u{signed}?"));
                }
            }
        }
    }
}

fn build_desc_rtf(text: &str, lang: Lang) -> Vec<u8> {
    // Colors: cf1 = body (#1F2328), cf2 = accent blue (#0067C0), cf3 = hairline border (#D9DFE4), cf4 = muted (#5C6875)
    let mut rtf = String::from(
        "{\\rtf1\\ansi\\deff0\
         {\\fonttbl{\\f0\\fswiss Segoe UI;}}\
         {\\colortbl;\\red31\\green35\\blue40;\\red0\\green103\\blue192;\\red217\\green223\\blue228;\\red92\\green104\\blue117;}\
         \\viewkind4\\uc1\\f0\\fs19\\cf1 ",
    );

    let normalized = text.replace("\r\n", "\n");
    let mut first_section = true;

    for raw_line in normalized.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if i18n::is_section_header(lang, trimmed) {
            let sb = if first_section { 20 } else { 220 };
            first_section = false;
            rtf.push_str(&format!(
                "\\pard\\sb{sb}\\sa90\\brdrb\\brdrs\\brdrw10\\brsp45\\brdrcf3\\cf2\\b\\fs20 "
            ));
            rtf_escape(trimmed, &mut rtf);
            rtf.push_str("\\b0\\fs19\\cf1\\par\n");
        } else if trimmed.starts_with('•') || trimmed.starts_with("- ") {
            let content = trimmed
                .strip_prefix('•')
                .map(str::trim)
                .or_else(|| trimmed.strip_prefix("- ").map(str::trim))
                .unwrap_or(trimmed);
            rtf.push_str("\\pard\\li260\\fi-160\\sa60\\sl255\\slmult1\\cf2\\bullet\\cf1\\tab ");
            rtf_escape(content, &mut rtf);
            rtf.push_str("\\par\n");
        } else {
            rtf.push_str("\\pard\\sa90\\sl265\\slmult1\\cf1 ");
            rtf_escape(trimmed, &mut rtf);
            rtf.push_str("\\par\n");
        }
    }

    rtf.push('}');
    rtf.into_bytes()
}

struct RtfStreamState<'a> {
    data: &'a [u8],
    pos: usize,
}

unsafe extern "system" fn rtf_stream_cb(
    cookie: usize,
    buf: *mut u8,
    cb: i32,
    pcb: *mut i32,
) -> u32 {
    let st = &mut *(cookie as *mut RtfStreamState<'_>);
    let remaining = st.data.len().saturating_sub(st.pos);
    let to_copy = remaining.min(cb.max(0) as usize);
    if to_copy > 0 {
        ptr::copy_nonoverlapping(st.data.as_ptr().add(st.pos), buf, to_copy);
        st.pos += to_copy;
    }
    if !pcb.is_null() {
        *pcb = to_copy as i32;
    }
    0
}

fn set_desc_text(hwnd: HWND, text: &str, lang: Lang) {
    let data = build_desc_rtf(text, lang);
    let mut stream_state = RtfStreamState { data: &data, pos: 0 };
    let mut es = EDITSTREAM {
        dwCookie: &mut stream_state as *mut _ as usize,
        dwError: 0,
        pfnCallback: Some(rtf_stream_cb),
    };
    unsafe {
        SendMessageW(hwnd, EM_STREAMIN, SF_RTF, &mut es as *mut _ as LPARAM);
        if es.dwError != 0 {
            let fallback = text.replace("\r\n", "\n").replace('\n', "\r\n");
            set_text(hwnd, &fallback);
        }
        let mut caret = CHARRANGE { cpMin: 0, cpMax: 0 };
        SendMessageW(hwnd, EM_EXSETSEL, 0, &mut caret as *mut _ as LPARAM);
    }
}

fn set_desc_padding(hwnd: HWND, dpi: i32) {
    let mut rc = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    unsafe {
        GetClientRect(hwnd, &mut rc);
        let pad_x = scale(14, dpi);
        let pad_y = scale(10, dpi);
        rc.left += pad_x;
        rc.right = (rc.right - pad_x).max(rc.left + 10);
        rc.top += pad_y;
        rc.bottom = (rc.bottom - pad_y).max(rc.top + 10);
        SendMessageW(hwnd, EM_SETRECT, 0, &rc as *const _ as LPARAM);
    }
}

fn setting_label(s: &SettingRef, lang: Lang) -> String {
    catalog::lookup(&s.setting_str)
        .map(|e| e.title(lang).to_string())
        .unwrap_or_else(|| s.system_name.clone())
}

fn subgroup_label(n: &SubgroupNode, lang: Lang) -> String {
    catalog_subgroups::lookup(&n.guid_str)
        .map(|e| e.title(lang).to_string())
        .unwrap_or_else(|| {
            if !n.system_name.is_empty() {
                n.system_name.clone()
            } else {
                catalog_subgroups::title_or_fallback(&n.guid_str, lang)
            }
        })
}

fn create_control(
    class: &str,
    text: &str,
    style: u32,
    ex_style: u32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    parent: HWND,
    id: i32,
    instance: HINSTANCE,
) -> HWND {
    let cls = to_wide(class);
    let tit = to_wide(text);
    unsafe {
        CreateWindowExW(
            ex_style,
            cls.as_ptr(),
            tit.as_ptr(),
            style | WS_CHILD | WS_VISIBLE,
            x,
            y,
            w,
            h,
            parent,
            id as HMENU,
            instance,
            ptr::null_mut(),
        )
    }
}

fn create_ui_font(px: i32, weight: i32) -> HFONT {
    unsafe {
        CreateFontW(
            -px,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            0,
            0,
            CLEARTYPE_QUALITY,
            0,
            to_wide("Segoe UI").as_ptr(),
        )
    }
}

fn apply_fonts(state: &AppState) {
    let body_controls = [
        state.preset_label,
        state.preset_combo,
        state.preset_apply,
        state.preset_save,
        state.preset_load,
        state.refresh_btn,
        state.open_power_btn,
        state.lang_label,
        state.lang_combo,
        state.search_edit,
        state.search_clear,
        state.filter_combo,
        state.expand_btn,
        state.collapse_btn,
        state.tree,
        state.vis_label,
        state.vis_on_btn,
        state.vis_off_btn,
        state.vis_auto_btn,
        state.desc,
    ];
    for h in body_controls {
        unsafe { SendMessageW(h, WM_SETFONT, state.font_body as WPARAM, 1) };
    }
    unsafe {
        SendMessageW(state.title, WM_SETFONT, state.font_title as WPARAM, 1);
        SendMessageW(state.meta, WM_SETFONT, state.font_small as WPARAM, 1);
        SendMessageW(
            state.copy_guid_btn,
            WM_SETFONT,
            state.font_small as WPARAM,
            1,
        );
        SendMessageW(state.status_left, WM_SETFONT, state.font_small as WPARAM, 1);
        SendMessageW(
            state.status_right,
            WM_SETFONT,
            state.font_small as WPARAM,
            1,
        );
    }
}

fn combo_add_item(combo: HWND, text: &str) {
    let w = to_wide(text);
    unsafe { SendMessageW(combo, CB_ADDSTRING, 0, w.as_ptr() as LPARAM) };
}

fn refill_lang_combo(state: &mut AppState) {
    state.suppress_lang_apply = true;
    unsafe { SendMessageW(state.lang_combo, CB_RESETCONTENT, 0, 0) };
    combo_add_item(state.lang_combo, "Русский");
    combo_add_item(state.lang_combo, "English");
    unsafe { SendMessageW(state.lang_combo, CB_SETCURSEL, state.lang.combo_index(), 0) };
    state.suppress_lang_apply = false;
}

fn refill_filter_combo(state: &mut AppState) {
    let t = i18n::ui(state.lang);
    state.suppress_filter_apply = true;
    unsafe { SendMessageW(state.filter_combo, CB_RESETCONTENT, 0, 0) };
    combo_add_item(state.filter_combo, t.filter_all);
    combo_add_item(state.filter_combo, t.filter_on);
    combo_add_item(state.filter_combo, t.filter_off);
    combo_add_item(state.filter_combo, t.filter_auto);
    combo_add_item(state.filter_combo, t.filter_catalog);
    unsafe { SendMessageW(state.filter_combo, CB_SETCURSEL, state.filter.combo_index(), 0) };
    state.suppress_filter_apply = false;
}

fn refill_preset_combo(state: &mut AppState) {
    let prev = unsafe { SendMessageW(state.preset_combo, CB_GETCURSEL, 0, 0) };
    state.preset_entries.clear();
    unsafe { SendMessageW(state.preset_combo, CB_RESETCONTENT, 0, 0) };
    for id in BuiltinPresetId::ALL {
        state.preset_entries.push(PresetListEntry::Builtin(id));
        combo_add_item(state.preset_combo, id.display_name(state.lang));
    }
    for path in presets::list_user_presets() {
        let label = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("preset")
            .to_string();
        state.preset_entries.push(PresetListEntry::User(path));
        combo_add_item(state.preset_combo, &label);
    }
    let sel = if prev != CB_ERR && (prev as usize) < state.preset_entries.len() {
        prev
    } else if !state.preset_entries.is_empty() {
        0
    } else {
        CB_ERR
    };
    if sel != CB_ERR {
        unsafe { SendMessageW(state.preset_combo, CB_SETCURSEL, sel as WPARAM, 0) };
    }
}

fn chrome_window_title(lang: Lang) -> String {
    format!(
        "{} v{}",
        i18n::ui(lang).window_title,
        env!("CARGO_PKG_VERSION")
    )
}

fn update_search_cue(state: &AppState) {
    let cue = to_wide(i18n::ui(state.lang).search_placeholder);
    unsafe { SendMessageW(state.search_edit, EM_SETCUEBANNER, 1, cue.as_ptr() as LPARAM) };
}

fn apply_language_chrome(state: &mut AppState) {
    let t = i18n::ui(state.lang);
    set_text(state.hwnd, &chrome_window_title(state.lang));
    set_text(state.vis_label, t.vis_label);
    set_text(state.vis_on_btn, t.vis_on);
    set_text(state.vis_off_btn, t.vis_off);
    set_text(state.vis_auto_btn, t.vis_auto);
    set_text(state.lang_label, t.lang_label);
    set_text(state.preset_label, t.preset_label);
    set_text(state.preset_apply, t.preset_apply);
    set_text(state.preset_save, t.preset_save);
    set_text(state.preset_load, t.preset_load);
    set_text(state.search_clear, t.search_clear);
    set_text(state.expand_btn, t.expand_all);
    set_text(state.collapse_btn, t.collapse_all);
    set_text(state.refresh_btn, t.refresh_btn);
    set_text(state.open_power_btn, t.open_power_btn);
    set_text(state.copy_guid_btn, t.copy_guid_btn);
    update_search_cue(state);
    refill_filter_combo(state);
    refill_lang_combo(state);
    refill_preset_combo(state);
    update_status_bar(state);
}

fn count_totals(nodes: &[SubgroupNode]) -> (usize, usize, usize, usize, usize) {
    let mut groups = 0usize;
    let mut total = 0usize;
    let mut on = 0usize;
    let mut off = 0usize;
    let mut auto = 0usize;
    for n in nodes {
        if n.settings.is_empty() {
            continue;
        }
        groups += 1;
        for s in &n.settings {
            total += 1;
            match mode_from_attributes(s.attributes) {
                VisibilityMode::On => on += 1,
                VisibilityMode::Off => off += 1,
                VisibilityMode::Auto => auto += 1,
            }
        }
    }
    (groups, total, on, off, auto)
}

fn update_status_bar(state: &AppState) {
    let t = i18n::ui(state.lang);
    let (groups, total, on, off, auto) = count_totals(&state.nodes);
    let filtered_active = !state.search_query.trim().is_empty() || state.filter != FilterMode::All;
    let left_text = if filtered_active {
        let shown = state.settings_flat.len();
        format!(
            "{}  |  {}",
            t.status_filtered
                .replace("{shown}", &shown.to_string())
                .replace("{total}", &total.to_string()),
            t.status_summary
                .replace("{groups}", &groups.to_string())
                .replace("{settings}", &total.to_string())
                .replace("{on}", &on.to_string())
                .replace("{off}", &off.to_string())
                .replace("{auto}", &auto.to_string())
        )
    } else {
        t.status_summary
            .replace("{groups}", &groups.to_string())
            .replace("{settings}", &total.to_string())
            .replace("{on}", &on.to_string())
            .replace("{off}", &off.to_string())
            .replace("{auto}", &auto.to_string())
    };
    set_text(state.status_left, &left_text);
    set_text(state.status_right, &state.last_status);
}

fn set_status(state: &mut AppState, msg: String) {
    state.last_status = msg;
    update_status_bar(state);
}

fn invalidate_vis_buttons(state: &AppState) {
    for h in [
        state.vis_on_btn,
        state.vis_off_btn,
        state.vis_auto_btn,
        state.copy_guid_btn,
    ] {
        unsafe { InvalidateRect(h, ptr::null(), FALSE) };
    }
}

fn set_vis_controls_enabled(state: &AppState, enabled: bool) {
    let flag = if enabled { TRUE } else { FALSE };
    unsafe {
        EnableWindow(state.vis_label, flag);
        EnableWindow(state.vis_on_btn, flag);
        EnableWindow(state.vis_off_btn, flag);
        EnableWindow(state.vis_auto_btn, flag);
        EnableWindow(state.copy_guid_btn, flag);
    }
    invalidate_vis_buttons(state);
}

fn setting_matches_filter(s: &SettingRef, query_lower: &str, filter: FilterMode, lang: Lang) -> bool {
    let mode = mode_from_attributes(s.attributes);
    let pass_filter = match filter {
        FilterMode::All => true,
        FilterMode::On => mode == VisibilityMode::On,
        FilterMode::Off => mode == VisibilityMode::Off,
        FilterMode::Auto => mode == VisibilityMode::Auto,
        FilterMode::CatalogOnly => catalog::lookup(&s.setting_str).is_some(),
    };
    if !pass_filter {
        return false;
    }
    if query_lower.is_empty() {
        return true;
    }
    let label = setting_label(s, lang).to_lowercase();
    if label.contains(query_lower) {
        return true;
    }
    if s.system_name.to_lowercase().contains(query_lower) {
        return true;
    }
    if s.setting_str.to_lowercase().contains(query_lower) {
        return true;
    }
    if s.subgroup_str.to_lowercase().contains(query_lower) {
        return true;
    }
    false
}

fn rebuild_tree(state: &mut AppState) {
    unsafe { SendMessageW(state.tree, TVM_DELETEITEM, 0, TVI_ROOT) };
    state.settings_flat.clear();
    state.tree_item_index.clear();
    state.tree_group_index.clear();
    state.tree_group_counts.clear();
    state.root_item = 0;

    let lang = state.lang;
    let query_lower = state.search_query.trim().to_lowercase();
    let is_filtering = !query_lower.is_empty() || state.filter != FilterMode::All;

    let root_name = i18n::ui(lang).root_label.to_string();
    let root_label = to_wide(&root_name);
    let root_item = TVITEMW {
        mask: TVIF_TEXT | TVIF_CHILDREN,
        pszText: root_label.as_ptr() as *mut u16,
        cchTextMax: -1,
        cChildren: 1,
        ..unsafe { std::mem::zeroed() }
    };
    let mut ins = TVINSERTSTRUCTW {
        hParent: TVI_ROOT,
        hInsertAfter: TVI_LAST,
        item: root_item,
    };
    let root = unsafe { SendMessageW(state.tree, TVM_INSERTITEMW, 0, &mut ins as *mut _ as LPARAM) };
    state.root_item = root;

    for (node_idx, node) in state.nodes.iter().enumerate() {
        if node.settings.is_empty() {
            continue;
        }
        let sg_title_base = subgroup_label(node, lang);
        let sg_matches_query =
            !query_lower.is_empty() && sg_title_base.to_lowercase().contains(&query_lower);

        let matched: Vec<&SettingRef> = node
            .settings
            .iter()
            .filter(|s| {
                if sg_matches_query {
                    setting_matches_filter(s, "", state.filter, lang)
                } else {
                    setting_matches_filter(s, &query_lower, state.filter, lang)
                }
            })
            .collect();

        if matched.is_empty() {
            continue;
        }

        let sg_title = sg_title_base;
        let matched_count = matched.len();
        let mut sg_w = to_wide(&sg_title);
        let sg_item = TVITEMW {
            mask: TVIF_TEXT | TVIF_CHILDREN | TVIF_PARAM,
            pszText: sg_w.as_mut_ptr(),
            cchTextMax: -1,
            cChildren: 1,
            lParam: -((node_idx + 1) as isize),
            ..unsafe { std::mem::zeroed() }
        };
        let mut sg_ins = TVINSERTSTRUCTW {
            hParent: root,
            hInsertAfter: TVI_LAST,
            item: sg_item,
        };
        let sg_h =
            unsafe { SendMessageW(state.tree, TVM_INSERTITEMW, 0, &mut sg_ins as *mut _ as LPARAM) };
        if sg_h != 0 {
            state.tree_group_index.push((sg_h, node_idx));
            state.tree_group_counts.push((sg_h, matched_count));
        }

        for s in matched {
            let idx = state.settings_flat.len();
            state.settings_flat.push(s.clone());
            let leaf_title = setting_label(s, lang);
            let mut leaf_w = to_wide(&leaf_title);
            let leaf = TVITEMW {
                mask: TVIF_TEXT | TVIF_PARAM,
                pszText: leaf_w.as_mut_ptr(),
                cchTextMax: -1,
                lParam: (idx + 1) as isize,
                ..unsafe { std::mem::zeroed() }
            };
            let mut leaf_ins = TVINSERTSTRUCTW {
                hParent: sg_h,
                hInsertAfter: TVI_LAST,
                item: leaf,
            };
            let h_leaf = unsafe {
                SendMessageW(state.tree, TVM_INSERTITEMW, 0, &mut leaf_ins as *mut _ as LPARAM)
            };
            if h_leaf != 0 {
                state.tree_item_index.push((h_leaf, idx));
            }
        }

        if is_filtering {
            tree_expand_item(state.tree, sg_h);
        }
    }

    tree_expand_item(state.tree, state.root_item);
    update_status_bar(state);
}

fn expand_all_groups(state: &AppState) {
    tree_expand_item(state.tree, state.root_item);
    for (h, _) in &state.tree_group_index {
        tree_expand_item(state.tree, *h);
    }
}

fn collapse_all_groups(state: &AppState) {
    for (h, _) in &state.tree_group_index {
        unsafe { SendMessageW(state.tree, TVM_EXPAND, TVE_COLLAPSE, *h) };
    }
    tree_expand_item(state.tree, state.root_item);
}

fn refresh_from_registry(state: &mut AppState, preserve_ui: bool) {
    let t = i18n::ui(state.lang);
    let snap = if preserve_ui {
        Some(capture_tree_ui(state))
    } else {
        None
    };
    match scan_all() {
        Ok(nodes) => {
            state.nodes = nodes;
            rebuild_tree(state);
            if let Some(s) = snap {
                restore_tree_ui(state, &s);
            } else {
                state.selected_index = None;
                state.selected_group = None;
                select_root(state);
                tree_select_item(state.tree, state.root_item);
            }
            if preserve_ui {
                set_status(state, t.status_refreshed.to_string());
            }
        }
        Err(e) => {
            msg_box(
                state.hwnd,
                &t.registry_read_fail.replace("{code}", &e.to_string()),
                t.error_title,
                MB_OK | MB_ICONWARNING,
            );
        }
    }
}

fn resync_setting(state: &mut AppState, index: usize) {
    let key = (
        state.settings_flat[index].setting_str.clone(),
        state.settings_flat[index].subgroup_str.clone(),
    );
    if let Ok(nodes) = scan_all() {
        state.nodes = nodes;
        if let Some(fresh) = state
            .nodes
            .iter()
            .flat_map(|n| n.settings.iter())
            .find(|x| x.setting_str == key.0 && x.subgroup_str == key.1)
        {
            state.settings_flat[index] = fresh.clone();
        }
    }
}

fn format_setting_meta(state: &AppState, s: &SettingRef) -> String {
    let t = i18n::ui(state.lang);
    let sg_name = state
        .nodes
        .iter()
        .find(|n| n.guid_str.eq_ignore_ascii_case(&s.subgroup_str))
        .map(|n| subgroup_label(n, state.lang))
        .unwrap_or_else(|| s.subgroup_str.clone());
    let attrs_str = match s.attributes {
        Some(a) => format!("0x{a:08X} ({a})"),
        None => t.meta_attrs_default.to_string(),
    };
    format!(
        "{}: {}  •  {}: {}  •  {}: {}",
        t.meta_group, sg_name, t.meta_guid, s.setting_str, t.meta_attrs, attrs_str
    )
}

fn select_setting(state: &mut AppState, index: usize) {
    state.selected_index = Some(index);
    state.selected_group = None;
    let s = state.settings_flat[index].clone();
    let cat = catalog::lookup(&s.setting_str);
    let title = setting_label(&s, state.lang);
    let meta = format_setting_meta(state, &s);
    let t = i18n::ui(state.lang);
    let body = cat
        .map(|c| c.body(state.lang))
        .unwrap_or(t.no_catalog_body);
    set_text(state.title, &title);
    set_text(state.meta, &meta);
    set_desc_text(state.desc, body, state.lang);
    set_vis_controls_enabled(state, true);
}

fn select_root(state: &mut AppState) {
    state.selected_index = None;
    state.selected_group = None;
    let (groups, settings, _, _, _) = count_totals(&state.nodes);
    let t = i18n::ui(state.lang);
    set_text(state.title, t.root_label);
    let filtered = !state.search_query.trim().is_empty() || state.filter != FilterMode::All;
    if filtered && state.settings_flat.is_empty() {
        set_text(state.meta, "");
        set_desc_text(state.desc, t.no_matches, state.lang);
    } else {
        set_text(
            state.meta,
            &t.meta_overview
                .replace("{groups}", &groups.to_string())
                .replace("{settings}", &settings.to_string()),
        );
        set_desc_text(
            state.desc,
            &t.root_body
                .replace("{groups}", &groups.to_string())
                .replace("{settings}", &settings.to_string()),
            state.lang,
        );
    }
    set_vis_controls_enabled(state, false);
}

fn select_subgroup(state: &mut AppState, node_idx: usize) {
    state.selected_index = None;
    state.selected_group = Some(node_idx);
    let Some(node) = state.nodes.get(node_idx) else {
        return;
    };
    let title = subgroup_label(node, state.lang);
    let t = i18n::ui(state.lang);
    let hint = catalog_subgroups::lookup(&node.guid_str)
        .map(|e| e.hint(state.lang))
        .unwrap_or(t.group_fallback_hint);
    let count = node.settings.len();
    set_text(state.title, &title);
    set_text(
        state.meta,
        &format!("{}: {}", t.meta_guid, node.guid_str),
    );
    set_desc_text(
        state.desc,
        &t.group_body_fmt
            .replace("{hint}", hint)
            .replace("{count}", &count.to_string()),
        state.lang,
    );
    set_vis_controls_enabled(state, false);
}

#[derive(Clone)]
enum TreeSelectionKey {
    Root,
    Group(String),
    Setting { subgroup: String, setting: String },
}

struct TreeUiSnapshot {
    root_expanded: bool,
    expanded_groups: Vec<String>,
    selection: TreeSelectionKey,
}

fn tree_item_is_expanded(tree: HWND, h_item: isize) -> bool {
    if h_item == 0 {
        return false;
    }
    let mut item = TVITEMW {
        mask: TVIF_STATE,
        hItem: h_item,
        stateMask: TVIS_EXPANDED,
        ..unsafe { std::mem::zeroed() }
    };
    let ok = unsafe { SendMessageW(tree, TVM_GETITEMW, 0, &mut item as *mut _ as LPARAM) };
    ok != 0 && (item.state & TVIS_EXPANDED) != 0
}

fn tree_expand_item(tree: HWND, h_item: isize) {
    if h_item == 0 {
        return;
    }
    unsafe { SendMessageW(tree, TVM_EXPAND, TVE_EXPAND, h_item) };
}

fn tree_select_item(tree: HWND, h_item: isize) {
    if h_item == 0 {
        return;
    }
    unsafe {
        SendMessageW(tree, TVM_SELECTITEM, TVGN_CARET as WPARAM, h_item);
        SendMessageW(tree, TVM_ENSUREVISIBLE, 0, h_item);
    }
}

fn capture_tree_ui(state: &AppState) -> TreeUiSnapshot {
    let root_expanded =
        state.root_item != 0 && tree_item_is_expanded(state.tree, state.root_item);
    let mut expanded_groups = Vec::new();
    for (h, idx) in &state.tree_group_index {
        if tree_item_is_expanded(state.tree, *h) {
            if let Some(n) = state.nodes.get(*idx) {
                expanded_groups.push(n.guid_str.clone());
            }
        }
    }
    let selection = if let Some(i) = state.selected_index {
        if let Some(s) = state.settings_flat.get(i) {
            TreeSelectionKey::Setting {
                subgroup: s.subgroup_str.clone(),
                setting: s.setting_str.clone(),
            }
        } else {
            TreeSelectionKey::Root
        }
    } else if let Some(g) = state.selected_group {
        if let Some(n) = state.nodes.get(g) {
            TreeSelectionKey::Group(n.guid_str.clone())
        } else {
            TreeSelectionKey::Root
        }
    } else {
        TreeSelectionKey::Root
    };
    TreeUiSnapshot {
        root_expanded,
        expanded_groups,
        selection,
    }
}

fn restore_tree_ui(state: &mut AppState, snap: &TreeUiSnapshot) {
    if snap.root_expanded {
        tree_expand_item(state.tree, state.root_item);
    }
    for guid in &snap.expanded_groups {
        if let Some((h, _)) = state
            .tree_group_index
            .iter()
            .find(|(_, idx)| state.nodes.get(*idx).map(|n| &n.guid_str) == Some(guid))
        {
            tree_expand_item(state.tree, *h);
        }
    }
    match &snap.selection {
        TreeSelectionKey::Root => {
            select_root(state);
            tree_select_item(state.tree, state.root_item);
        }
        TreeSelectionKey::Group(guid) => {
            if let Some((h, node_idx)) = state
                .tree_group_index
                .iter()
                .find(|(_, idx)| state.nodes.get(*idx).map(|n| &n.guid_str) == Some(guid))
                .map(|(h, i)| (*h, *i))
            {
                tree_expand_item(state.tree, state.root_item);
                select_subgroup(state, node_idx);
                tree_select_item(state.tree, h);
            } else {
                select_root(state);
                tree_select_item(state.tree, state.root_item);
            }
        }
        TreeSelectionKey::Setting { subgroup, setting } => {
            if let Some((h_leaf, idx)) = state.tree_item_index.iter().find_map(|(h, i)| {
                let s = state.settings_flat.get(*i)?;
                if &s.subgroup_str == subgroup && &s.setting_str == setting {
                    Some((*h, *i))
                } else {
                    None
                }
            }) {
                tree_expand_item(state.tree, state.root_item);
                if let Some((h_g, _)) = state.tree_group_index.iter().find(|(_, ni)| {
                    state
                        .nodes
                        .get(*ni)
                        .map(|n| &n.guid_str == subgroup)
                        .unwrap_or(false)
                }) {
                    tree_expand_item(state.tree, *h_g);
                }
                select_setting(state, idx);
                tree_select_item(state.tree, h_leaf);
            } else {
                select_root(state);
                tree_select_item(state.tree, state.root_item);
            }
        }
    }
}

fn apply_search_or_filter(state: &mut AppState) {
    let snap = capture_tree_ui(state);
    rebuild_tree(state);
    let filtered = !state.search_query.trim().is_empty() || state.filter != FilterMode::All;
    if filtered {
        // Keep selection if still present, otherwise select root to show summary/no_matches
        match &snap.selection {
            TreeSelectionKey::Setting { subgroup, setting } => {
                if let Some((h_leaf, idx)) = state.tree_item_index.iter().find_map(|(h, i)| {
                    let s = state.settings_flat.get(*i)?;
                    if &s.subgroup_str == subgroup && &s.setting_str == setting {
                        Some((*h, *i))
                    } else {
                        None
                    }
                }) {
                    select_setting(state, idx);
                    tree_select_item(state.tree, h_leaf);
                } else if let Some(&(h_first, idx_first)) = state.tree_item_index.first() {
                    select_setting(state, idx_first);
                    tree_select_item(state.tree, h_first);
                } else {
                    select_root(state);
                    tree_select_item(state.tree, state.root_item);
                }
            }
            _ => {
                if state.settings_flat.is_empty() {
                    select_root(state);
                    tree_select_item(state.tree, state.root_item);
                } else {
                    select_root(state);
                }
            }
        }
    } else {
        restore_tree_ui(state, &snap);
    }
}

fn apply_language(state: &mut AppState, lang: Lang) {
    if state.lang == lang {
        return;
    }
    let snap = capture_tree_ui(state);
    state.lang = lang;
    i18n::save_lang(lang);
    apply_language_chrome(state);
    rebuild_tree(state);
    restore_tree_ui(state, &snap);
}

fn apply_vis_mode(state: &mut AppState, mode: VisibilityMode) {
    let Some(idx) = state.selected_index else {
        return;
    };
    let s = state.settings_flat[idx].clone();
    let prev = mode_from_attributes(s.attributes);
    if mode == prev {
        return;
    }
    if let Err(e) = apply_mode(&s.subgroup, &s.setting, &s.registry_path, mode) {
        let t = i18n::ui(state.lang);
        msg_box(
            state.hwnd,
            &t.registry_write_fail.replace("{code}", &e.to_string()),
            t.error_title,
            MB_OK | MB_ICONWARNING,
        );
        invalidate_vis_buttons(state);
        return;
    }
    resync_setting(state, idx);
    let fresh = state.settings_flat[idx].clone();
    let meta = format_setting_meta(state, &fresh);
    set_text(state.meta, &meta);
    invalidate_vis_buttons(state);
    unsafe { InvalidateRect(state.tree, ptr::null(), FALSE) };

    let t = i18n::ui(state.lang);
    let mode_label = match mode {
        VisibilityMode::On => t.vis_on,
        VisibilityMode::Off => t.vis_off,
        VisibilityMode::Auto => t.vis_auto,
    };
    let msg = t
        .status_changed
        .replace("{name}", &setting_label(&fresh, state.lang))
        .replace("{mode}", mode_label);
    set_status(state, msg);
}

fn preset_definition_for_entry(entry: &PresetListEntry) -> Option<PresetDefinition> {
    match entry {
        PresetListEntry::Builtin(id) => Some(PresetDefinition::builtin(*id)),
        PresetListEntry::User(path) => presets::load_preset_file(path).ok(),
    }
}

fn selected_preset_definition(state: &AppState) -> Option<PresetDefinition> {
    let sel = unsafe { SendMessageW(state.preset_combo, CB_GETCURSEL, 0, 0) };
    if sel == CB_ERR {
        return None;
    }
    let entry = state.preset_entries.get(sel as usize)?;
    preset_definition_for_entry(entry)
}

fn preset_file_filter() -> Vec<u16> {
    "Preset (*.preset)\0*.preset\0"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect()
}

fn pick_save_preset_path(hwnd: HWND, title: &str, default_name: &str) -> Option<PathBuf> {
    let mut file_buf = vec![0u16; 512];
    for (i, c) in default_name.encode_utf16().enumerate() {
        if i + 1 >= file_buf.len() {
            break;
        }
        file_buf[i] = c;
    }
    let filter = preset_file_filter();
    let title_w = to_wide(title);
    let def_ext = to_wide("preset");
    let mut ofn: OPENFILENAMEW = unsafe { std::mem::zeroed() };
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
    ofn.hwndOwner = hwnd;
    ofn.lpstrFilter = filter.as_ptr();
    ofn.lpstrFile = file_buf.as_mut_ptr();
    ofn.nMaxFile = file_buf.len() as u32;
    ofn.lpstrTitle = title_w.as_ptr();
    ofn.lpstrDefExt = def_ext.as_ptr();
    ofn.Flags = OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_EXPLORER | OFN_HIDEREADONLY;
    if unsafe { GetSaveFileNameW(&mut ofn) } == FALSE {
        return None;
    }
    let len = file_buf.iter().position(|&c| c == 0).unwrap_or(0);
    Some(PathBuf::from(String::from_utf16_lossy(&file_buf[..len])))
}

fn pick_open_preset_path(hwnd: HWND, title: &str) -> Option<PathBuf> {
    let mut file_buf = vec![0u16; 512];
    let filter = preset_file_filter();
    let title_w = to_wide(title);
    let mut ofn: OPENFILENAMEW = unsafe { std::mem::zeroed() };
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
    ofn.hwndOwner = hwnd;
    ofn.lpstrFilter = filter.as_ptr();
    ofn.lpstrFile = file_buf.as_mut_ptr();
    ofn.nMaxFile = file_buf.len() as u32;
    ofn.lpstrTitle = title_w.as_ptr();
    ofn.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_EXPLORER | OFN_HIDEREADONLY;
    if unsafe { GetOpenFileNameW(&mut ofn) } == FALSE {
        return None;
    }
    let len = file_buf.iter().position(|&c| c == 0).unwrap_or(0);
    Some(PathBuf::from(String::from_utf16_lossy(&file_buf[..len])))
}

fn export_visibility_backup(state: &AppState) {
    let Some(dir) = presets::backups_dir() else {
        return;
    };
    let _ = std::fs::create_dir_all(&dir);
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let path = dir.join(format!("backup-{stamp}.txt"));
    if let Some(s) = path.to_str() {
        let _ = backup::export_backup(s, &state.nodes);
    }
}

fn apply_preset_with_confirm(state: &mut AppState, preset: PresetDefinition) {
    let (_, count, _, _, _) = count_totals(&state.nodes);
    let t = i18n::ui(state.lang);
    let confirm = t.preset_confirm.replace("{count}", &count.to_string());
    if msg_box(
        state.hwnd,
        &confirm,
        t.elevate_caption,
        MB_YESNO | MB_ICONWARNING,
    ) != IDYES
    {
        return;
    }
    export_visibility_backup(state);
    let result = presets::apply_preset(&state.nodes, &preset);
    refresh_from_registry(state, true);
    let summary = t
        .preset_result
        .replace("{changed}", &result.changed.to_string())
        .replace("{skipped}", &result.skipped.to_string())
        .replace("{errors}", &result.errors.len().to_string());
    set_status(state, summary.replace('\n', " "));
    msg_box(
        state.hwnd,
        &summary,
        t.elevate_caption,
        MB_OK | MB_ICONINFORMATION,
    );
}

fn apply_selected_preset(state: &mut AppState) {
    let Some(preset) = selected_preset_definition(state) else {
        return;
    };
    apply_preset_with_confirm(state, preset);
}

fn save_current_as_preset(state: &mut AppState) {
    let t = i18n::ui(state.lang);
    let Some(mut path) =
        pick_save_preset_path(state.hwnd, t.preset_save_title, "my-preset.preset")
    else {
        return;
    };
    if path.extension().is_none() {
        path.set_extension("preset");
    }
    let name = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("custom");
    if let Err(err) = presets::save_preset_file(&path, name, &state.nodes) {
        let msg = match state.lang {
            Lang::Ru => format!("Не удалось сохранить пресет:\n{err}"),
            Lang::En => format!("Failed to save preset:\n{err}"),
        };
        set_status(state, msg.replace('\n', " "));
        msg_box(state.hwnd, &msg, t.error_title, MB_OK | MB_ICONERROR);
        return;
    }
    refill_preset_combo(state);
    if let Some(idx) = state
        .preset_entries
        .iter()
        .position(|e| matches!(e, PresetListEntry::User(p) if p == &path))
    {
        unsafe { SendMessageW(state.preset_combo, CB_SETCURSEL, idx, 0) };
    }
    set_status(state, t.preset_saved.to_string());
    msg_box(
        state.hwnd,
        t.preset_saved,
        t.elevate_caption,
        MB_OK | MB_ICONINFORMATION,
    );
}

fn load_preset_from_file(state: &mut AppState) {
    let t = i18n::ui(state.lang);
    let Some(path) = pick_open_preset_path(state.hwnd, t.preset_load_title) else {
        return;
    };
    let preset = match presets::load_preset_file(&path) {
        Ok(p) => p,
        Err(err) => {
            let msg = match state.lang {
                Lang::Ru => format!("Не удалось загрузить пресет:\n{err}"),
                Lang::En => format!("Failed to load preset:\n{err}"),
            };
            set_status(state, msg.replace('\n', " "));
            msg_box(state.hwnd, &msg, t.error_title, MB_OK | MB_ICONERROR);
            return;
        }
    };
    refill_preset_combo(state);
    if let Some(idx) = state
        .preset_entries
        .iter()
        .position(|e| matches!(e, PresetListEntry::User(p) if p == &path))
    {
        unsafe { SendMessageW(state.preset_combo, CB_SETCURSEL, idx, 0) };
    }
    apply_preset_with_confirm(state, preset);
}

fn copy_selected_guid(state: &mut AppState) {
    let Some(idx) = state.selected_index else {
        return;
    };
    let guid = state.settings_flat[idx].setting_str.clone();
    if copy_to_clipboard(state.hwnd, &guid) {
        let msg = i18n::ui(state.lang)
            .status_copied
            .replace("{guid}", &guid);
        set_status(state, msg);
    } else {
        let msg = match state.lang {
            Lang::Ru => "Не удалось скопировать GUID в буфер обмена.".to_string(),
            Lang::En => "Failed to copy GUID to clipboard.".to_string(),
        };
        set_status(state, msg);
    }
}

fn tree_caret_item(tree: HWND) -> isize {
    unsafe { SendMessageW(tree, TVM_GETNEXTITEM, TVGN_CARET as WPARAM, 0) }
}

fn tree_hit_item(tree: HWND, x: i32, y: i32) -> isize {
    let mut ht = TVHITTESTINFO {
        pt: POINT { x, y },
        flags: 0,
        hItem: 0,
    };
    unsafe { SendMessageW(tree, TVM_HITTEST, 0, &mut ht as *mut _ as LPARAM) };
    ht.hItem
}

fn sync_panel_from_tree(hwnd: HWND, h_item_hint: isize) {
    with_state(hwnd, |state| {
        let mut h = h_item_hint;
        if h == 0 {
            h = tree_caret_item(state.tree);
        }
        apply_tree_selection(state, h);
    });
}

fn request_tree_sync(parent: HWND, h_item_hint: isize) {
    unsafe { PostMessageW(parent, WM_TREE_SYNC, h_item_hint as WPARAM, 0) };
}

fn tree_mouse_item(hwnd: HWND, lparam: LPARAM) -> isize {
    let x = (lparam & 0xFFFF) as u16 as i16 as i32;
    let y = ((lparam >> 16) & 0xFFFF) as u16 as i16 as i32;
    tree_hit_item(hwnd, x, y)
}

static mut TREE_PREV_WNDPROC: isize = 0;
static mut SEARCH_PREV_WNDPROC: isize = 0;

unsafe extern "system" fn tree_wnd_proc(
    hwnd: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let parent = GetParent(hwnd);
    let prev = TREE_PREV_WNDPROC;
    match msg {
        WM_LBUTTONDOWN => {
            let h = tree_mouse_item(hwnd, lparam);
            let r = CallWindowProcW(prev, hwnd, msg, wparam, lparam);
            request_tree_sync(parent, h);
            return r;
        }
        WM_KEYDOWN | WM_KEYUP if is_tree_nav_key(wparam) => {
            let r = CallWindowProcW(prev, hwnd, msg, wparam, lparam);
            let caret = tree_caret_item(hwnd);
            request_tree_sync(parent, caret);
            return r;
        }
        _ => {}
    }
    CallWindowProcW(prev, hwnd, msg, wparam, lparam)
}

unsafe extern "system" fn search_wnd_proc(
    hwnd: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let parent = GetParent(hwnd);
    if msg == WM_KEYDOWN && wparam == VK_ESCAPE {
        with_state(parent, |state| {
            if !state.search_query.is_empty() {
                state.suppress_search_event = true;
                set_text(state.search_edit, "");
                state.suppress_search_event = false;
                state.search_query.clear();
                apply_search_or_filter(state);
            }
        });
        return 0;
    }
    CallWindowProcW(SEARCH_PREV_WNDPROC, hwnd, msg, wparam, lparam)
}

fn tree_item_label(tree: HWND, h_item: isize) -> Option<String> {
    if h_item == 0 {
        return None;
    }
    let mut buf = [0u16; 512];
    let mut item = TVITEMW {
        mask: TVIF_TEXT,
        hItem: h_item,
        pszText: buf.as_mut_ptr(),
        cchTextMax: buf.len() as i32,
        ..unsafe { std::mem::zeroed() }
    };
    let ok = unsafe { SendMessageW(tree, TVM_GETITEMW, 0, &mut item as *mut _ as LPARAM) };
    if ok == 0 {
        return None;
    }
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(String::from_utf16_lossy(&buf[..end]))
}

fn item_lparam(tree: HWND, h_item: isize) -> Option<isize> {
    if h_item == 0 {
        return None;
    }
    let mut item = TVITEMW {
        mask: TVIF_PARAM,
        hItem: h_item,
        ..unsafe { std::mem::zeroed() }
    };
    let ok = unsafe { SendMessageW(tree, TVM_GETITEMW, 0, &mut item as *mut _ as LPARAM) };
    if ok == 0 {
        None
    } else {
        Some(item.lParam)
    }
}

fn setting_index_for_item(state: &AppState, h_item: isize) -> Option<usize> {
    if let Some(lp) = item_lparam(state.tree, h_item) {
        if lp >= 1 {
            let idx = (lp - 1) as usize;
            if idx < state.settings_flat.len() {
                return Some(idx);
            }
        }
    }
    state
        .tree_item_index
        .iter()
        .find(|(h, _)| *h == h_item)
        .map(|(_, idx)| *idx)
}

fn group_index_for_item(state: &AppState, h_item: isize) -> Option<usize> {
    if let Some((_, idx)) = state.tree_group_index.iter().find(|(h, _)| *h == h_item) {
        return Some(*idx);
    }
    if let Some(lp) = item_lparam(state.tree, h_item) {
        if lp < 0 {
            let idx = ((-lp) as usize).saturating_sub(1);
            if idx < state.nodes.len() {
                return Some(idx);
            }
        }
    }
    None
}

fn apply_tree_selection(state: &mut AppState, h_item: isize) {
    if h_item == 0 {
        return;
    }
    if state.root_item != 0 && h_item == state.root_item {
        select_root(state);
        return;
    }
    if let Some(node_idx) = group_index_for_item(state, h_item) {
        select_subgroup(state, node_idx);
        return;
    }
    if let Some(idx) = setting_index_for_item(state, h_item) {
        if idx < state.settings_flat.len() {
            select_setting(state, idx);
            return;
        }
    }
    state.selected_index = None;
    state.selected_group = None;
    let t = i18n::ui(state.lang);
    if let Some(label) = tree_item_label(state.tree, h_item) {
        set_text(state.title, &label);
        set_text(state.meta, "");
        set_desc_text(state.desc, t.unknown_item_body, state.lang);
    }
    set_vis_controls_enabled(state, false);
}

fn handle_tree_custom_draw(state: &AppState, lparam: LPARAM) -> LRESULT {
    let cd = unsafe { &mut *(lparam as *mut NMTVCUSTOMDRAW) };
    match cd.nmcd.dwDrawStage {
        CDDS_PREPAINT => CDRF_NOTIFYITEMDRAW,
        CDDS_ITEMPREPAINT => {
            let lp = cd.nmcd.lItemlParam;
            let selected = (cd.nmcd.uItemState & CDIS_SELECTED) != 0;
            if lp <= 0 {
                // Keep the same font width as TreeView measured so text is never clipped.
                if !selected {
                    cd.clrText = CLR_ACCENT_DARK;
                }
                CDRF_NOTIFYPOSTPAINT
            } else {
                let idx = (lp - 1) as usize;
                if let Some(s) = state.settings_flat.get(idx) {
                    if !selected {
                        cd.clrText = match mode_from_attributes(s.attributes) {
                            VisibilityMode::On => CLR_TEXT,
                            VisibilityMode::Off => CLR_TEXT_OFF,
                            VisibilityMode::Auto => CLR_TEXT,
                        };
                    }
                }
                CDRF_NOTIFYPOSTPAINT
            }
        }
        CDDS_ITEMPOSTPAINT => {
            let lp = cd.nmcd.lItemlParam;
            let selected = (cd.nmcd.uItemState & CDIS_SELECTED) != 0;
            let mut client_rc = RECT {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            unsafe { GetClientRect(state.tree, &mut client_rc) };
            let rc_row = cd.nmcd.rc;
            if client_rc.right <= client_rc.left || rc_row.bottom <= rc_row.top {
                return CDRF_DODEFAULT;
            }
            let right_edge = client_rc.right;
            let cy = (rc_row.top + rc_row.bottom) / 2;

            if lp < 0 {
                // Subgroup: draw crisp right-aligned count pill
                let h_item = cd.nmcd.dwItemSpec as isize;
                if let Some(&(_, count)) = state.tree_group_counts.iter().find(|(h, _)| *h == h_item)
                {
                    let label = count.to_string();
                    let wide = to_wide(&label);
                    let pill_h = scale(17, state.dpi);
                    let pill_w = if count >= 100 {
                        scale(30, state.dpi)
                    } else if count >= 10 {
                        scale(24, state.dpi)
                    } else {
                        scale(20, state.dpi)
                    };
                    let right_pad = scale(8, state.dpi);
                    let mut pill_rc = RECT {
                        left: right_edge - right_pad - pill_w,
                        top: cy - pill_h / 2,
                        right: right_edge - right_pad,
                        bottom: cy - pill_h / 2 + pill_h,
                    };
                    let (bg, border, txt) = if selected {
                        (0x00FF_FF_FF, 0x00FF_FF_FF, CLR_ACCENT)
                    } else {
                        (CLR_STATUS_BG, CLR_BORDER, CLR_TEXT_MUTED)
                    };
                    unsafe {
                        let pen = CreatePen(PS_SOLID, 1, border);
                        let brush = CreateSolidBrush(bg);
                        let old_pen = SelectObject(cd.nmcd.hdc, pen);
                        let old_brush = SelectObject(cd.nmcd.hdc, brush);
                        let r = scale(9, state.dpi);
                        RoundRect(
                            cd.nmcd.hdc,
                            pill_rc.left,
                            pill_rc.top,
                            pill_rc.right,
                            pill_rc.bottom,
                            r,
                            r,
                        );
                        SelectObject(cd.nmcd.hdc, old_pen);
                        SelectObject(cd.nmcd.hdc, old_brush);
                        DeleteObject(pen);
                        DeleteObject(brush);

                        let old_font = SelectObject(cd.nmcd.hdc, state.font_small);
                        SetBkMode(cd.nmcd.hdc, TRANSPARENT);
                        SetTextColor(cd.nmcd.hdc, txt);
                        DrawTextW(
                            cd.nmcd.hdc,
                            wide.as_ptr(),
                            -1,
                            &mut pill_rc,
                            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                        );
                        SelectObject(cd.nmcd.hdc, old_font);
                    }
                }
            } else if lp >= 1 {
                // Leaf setting: draw colored visibility dot on right edge
                let idx = (lp - 1) as usize;
                if let Some(s) = state.settings_flat.get(idx) {
                    let mode = mode_from_attributes(s.attributes);
                    let dot_size = scale(8, state.dpi);
                    let right_pad = scale(12, state.dpi);
                    let left = right_edge - right_pad - dot_size;
                    let top = cy - dot_size / 2;
                    unsafe {
                        let (fill, pen_clr) = match mode {
                            VisibilityMode::On => (CLR_ON, if selected { 0x00FF_FF_FF } else { CLR_ON }),
                            VisibilityMode::Off => (CLR_OFF, if selected { 0x00FF_FF_FF } else { CLR_OFF }),
                            VisibilityMode::Auto => (
                                if selected { CLR_ACCENT } else { CLR_CARD_BG },
                                if selected { 0x00FF_FF_FF } else { CLR_AUTO },
                            ),
                        };
                        let pen = CreatePen(PS_SOLID, scale(1, state.dpi).max(1), pen_clr);
                        let brush = CreateSolidBrush(fill);
                        let old_pen = SelectObject(cd.nmcd.hdc, pen);
                        let old_brush = SelectObject(cd.nmcd.hdc, brush);
                        Ellipse(cd.nmcd.hdc, left, top, left + dot_size, top + dot_size);
                        SelectObject(cd.nmcd.hdc, old_pen);
                        SelectObject(cd.nmcd.hdc, old_brush);
                        DeleteObject(pen);
                        DeleteObject(brush);
                    }
                }
            }
            CDRF_DODEFAULT
        }
        _ => CDRF_DODEFAULT,
    }
}

fn draw_owner_button(state: &AppState, dis: &DRAWITEMSTRUCT) {
    let hdc = dis.hDC;
    let rc = dis.rcItem;
    let pressed = (dis.itemState & ODS_SELECTED) != 0;
    let disabled = (dis.itemState & ODS_DISABLED) != 0;
    let id = dis.CtlID as i32;

    let current_mode = state
        .selected_index
        .and_then(|i| state.settings_flat.get(i))
        .map(|s| mode_from_attributes(s.attributes));

    let (bg, border, text_clr, is_bold, dot_clr): (u32, u32, u32, bool, Option<(u32, bool)>) =
        match id {
            ID_PRESET_APPLY => {
                if disabled {
                    (CLR_BTN_DIS, CLR_BORDER, CLR_BTN_TEXT_DIS, false, None)
                } else if pressed {
                    (CLR_ACCENT_DARK, CLR_ACCENT_DARK, 0x00FF_FF_FF, true, None)
                } else {
                    (CLR_ACCENT, CLR_ACCENT, 0x00FF_FF_FF, true, None)
                }
            }
            ID_VIS_ON => {
                let active = !disabled && current_mode == Some(VisibilityMode::On);
                if disabled {
                    (CLR_BTN_DIS, CLR_BORDER, CLR_BTN_TEXT_DIS, false, Some((CLR_BTN_TEXT_DIS, false)))
                } else if active {
                    (CLR_ON_BG, CLR_ON, CLR_ON, true, Some((CLR_ON, true)))
                } else if pressed {
                    (CLR_BTN_PRESS, CLR_ON, CLR_TEXT, false, Some((CLR_ON, true)))
                } else {
                    (CLR_BTN_BG, CLR_BORDER, CLR_TEXT, false, Some((CLR_ON, true)))
                }
            }
            ID_VIS_OFF => {
                let active = !disabled && current_mode == Some(VisibilityMode::Off);
                if disabled {
                    (CLR_BTN_DIS, CLR_BORDER, CLR_BTN_TEXT_DIS, false, Some((CLR_BTN_TEXT_DIS, false)))
                } else if active {
                    (CLR_OFF_BG, CLR_OFF, CLR_OFF, true, Some((CLR_OFF, true)))
                } else if pressed {
                    (CLR_BTN_PRESS, CLR_OFF, CLR_TEXT, false, Some((CLR_OFF, true)))
                } else {
                    (CLR_BTN_BG, CLR_BORDER, CLR_TEXT, false, Some((CLR_OFF, true)))
                }
            }
            ID_VIS_AUTO => {
                let active = !disabled && current_mode == Some(VisibilityMode::Auto);
                if disabled {
                    (CLR_BTN_DIS, CLR_BORDER, CLR_BTN_TEXT_DIS, false, Some((CLR_BTN_TEXT_DIS, false)))
                } else if active {
                    (CLR_AUTO_BG, CLR_AUTO, CLR_AUTO, true, Some((CLR_AUTO, false)))
                } else if pressed {
                    (CLR_BTN_PRESS, CLR_AUTO, CLR_TEXT, false, Some((CLR_AUTO, false)))
                } else {
                    (CLR_BTN_BG, CLR_BORDER, CLR_TEXT, false, Some((CLR_AUTO, false)))
                }
            }
            _ => {
                if disabled {
                    (CLR_BTN_DIS, CLR_BORDER, CLR_BTN_TEXT_DIS, false, None)
                } else if pressed {
                    (CLR_BTN_PRESS, CLR_ACCENT, CLR_TEXT, false, None)
                } else {
                    (CLR_BTN_BG, CLR_BORDER, CLR_TEXT, false, None)
                }
            }
        };

    let text = get_window_text(dis.hwndItem);
    let wide = to_wide(&text);
    let radius = scale(6, state.dpi);

    unsafe {
        // Paint parent background behind corners
        let parent_br = if matches!(
            id,
            ID_PRESET_APPLY | ID_PRESET_SAVE | ID_PRESET_LOAD | ID_REFRESH | ID_OPEN_POWER
        ) {
            state.br_toolbar
        } else {
            state.br_bg
        };
        FillRect(hdc, &rc, parent_br);

        let pen = CreatePen(PS_SOLID, 1, border);
        let brush = CreateSolidBrush(bg);
        let old_pen = SelectObject(hdc, pen);
        let old_brush = SelectObject(hdc, brush);
        RoundRect(hdc, rc.left, rc.top, rc.right, rc.bottom, radius, radius);
        SelectObject(hdc, old_pen);
        SelectObject(hdc, old_brush);
        DeleteObject(pen);
        DeleteObject(brush);

        let font = if id == ID_COPY_GUID {
            state.font_small
        } else if is_bold {
            state.font_bold
        } else {
            state.font_body
        };
        let old_font = SelectObject(hdc, font);
        SetBkMode(hdc, TRANSPARENT);
        SetTextColor(hdc, text_clr);

        let mut text_rc = rc;
        if let Some((dc, filled)) = dot_clr {
            let dot = scale(8, state.dpi);
            let gap = scale(6, state.dpi);
            let left_dot = rc.left + scale(12, state.dpi);
            let cy = (rc.top + rc.bottom) / 2;
            let dp = CreatePen(PS_SOLID, scale(1, state.dpi).max(1), dc);
            let db = CreateSolidBrush(if filled { dc } else { bg });
            let op = SelectObject(hdc, dp);
            let ob = SelectObject(hdc, db);
            Ellipse(hdc, left_dot, cy - dot / 2, left_dot + dot, cy + dot / 2);
            SelectObject(hdc, op);
            SelectObject(hdc, ob);
            DeleteObject(dp);
            DeleteObject(db);
            text_rc.left = left_dot + dot + gap;
            text_rc.right -= scale(6, state.dpi);
            DrawTextW(
                hdc,
                wide.as_ptr(),
                -1,
                &mut text_rc,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
            );
        } else {
            DrawTextW(
                hdc,
                wide.as_ptr(),
                -1,
                &mut text_rc,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS,
            );
        }
        SelectObject(hdc, old_font);
    }
}

fn notify_code_i32(code: UINT) -> i32 {
    code as i32
}

fn tree_notify_needs_sync(code: UINT) -> bool {
    let c = notify_code_i32(code);
    c == TVN_SELCHANGEDW || c == TVN_SELCHANGEDA || c == NM_CLICK || c == TVN_KEYDOWN
}

fn layout(state: &mut AppState) {
    let mut rc = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    unsafe { GetClientRect(state.hwnd, &mut rc) };
    let w = rc.right - rc.left;
    let h = rc.bottom - rc.top;
    let d = state.dpi;

    let pad = scale(12, d);
    let gap = scale(6, d);
    let row_h = scale(28, d);
    let toolbar_h = scale(48, d);
    let status_h = scale(28, d);
    state.toolbar_h = toolbar_h;
    state.status_h = status_h;

    // ── Top Toolbar ──
    let tb_y = (toolbar_h - row_h) / 2;
    let preset_label_w = scale(52, d);
    let preset_combo_w = scale(210, d).min((w / 4).max(scale(140, d)));
    let apply_w = scale(92, d);
    let save_w = scale(94, d);
    let load_w = scale(94, d);

    let lang_combo_w = scale(92, d);
    let lang_label_w = scale(46, d);
    let power_w = scale(118, d);
    let refresh_w = scale(84, d);

    let mut lx = pad;
    unsafe {
        MoveWindow(state.preset_label, lx, tb_y, preset_label_w, row_h, TRUE);
        lx += preset_label_w + scale(4, d);
        MoveWindow(
            state.preset_combo,
            lx,
            tb_y + scale(1, d),
            preset_combo_w,
            row_h + scale(220, d),
            TRUE,
        );
        lx += preset_combo_w + gap;
        MoveWindow(state.preset_apply, lx, tb_y, apply_w, row_h, TRUE);
        lx += apply_w + gap;
        MoveWindow(state.preset_save, lx, tb_y, save_w, row_h, TRUE);
        lx += save_w + gap;
        MoveWindow(state.preset_load, lx, tb_y, load_w, row_h, TRUE);

        let mut rx = w - pad;
        rx -= lang_combo_w;
        MoveWindow(
            state.lang_combo,
            rx,
            tb_y + scale(1, d),
            lang_combo_w,
            row_h + scale(140, d),
            TRUE,
        );
        rx -= lang_label_w + scale(4, d);
        MoveWindow(state.lang_label, rx, tb_y, lang_label_w, row_h, TRUE);
        rx -= power_w + scale(12, d);
        MoveWindow(state.open_power_btn, rx, tb_y, power_w, row_h, TRUE);
        rx -= refresh_w + gap;
        MoveWindow(state.refresh_btn, rx, tb_y, refresh_w, row_h, TRUE);
    }

    // ── Main Content Area ──
    let body_top = toolbar_h + pad;
    let body_bottom = h - status_h - pad;
    let min_right_w = scale(420, d);
    let mut tree_w = (w * 37 / 100).max(scale(290, d));
    if w - pad * 3 - tree_w < min_right_w {
        tree_w = (w - pad * 3 - min_right_w).max(scale(230, d));
    }

    // Left Pane: search + filter + expand/collapse + tree
    let clear_w = row_h;
    let search_w = (tree_w - clear_w - gap).max(scale(100, d));
    let filter_y = body_top + row_h + gap;
    let tree_y = filter_y + row_h + gap;
    let tree_h = (body_bottom - tree_y).max(scale(120, d));

    let btn_sm_w = scale(82, d);
    let filter_w = (tree_w - btn_sm_w * 2 - gap * 2).max(scale(90, d));

    unsafe {
        MoveWindow(state.search_edit, pad, body_top, search_w, row_h, TRUE);
        MoveWindow(
            state.search_clear,
            pad + search_w + gap,
            body_top,
            clear_w,
            row_h,
            TRUE,
        );
        MoveWindow(
            state.filter_combo,
            pad,
            filter_y,
            filter_w,
            row_h + scale(200, d),
            TRUE,
        );
        let ex_x = pad + filter_w + gap;
        MoveWindow(state.expand_btn, ex_x, filter_y, btn_sm_w, row_h, TRUE);
        MoveWindow(
            state.collapse_btn,
            ex_x + btn_sm_w + gap,
            filter_y,
            btn_sm_w,
            row_h,
            TRUE,
        );
        MoveWindow(state.tree, pad, tree_y, tree_w, tree_h, TRUE);
    }

    // Right Pane: Title + Meta/Copy GUID + Visibility segmented buttons + Divider + Description Card
    let right_x = pad + tree_w + scale(18, d);
    let right_w = (w - right_x - pad).max(scale(260, d));

    let title_h = scale(28, d);
    let meta_y = body_top + title_h + scale(3, d);
    let meta_h = scale(22, d);
    let copy_w = scale(122, d);
    let vis_y = meta_y + meta_h + scale(10, d);
    let vis_h = scale(30, d);
    let vis_label_w = scale(185, d).min(right_w / 2);
    let seg_w = scale(92, d);
    let seg_gap = scale(6, d);

    let div_y = vis_y + vis_h + scale(12, d);
    state.divider_y = div_y;

    let card_top = div_y + scale(10, d);
    let card_h = (body_bottom - card_top).max(scale(100, d));
    state.desc_card_rc = RECT {
        left: right_x,
        top: card_top,
        right: right_x + right_w,
        bottom: card_top + card_h,
    };

    unsafe {
        MoveWindow(state.title, right_x, body_top, right_w, title_h, TRUE);
        MoveWindow(
            state.meta,
            right_x,
            meta_y,
            (right_w - copy_w - gap).max(scale(100, d)),
            meta_h,
            TRUE,
        );
        MoveWindow(
            state.copy_guid_btn,
            right_x + right_w - copy_w,
            meta_y - scale(1, d),
            copy_w,
            meta_h + scale(2, d),
            TRUE,
        );

        MoveWindow(state.vis_label, right_x, vis_y, vis_label_w, vis_h, TRUE);
        let mut sx = right_x + vis_label_w + scale(6, d);
        for btn in [state.vis_on_btn, state.vis_off_btn, state.vis_auto_btn] {
            MoveWindow(btn, sx, vis_y, seg_w, vis_h, TRUE);
            sx += seg_w + seg_gap;
        }

        // RichEdit inset inside card border
        MoveWindow(
            state.desc,
            right_x + 1,
            card_top + 1,
            (right_w - 2).max(20),
            (card_h - 2).max(20),
            TRUE,
        );
    }
    set_desc_padding(state.desc, d);

    // ── Bottom Status Bar ──
    let status_y = h - status_h;
    let status_text_y = status_y + scale(4, d);
    let status_text_h = status_h - scale(6, d);
    let left_status_w = (w * 62 / 100).max(scale(220, d));
    unsafe {
        MoveWindow(
            state.status_left,
            pad,
            status_text_y,
            left_status_w,
            status_text_h,
            TRUE,
        );
        MoveWindow(
            state.status_right,
            pad + left_status_w + gap,
            status_text_y,
            (w - pad * 2 - left_status_w - gap).max(scale(80, d)),
            status_text_h,
            TRUE,
        );
        InvalidateRect(state.hwnd, ptr::null(), TRUE);
    }
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_CREATE => {
            let create = &*(lparam as *const CREATESTRUCTW);
            let instance = create.hInstance;
            let hdc = GetDC(hwnd);
            let dpi = if hdc != 0 {
                let d = GetDeviceCaps(hdc, LOGPIXELSY);
                ReleaseDC(hwnd, hdc);
                if d >= 72 { d } else { 96 }
            } else {
                96
            };

            let font_body = create_ui_font(scale(13, dpi), FW_NORMAL);
            let font_bold = create_ui_font(scale(13, dpi), FW_SEMIBOLD);
            let font_title = create_ui_font(scale(19, dpi), FW_BOLD_I32);
            let font_small = create_ui_font(scale(11, dpi), FW_NORMAL);

            let br_bg = CreateSolidBrush(CLR_BG);
            let br_toolbar = CreateSolidBrush(CLR_TOOLBAR_BG);
            let br_status = CreateSolidBrush(CLR_STATUS_BG);
            let br_border = CreateSolidBrush(CLR_BORDER);
            let br_card = CreateSolidBrush(CLR_CARD_BG);

            let lang = i18n::initial_lang();
            let t = i18n::ui(lang);

            // Toolbar
            let preset_label = create_control(
                WC_STATICW,
                t.preset_label,
                SS_CENTERIMAGE | SS_NOPREFIX,
                0,
                0,
                0,
                50,
                24,
                hwnd,
                ID_PRESET_LABEL,
                instance,
            );
            let preset_combo = create_control(
                WC_COMBOBOXW,
                "",
                CBS_DROPDOWNLIST | CBS_HASSTRINGS | WS_VSCROLL | WS_TABSTOP,
                0,
                0,
                0,
                200,
                200,
                hwnd,
                ID_PRESET,
                instance,
            );
            let preset_apply = create_control(
                WC_BUTTONW,
                t.preset_apply,
                BS_OWNERDRAW | WS_TABSTOP,
                0,
                0,
                0,
                88,
                24,
                hwnd,
                ID_PRESET_APPLY,
                instance,
            );
            let preset_save = create_control(
                WC_BUTTONW,
                t.preset_save,
                BS_OWNERDRAW | WS_TABSTOP,
                0,
                0,
                0,
                88,
                24,
                hwnd,
                ID_PRESET_SAVE,
                instance,
            );
            let preset_load = create_control(
                WC_BUTTONW,
                t.preset_load,
                BS_OWNERDRAW | WS_TABSTOP,
                0,
                0,
                0,
                88,
                24,
                hwnd,
                ID_PRESET_LOAD,
                instance,
            );
            let refresh_btn = create_control(
                WC_BUTTONW,
                t.refresh_btn,
                BS_OWNERDRAW | WS_TABSTOP,
                0,
                0,
                0,
                84,
                24,
                hwnd,
                ID_REFRESH,
                instance,
            );
            let open_power_btn = create_control(
                WC_BUTTONW,
                t.open_power_btn,
                BS_OWNERDRAW | WS_TABSTOP,
                0,
                0,
                0,
                118,
                24,
                hwnd,
                ID_OPEN_POWER,
                instance,
            );
            let lang_label = create_control(
                WC_STATICW,
                t.lang_label,
                SS_CENTERIMAGE | SS_NOPREFIX,
                0,
                0,
                0,
                50,
                24,
                hwnd,
                ID_LANG_LABEL,
                instance,
            );
            let lang_combo = create_control(
                WC_COMBOBOXW,
                "",
                CBS_DROPDOWNLIST | CBS_HASSTRINGS | WS_VSCROLL | WS_TABSTOP,
                0,
                0,
                0,
                100,
                200,
                hwnd,
                ID_LANG,
                instance,
            );

            // Left pane
            let search_edit = create_control(
                WC_EDITW,
                "",
                ES_AUTOHSCROLL | WS_TABSTOP,
                WS_EX_CLIENTEDGE,
                0,
                0,
                200,
                28,
                hwnd,
                ID_SEARCH,
                instance,
            );
            SendMessageW(
                search_edit,
                EM_SETMARGINS,
                EC_LEFTMARGIN | EC_RIGHTMARGIN,
                ((scale(6, dpi) as isize) << 16) | (scale(6, dpi) as isize),
            );
            let search_clear = create_control(
                WC_BUTTONW,
                t.search_clear,
                BS_OWNERDRAW | WS_TABSTOP,
                0,
                0,
                0,
                28,
                28,
                hwnd,
                ID_SEARCH_CLEAR,
                instance,
            );
            let filter_combo = create_control(
                WC_COMBOBOXW,
                "",
                CBS_DROPDOWNLIST | CBS_HASSTRINGS | WS_VSCROLL | WS_TABSTOP,
                0,
                0,
                0,
                120,
                200,
                hwnd,
                ID_FILTER,
                instance,
            );
            let expand_btn = create_control(
                WC_BUTTONW,
                t.expand_all,
                BS_OWNERDRAW | WS_TABSTOP,
                0,
                0,
                0,
                80,
                28,
                hwnd,
                ID_EXPAND_ALL,
                instance,
            );
            let collapse_btn = create_control(
                WC_BUTTONW,
                t.collapse_all,
                BS_OWNERDRAW | WS_TABSTOP,
                0,
                0,
                0,
                80,
                28,
                hwnd,
                ID_COLLAPSE_ALL,
                instance,
            );
            let tree = create_control(
                WC_TREEVIEWW,
                "",
                TVS_HASBUTTONS
                    | TVS_LINESATROOT
                    | TVS_SHOWSELALWAYS
                    | TVS_FULLROWSELECT
                    | TVS_NOHSCROLL
                    | WS_TABSTOP,
                WS_EX_CLIENTEDGE,
                0,
                0,
                100,
                100,
                hwnd,
                ID_TREE,
                instance,
            );
            SetWindowTheme(tree, to_wide("Explorer").as_ptr(), ptr::null());
            SendMessageW(tree, TVM_SETITEMHEIGHT, scale(24, dpi) as WPARAM, 0);
            SendMessageW(tree, TVM_SETINDENT, scale(18, dpi) as WPARAM, 0);

            // Right pane
            let title = create_control(
                WC_STATICW,
                t.loading,
                SS_ENDELLIPSIS | SS_NOPREFIX | SS_CENTERIMAGE,
                0,
                0,
                0,
                100,
                28,
                hwnd,
                ID_TITLE,
                instance,
            );
            let meta = create_control(
                WC_STATICW,
                "",
                SS_ENDELLIPSIS | SS_NOPREFIX | SS_CENTERIMAGE,
                0,
                0,
                0,
                100,
                20,
                hwnd,
                ID_META,
                instance,
            );
            let copy_guid_btn = create_control(
                WC_BUTTONW,
                t.copy_guid_btn,
                BS_OWNERDRAW | WS_TABSTOP,
                0,
                0,
                0,
                110,
                22,
                hwnd,
                ID_COPY_GUID,
                instance,
            );
            let vis_label = create_control(
                WC_STATICW,
                t.vis_label,
                SS_CENTERIMAGE | SS_NOPREFIX,
                0,
                0,
                0,
                180,
                28,
                hwnd,
                ID_VIS_LABEL,
                instance,
            );
            let vis_on_btn = create_control(
                WC_BUTTONW,
                t.vis_on,
                BS_OWNERDRAW | WS_TABSTOP,
                0,
                0,
                0,
                88,
                30,
                hwnd,
                ID_VIS_ON,
                instance,
            );
            let vis_off_btn = create_control(
                WC_BUTTONW,
                t.vis_off,
                BS_OWNERDRAW | WS_TABSTOP,
                0,
                0,
                0,
                88,
                30,
                hwnd,
                ID_VIS_OFF,
                instance,
            );
            let vis_auto_btn = create_control(
                WC_BUTTONW,
                t.vis_auto,
                BS_OWNERDRAW | WS_TABSTOP,
                0,
                0,
                0,
                88,
                30,
                hwnd,
                ID_VIS_AUTO,
                instance,
            );
            let desc = create_control(
                WC_RICHEDIT20W,
                "",
                ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL | WS_VSCROLL | WS_TABSTOP,
                0,
                0,
                0,
                100,
                100,
                hwnd,
                ID_DESC,
                instance,
            );
            SendMessageW(desc, EM_SETBKGNDCOLOR, 0, CLR_CARD_BG as LPARAM);

            // Status bar
            let status_left = create_control(
                WC_STATICW,
                "",
                SS_ENDELLIPSIS | SS_NOPREFIX | SS_CENTERIMAGE,
                0,
                0,
                0,
                200,
                20,
                hwnd,
                ID_STATUS_LEFT,
                instance,
            );
            let status_right = create_control(
                WC_STATICW,
                "",
                SS_ENDELLIPSIS | SS_NOPREFIX | SS_CENTERIMAGE | 0x0002, // SS_RIGHT
                0,
                0,
                0,
                200,
                20,
                hwnd,
                ID_STATUS_RIGHT,
                instance,
            );

            let mut app = Box::new(AppState {
                hwnd,
                dpi,
                preset_label,
                preset_combo,
                preset_apply,
                preset_save,
                preset_load,
                refresh_btn,
                open_power_btn,
                lang_label,
                lang_combo,
                search_edit,
                search_clear,
                filter_combo,
                expand_btn,
                collapse_btn,
                tree,
                title,
                meta,
                copy_guid_btn,
                vis_label,
                vis_on_btn,
                vis_off_btn,
                vis_auto_btn,
                desc,
                status_left,
                status_right,
                preset_entries: Vec::new(),
                lang,
                filter: FilterMode::All,
                search_query: String::new(),
                nodes: Vec::new(),
                settings_flat: Vec::new(),
                tree_item_index: Vec::new(),
                tree_group_index: Vec::new(),
                tree_group_counts: Vec::new(),
                root_item: 0,
                selected_index: None,
                selected_group: None,
                suppress_lang_apply: false,
                suppress_filter_apply: false,
                suppress_search_event: false,
                last_status: String::new(),
                toolbar_h: scale(48, dpi),
                status_h: scale(28, dpi),
                desc_card_rc: RECT {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                },
                divider_y: 0,
                font_body,
                font_bold,
                font_title,
                font_small,
                br_bg,
                br_toolbar,
                br_status,
                br_border,
                br_card,
            });

            apply_fonts(&app);
            apply_language_chrome(&mut app);
            set_vis_controls_enabled(&app, false);
            layout(&mut app);

            TREE_PREV_WNDPROC = SetWindowLongPtrW(
                tree,
                GWLP_WNDPROC,
                tree_wnd_proc as *const () as usize as isize,
            );
            SEARCH_PREV_WNDPROC = SetWindowLongPtrW(
                search_edit,
                GWLP_WNDPROC,
                search_wnd_proc as *const () as usize as isize,
            );

            let ptr = Box::into_raw(app);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, ptr as isize);
            refresh_from_registry(&mut *ptr, false);
            return 0;
        }
        WM_TREE_SYNC => {
            sync_panel_from_tree(hwnd, wparam as isize);
            return 0;
        }
        WM_SIZE => {
            with_state(hwnd, |state| layout(state));
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
        WM_GETMINMAXINFO => {
            let info = &mut *(lparam as *mut MINMAXINFO);
            info.ptMinTrackSize.x = 860;
            info.ptMinTrackSize.y = 560;
            return 0;
        }
        WM_ERASEBKGND => return 1,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            if let Some(state) = state_mut(hwnd) {
                let mut rc = RECT {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                };
                GetClientRect(hwnd, &mut rc);
                // Main background
                FillRect(hdc, &rc, state.br_bg);
                // Top toolbar white bar + bottom hairline border
                let tb = RECT {
                    left: 0,
                    top: 0,
                    right: rc.right,
                    bottom: state.toolbar_h,
                };
                FillRect(hdc, &tb, state.br_toolbar);
                let tb_line = RECT {
                    left: 0,
                    top: state.toolbar_h,
                    right: rc.right,
                    bottom: state.toolbar_h + 1,
                };
                FillRect(hdc, &tb_line, state.br_border);

                // Divider under visibility buttons
                let div = RECT {
                    left: state.desc_card_rc.left,
                    top: state.divider_y,
                    right: state.desc_card_rc.right,
                    bottom: state.divider_y + 1,
                };
                FillRect(hdc, &div, state.br_border);

                // Description card border
                let cr = state.desc_card_rc;
                if cr.right > cr.left && cr.bottom > cr.top {
                    FillRect(hdc, &cr, state.br_border);
                    let inner = RECT {
                        left: cr.left + 1,
                        top: cr.top + 1,
                        right: cr.right - 1,
                        bottom: cr.bottom - 1,
                    };
                    FillRect(hdc, &inner, state.br_card);
                }

                // Status bar + top hairline border
                let st_top = rc.bottom - state.status_h;
                let st_line = RECT {
                    left: 0,
                    top: st_top - 1,
                    right: rc.right,
                    bottom: st_top,
                };
                FillRect(hdc, &st_line, state.br_border);
                let st = RECT {
                    left: 0,
                    top: st_top,
                    right: rc.right,
                    bottom: rc.bottom,
                };
                FillRect(hdc, &st, state.br_status);
            }
            EndPaint(hwnd, &ps);
            return 0;
        }
        WM_CTLCOLORSTATIC => {
            let hdc = wparam as isize;
            let ctrl = lparam as HWND;
            if let Some(state) = state_mut(hwnd) {
                SetBkMode(hdc, TRANSPARENT);
                if ctrl == state.preset_label || ctrl == state.lang_label {
                    SetTextColor(hdc, CLR_TEXT_MUTED);
                    return state.br_toolbar;
                }
                if ctrl == state.status_left || ctrl == state.status_right {
                    SetTextColor(hdc, CLR_TEXT_MUTED);
                    return state.br_status;
                }
                if ctrl == state.meta {
                    SetTextColor(hdc, CLR_TEXT_MUTED);
                    return state.br_bg;
                }
                if ctrl == state.vis_label {
                    SetTextColor(hdc, CLR_TEXT);
                    return state.br_bg;
                }
                SetTextColor(hdc, CLR_TEXT);
                return state.br_bg;
            }
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
        WM_DRAWITEM => {
            let dis = &*(lparam as *const DRAWITEMSTRUCT);
            if let Some(state) = state_mut(hwnd) {
                draw_owner_button(state, dis);
                return TRUE as LRESULT;
            }
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
        WM_NOTIFY => {
            let nm = &*(lparam as *const NMHDR);
            if let Some(state) = state_mut(hwnd) {
                if nm.hwndFrom == state.tree {
                    if notify_code_i32(nm.code) == NM_CUSTOMDRAW {
                        return handle_tree_custom_draw(state, lparam);
                    }
                    if tree_notify_needs_sync(nm.code) {
                        request_tree_sync(hwnd, 0);
                    }
                }
            }
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
        WM_COMMAND => {
            let id = (wparam & 0xFFFF) as i32;
            let code = ((wparam >> 16) & 0xFFFF) as u16;
            match (id, code) {
                (ID_VIS_ON, BN_CLICKED) => {
                    with_state(hwnd, |s| apply_vis_mode(s, VisibilityMode::On));
                }
                (ID_VIS_OFF, BN_CLICKED) => {
                    with_state(hwnd, |s| apply_vis_mode(s, VisibilityMode::Off));
                }
                (ID_VIS_AUTO, BN_CLICKED) => {
                    with_state(hwnd, |s| apply_vis_mode(s, VisibilityMode::Auto));
                }
                (ID_LANG, CBN_SELCHANGE) => {
                    with_state(hwnd, |state| {
                        if state.suppress_lang_apply {
                            return;
                        }
                        let sel = SendMessageW(state.lang_combo, CB_GETCURSEL, 0, 0);
                        if let Some(lang) = Lang::from_combo_index(sel) {
                            apply_language(state, lang);
                        }
                    });
                }
                (ID_FILTER, CBN_SELCHANGE) => {
                    with_state(hwnd, |state| {
                        if state.suppress_filter_apply {
                            return;
                        }
                        let sel = SendMessageW(state.filter_combo, CB_GETCURSEL, 0, 0);
                        state.filter = FilterMode::from_combo_index(sel);
                        apply_search_or_filter(state);
                    });
                }
                (ID_SEARCH, EN_CHANGE) => {
                    with_state(hwnd, |state| {
                        if state.suppress_search_event {
                            return;
                        }
                        let q = get_window_text(state.search_edit);
                        if q != state.search_query {
                            state.search_query = q;
                            apply_search_or_filter(state);
                        }
                    });
                }
                (ID_SEARCH_CLEAR, BN_CLICKED) => {
                    with_state(hwnd, |state| {
                        state.suppress_search_event = true;
                        set_text(state.search_edit, "");
                        state.suppress_search_event = false;
                        if !state.search_query.is_empty() {
                            state.search_query.clear();
                            apply_search_or_filter(state);
                        }
                        SetFocus(state.search_edit);
                    });
                }
                (ID_EXPAND_ALL, BN_CLICKED) => {
                    with_state(hwnd, |s| expand_all_groups(s));
                }
                (ID_COLLAPSE_ALL, BN_CLICKED) => {
                    with_state(hwnd, |s| collapse_all_groups(s));
                }
                (ID_REFRESH, BN_CLICKED) => {
                    with_state(hwnd, |s| refresh_from_registry(s, true));
                }
                (ID_OPEN_POWER, BN_CLICKED) => {
                    open_power_options();
                }
                (ID_COPY_GUID, BN_CLICKED) => {
                    with_state(hwnd, copy_selected_guid);
                }
                (ID_PRESET_APPLY, BN_CLICKED) => {
                    with_state(hwnd, apply_selected_preset);
                }
                (ID_PRESET_SAVE, BN_CLICKED) => {
                    with_state(hwnd, save_current_as_preset);
                }
                (ID_PRESET_LOAD, BN_CLICKED) => {
                    with_state(hwnd, load_preset_from_file);
                }
                _ => {}
            }
            return 0;
        }
        WM_DESTROY => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA);
            if ptr != 0 {
                let b = Box::from_raw(ptr as *mut AppState);
                DeleteObject(b.font_body);
                DeleteObject(b.font_bold);
                DeleteObject(b.font_title);
                DeleteObject(b.font_small);
                DeleteObject(b.br_bg);
                DeleteObject(b.br_toolbar);
                DeleteObject(b.br_status);
                DeleteObject(b.br_border);
                DeleteObject(b.br_card);
                drop(b);
            }
            PostQuitMessage(0);
            return 0;
        }
        _ => return DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

#[repr(C)]
#[allow(non_snake_case)]
struct CREATESTRUCTW {
    lpCreateParams: *mut c_void,
    hInstance: HINSTANCE,
    hMenu: HMENU,
    hwndParent: HWND,
    cy: i32,
    cx: i32,
    y: i32,
    x: i32,
    style: i32,
    lpszName: *const u16,
    lpszClass: *const u16,
    dwExStyle: u32,
}

pub fn run() -> i32 {
    unsafe {
        let riched = to_wide("riched20.dll");
        if LoadLibraryW(riched.as_ptr()) == 0 {
            let t = i18n::ui(i18n::initial_lang());
            msg_box(0, t.richedit_fail, t.error_title, MB_OK | MB_ICONERROR);
            return 1;
        }
        let ic = INITCOMMONCONTROLSEX {
            dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_TREEVIEW_CLASSES | ICC_STANDARD_CLASSES,
        };
        InitCommonControlsEx(&ic);
    }

    let instance = unsafe { GetModuleHandleW(ptr::null()) };
    let class_name = to_wide("PowerSettingsExplorerWnd");
    let wc = WNDCLASSEXW {
        cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
        style: 0,
        lpfnWndProc: Some(wnd_proc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: instance,
        hIcon: 0,
        hCursor: unsafe { LoadCursorW(0 as HINSTANCE, IDC_ARROW) },
        hbrBackground: 0,
        lpszMenuName: ptr::null(),
        lpszClassName: class_name.as_ptr(),
        hIconSm: 0,
    };
    if unsafe { RegisterClassExW(&wc) } == 0 {
        let err = unsafe { GetLastError() };
        let t = i18n::ui(i18n::initial_lang());
        let msg = format!("RegisterClassExW failed (error code {err}).");
        msg_box(0, &msg, t.error_title, MB_OK | MB_ICONERROR);
        return 1;
    }

    let screen_w = unsafe { GetSystemMetrics(SM_CXSCREEN) }.max(1024);
    let screen_h = unsafe { GetSystemMetrics(SM_CYSCREEN) }.max(720);
    let win_w = 1140.min(screen_w - 80);
    let win_h = 720.min(screen_h - 80);
    let win_x = (screen_w - win_w) / 2;
    let win_y = (screen_h - win_h) / 2;

    let title = to_wide(&chrome_window_title(i18n::initial_lang()));
    let hwnd = unsafe {
        CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE | WS_CLIPCHILDREN,
            win_x,
            win_y,
            win_w,
            win_h,
            0,
            0,
            instance,
            ptr::null_mut(),
        )
    };
    if hwnd == 0 {
        let err = unsafe { GetLastError() };
        let t = i18n::ui(i18n::initial_lang());
        let msg = format!("CreateWindowExW failed (error code {err}).");
        msg_box(0, &msg, t.error_title, MB_OK | MB_ICONERROR);
        return 1;
    }
    unsafe {
        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);
    }

    let mut msg = MSG {
        hwnd: 0,
        message: 0,
        wParam: 0,
        lParam: 0,
        time: 0,
        pt: POINT { x: 0, y: 0 },
    };
    loop {
        let ret = unsafe { GetMessageW(&mut msg, 0, 0, 0) };
        if ret == 0 || ret == -1 {
            break;
        }
        // Global keyboard shortcuts: Ctrl+F (focus search), F5 (refresh)
        if msg.message == WM_KEYDOWN {
            let ctrl = unsafe { GetKeyState(VK_CONTROL) } < 0;
            if ctrl && msg.wParam == VK_F {
                with_state(hwnd, |s| unsafe {
                    SetFocus(s.search_edit);
                });
                continue;
            }
            if msg.wParam == VK_F5 {
                with_state(hwnd, |s| refresh_from_registry(s, true));
                continue;
            }
        }
        unsafe {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    0
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> HINSTANCE;
}
