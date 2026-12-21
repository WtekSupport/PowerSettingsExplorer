#![allow(non_snake_case, non_camel_case_types, dead_code)]

use std::ffi::c_void;

pub type HWND = isize;
pub type HINSTANCE = isize;
pub type HMENU = isize;
pub type HFONT = isize;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type UINT = u32;
pub type BOOL = i32;

pub const TRUE: BOOL = 1;
pub const FALSE: BOOL = 0;

pub const WM_CREATE: UINT = 0x0001;
pub const WM_SIZE: UINT = 0x0005;
pub const WM_PAINT: UINT = 0x000F;
pub const WM_SHOWWINDOW: UINT = 0x0018;
pub const WM_COMMAND: UINT = 0x0111;
pub const WM_NOTIFY: UINT = 0x004E;
pub const WM_DESTROY: UINT = 0x0002;
pub const WM_GETMINMAXINFO: UINT = 0x0024;
pub const WM_CTLCOLORSTATIC: UINT = 0x0138;
pub const WM_CTLCOLORBTN: UINT = 0x0135;
pub const WM_CTLCOLOREDIT: UINT = 0x0133;
pub const WM_DRAWITEM: UINT = 0x002B;
pub const WM_ERASEBKGND: UINT = 0x0014;

pub const WS_OVERLAPPEDWINDOW: u32 = 0x00CF0000;
pub const WS_VISIBLE: u32 = 0x10000000;
pub const WS_CHILD: u32 = 0x40000000;
pub const WS_BORDER: u32 = 0x00800000;
pub const WS_VSCROLL: u32 = 0x00200000;
pub const WS_TABSTOP: u32 = 0x00010000;
pub const WS_CLIPCHILDREN: u32 = 0x02000000;

pub const WS_EX_CLIENTEDGE: u32 = 0x00000200;

pub const BS_PUSHBUTTON: u32 = 0;
pub const BS_OWNERDRAW: u32 = 0x0000000B;
pub const BS_AUTOCHECKBOX: u32 = 0x00000003;
pub const BS_PUSHLIKE: u32 = 0x00001000;
pub const BS_NOTIFY: u32 = 0x00010000;

pub const SS_CENTERIMAGE: u32 = 0x00000200;
pub const SS_ENDELLIPSIS: u32 = 0x00004000;
pub const SS_NOPREFIX: u32 = 0x00000080;

pub const WC_COMBOBOXW: &str = "ComboBox";
pub const CBS_DROPDOWNLIST: u32 = 0x0003;
pub const CBS_HASSTRINGS: u32 = 0x0200;
pub const CB_ADDSTRING: UINT = 0x0143;
pub const CB_RESETCONTENT: UINT = 0x014B;
pub const CB_SETCURSEL: UINT = 0x014E;
pub const CB_GETCURSEL: UINT = 0x0147;
pub const CBN_SELCHANGE: u16 = 1;

pub const ES_MULTILINE: u32 = 0x0004;
pub const ES_READONLY: u32 = 0x0800;
pub const ES_AUTOVSCROLL: u32 = 0x0040;
pub const ES_AUTOHSCROLL: u32 = 0x0080;
pub const EN_CHANGE: u16 = 0x0300;
pub const EM_SETMARGINS: UINT = 0x00D3;
pub const EC_LEFTMARGIN: WPARAM = 0x0001;
pub const EC_RIGHTMARGIN: WPARAM = 0x0002;
pub const EM_SETRECT: UINT = 0x00B3;
pub const EM_SETCUEBANNER: UINT = 0x1501;

pub const WC_RICHEDIT20W: &str = "RichEdit20W";

pub const EM_EXSETSEL: UINT = 0x043B;
pub const EM_SETCHARFORMAT: UINT = 0x0444;
pub const EM_SETBKGNDCOLOR: UINT = 0x0443;
pub const EM_STREAMIN: UINT = 0x0449;
pub const SF_RTF: WPARAM = 0x0002;
pub const SCF_SELECTION: WPARAM = 1;
pub const SCF_ALL: WPARAM = 4;
pub const CFE_BOLD: u32 = 0x0001;
pub const CFM_BOLD: u32 = 0x00000001;
pub const CFM_COLOR: u32 = 0x40000000;
pub const CFM_WEIGHT: u32 = 0x00004000;
pub const CFM_SIZE: u32 = 0x80000000;
pub const FW_BOLD: u16 = 700;
pub const FW_SEMIBOLD: i32 = 600;
pub const FW_BOLD_I32: i32 = 700;
/// Exact Win32 SDK size of `CHARFORMAT2W` (pack(4)) = 116 bytes.
pub const CHARFORMAT2W_SIZE: u32 = 116;

/// Exact Win32 SDK layout (`#include <pshpack4.h>`): size = 20 bytes on x64.
#[repr(C, packed(4))]
pub struct EDITSTREAM {
    pub dwCookie: usize,
    pub dwError: u32,
    pub pfnCallback: Option<unsafe extern "system" fn(usize, *mut u8, i32, *mut i32) -> u32>,
}

const _: () = assert!(std::mem::size_of::<EDITSTREAM>() == 20);
const _: () = assert!(std::mem::size_of::<CHARFORMAT2W>() == 116);

#[repr(C)]
pub struct CHARRANGE {
    pub cpMin: i32,
    pub cpMax: i32,
}

/// `_CHARFORMAT2W` — только поля, нужные для жирного начертания.
#[repr(C)]
pub struct CHARFORMAT2W {
    pub cbSize: u32,
    pub dwMask: u32,
    pub dwEffects: u32,
    pub yHeight: i32,
    pub yOffset: i32,
    pub crTextColor: u32,
    pub bCharSet: u8,
    pub bPitchAndFamily: u8,
    pub szFaceName: [u16; 32],
    pub wWeight: u16,
    pub sSpacing: i16,
    pub crBackColor: u32,
    pub lcid: u32,
    pub dwReserved: u32,
    pub sStyle: i16,
    pub wKerning: u16,
    pub bUnderlineType: u8,
    pub bAnimation: u8,
    pub bRevAuthor: u8,
    pub bReserved1: u8,
}

pub const TVS_HASLINES: u32 = 0x0004;
pub const TVS_HASBUTTONS: u32 = 0x0001;
pub const TVS_LINESATROOT: u32 = 0x0008;
pub const TVS_SHOWSELALWAYS: u32 = 0x0020;
pub const TVS_FULLROWSELECT: u32 = 0x1000;
pub const TVS_NOHSCROLL: u32 = 0x8000;

pub const TV_FIRST: UINT = 0x1100;
pub const TVM_INSERTITEMW: UINT = TV_FIRST + 50;
pub const TVM_GETITEMW: UINT = TV_FIRST + 62;
/// Было ошибочно +13 (= TVM_SETITEMA) — из‑за этого стрелки не читали caret.
pub const TVM_GETNEXTITEM: UINT = TV_FIRST + 10;
pub const TVM_HITTEST: UINT = TV_FIRST + 17;
pub const TVM_SELECTITEM: UINT = TV_FIRST + 11;
pub const TVM_EXPAND: UINT = TV_FIRST + 2;
pub const TVM_ENSUREVISIBLE: UINT = TV_FIRST + 20;
pub const TVM_SETITEMHEIGHT: UINT = TV_FIRST + 27;
pub const TVM_SETINDENT: UINT = TV_FIRST + 7;
pub const TVM_GETITEMRECT: UINT = TV_FIRST + 4;
/// Удаление узла. Чтобы очистить всё дерево: `lParam = TVI_ROOT`.
pub const TVM_DELETEITEM: UINT = TV_FIRST + 1;
/// Для `TVM_GETNEXTITEM` — текущий выбранный элемент.
pub const TVGN_CARET: u32 = 0x0009;

pub const TVE_COLLAPSE: WPARAM = 0x0001;
pub const TVE_EXPAND: WPARAM = 0x0002;
pub const TVIF_STATE: u32 = 0x0008;
pub const TVIS_EXPANDED: u32 = 0x0020;

pub const NM_CLICK: i32 = NM_FIRST - 2;
pub const NM_CUSTOMDRAW: i32 = NM_FIRST - 12;

pub const CDDS_PREPAINT: u32 = 0x00000001;
pub const CDDS_ITEM: u32 = 0x00010000;
pub const CDDS_ITEMPREPAINT: u32 = CDDS_ITEM | CDDS_PREPAINT;
pub const CDDS_ITEMPOSTPAINT: u32 = CDDS_ITEM | 0x00000002;
pub const CDRF_DODEFAULT: LRESULT = 0x00000000;
pub const CDRF_NEWFONT: LRESULT = 0x00000002;
pub const CDRF_NOTIFYPOSTPAINT: LRESULT = 0x00000010;
pub const CDRF_NOTIFYITEMDRAW: LRESULT = 0x00000020;
pub const CDIS_SELECTED: u32 = 0x0001;

pub const ODS_SELECTED: u32 = 0x0001;
pub const ODS_DISABLED: u32 = 0x0004;
pub const ODS_FOCUS: u32 = 0x0010;
pub const ODS_HOTLIGHT: u32 = 0x0040;

pub const DT_LEFT: u32 = 0x0000;
pub const DT_CENTER: u32 = 0x0001;
pub const DT_RIGHT: u32 = 0x0002;
pub const DT_VCENTER: u32 = 0x0004;
pub const DT_SINGLELINE: u32 = 0x0020;
pub const DT_NOPREFIX: u32 = 0x0800;
pub const DT_END_ELLIPSIS: u32 = 0x8000;

pub const TRANSPARENT: i32 = 1;
pub const PS_SOLID: i32 = 0;
pub const NULL_PEN: i32 = 8;
pub const LOGPIXELSY: i32 = 90;
pub const SM_CXSCREEN: i32 = 0;
pub const SM_CYSCREEN: i32 = 1;
pub const CLEARTYPE_QUALITY: u32 = 5;
pub const CF_UNICODETEXT: u32 = 13;
pub const GMEM_MOVEABLE: u32 = 0x0002;
pub const RDW_INVALIDATE: u32 = 0x0001;
pub const RDW_ERASE: u32 = 0x0004;
pub const RDW_ALLCHILDREN: u32 = 0x0080;

pub const NM_FIRST: i32 = 0;
/// `TVN_FIRST` from commctrl.h (0U-400U)
pub const TVN_FIRST: i32 = -400;
pub const TVN_SELCHANGEDA: i32 = TVN_FIRST - 1;
pub const TVN_SELCHANGEDW: i32 = TVN_FIRST - 2;
pub const TVN_KEYDOWN: i32 = TVN_FIRST - 12;

pub const ICC_TREEVIEW_CLASSES: u32 = 0x00000200;
pub const ICC_STANDARD_CLASSES: u32 = 0x00004000;

pub const DEFAULT_CHARSET: u32 = 1;
pub const FW_NORMAL: i32 = 400;

pub const IDI_APPLICATION: *const u16 = 32512 as *const u16;
pub const IDC_ARROW: *const u16 = 32512 as *const u16;
pub const COLOR_WINDOW: i32 = 5;

pub const GWLP_WNDPROC: i32 = -4;
pub const GWLP_USERDATA: i32 = -21;

pub const MB_OK: u32 = 0;
pub const MB_YESNO: u32 = 0x00000004;
pub const MB_ICONINFORMATION: u32 = 0x00000040;
pub const MB_ICONWARNING: u32 = 0x00000030;
pub const MB_ICONERROR: u32 = 0x00000010;
pub const IDYES: i32 = 6;

#[repr(C)]
pub struct WNDCLASSEXW {
    pub cbSize: u32,
    pub style: u32,
    pub lpfnWndProc: Option<unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT>,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HINSTANCE,
    pub hIcon: isize,
    pub hCursor: isize,
    pub hbrBackground: isize,
    pub lpszMenuName: *const u16,
    pub lpszClassName: *const u16,
    pub hIconSm: isize,
}

#[repr(C)]
pub struct INITCOMMONCONTROLSEX {
    pub dwSize: u32,
    pub dwICC: u32,
}

#[repr(C)]
pub struct TVINSERTSTRUCTW {
    pub hParent: isize,
    pub hInsertAfter: isize,
    pub item: TVITEMW,
}

#[repr(C)]
pub struct TVITEMW {
    pub mask: u32,
    pub hItem: isize,
    pub state: u32,
    pub stateMask: u32,
    pub pszText: *mut u16,
    pub cchTextMax: i32,
    pub iImage: i32,
    pub iSelectedImage: i32,
    pub cChildren: i32,
    pub lParam: LPARAM,
}

pub const TVIF_TEXT: u32 = 0x0001;
pub const TVIF_PARAM: u32 = 0x0004;
pub const TVIF_CHILDREN: u32 = 0x0040;

pub const TVI_ROOT: isize = -0x10000;
pub const TVI_LAST: isize = -0x0FFFF;

/// Как в Win32 на x64: hwnd(8) + id(8) + code(4) + pad(4) = 24.
#[repr(C)]
pub struct NMHDR {
    pub hwndFrom: HWND,
    pub idFrom: usize,
    pub code: UINT,
    pub _pad: u32,
}

#[repr(C)]
pub struct NMTREEVIEWW {
    pub hdr: NMHDR,
    pub action: u32,
    pub itemOld: TVITEMW,
    pub itemNew: TVITEMW,
    pub ptDrag: POINT,
}

#[repr(C)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
pub struct TVHITTESTINFO {
    pub pt: POINT,
    pub flags: u32,
    pub hItem: isize,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
pub struct MINMAXINFO {
    pub ptReserved: POINT,
    pub ptMaxSize: POINT,
    pub ptMaxPosition: POINT,
    pub ptMinTrackSize: POINT,
    pub ptMaxTrackSize: POINT,
}

#[repr(C)]
pub struct NMCUSTOMDRAW {
    pub hdr: NMHDR,
    pub dwDrawStage: u32,
    pub hdc: isize,
    pub rc: RECT,
    pub dwItemSpec: usize,
    pub uItemState: u32,
    pub lItemlParam: LPARAM,
}

#[repr(C)]
pub struct NMTVCUSTOMDRAW {
    pub nmcd: NMCUSTOMDRAW,
    pub clrText: u32,
    pub clrTextBk: u32,
    pub iLevel: i32,
}

#[repr(C)]
pub struct DRAWITEMSTRUCT {
    pub CtlType: u32,
    pub CtlID: u32,
    pub itemID: u32,
    pub itemAction: u32,
    pub itemState: u32,
    pub hwndItem: HWND,
    pub hDC: isize,
    pub rcItem: RECT,
    pub itemData: usize,
}

#[repr(C)]
pub struct PAINTSTRUCT {
    pub hdc: isize,
    pub fErase: BOOL,
    pub rcPaint: RECT,
    pub fRestore: BOOL,
    pub fIncUpdate: BOOL,
    pub rgbReserved: [u8; 32],
}

pub type SubclassProc = unsafe extern "system" fn(
    hwnd: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
    id: usize,
    ref_data: usize,
) -> LRESULT;

#[link(name = "comctl32")]
extern "system" {
    pub fn SetWindowSubclass(
        hwnd: HWND,
        pfn: SubclassProc,
        id: usize,
        ref_data: usize,
    ) -> BOOL;
    pub fn DefSubclassProc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT;
}

#[link(name = "user32")]
extern "system" {
    pub fn PostMessageW(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> BOOL;
    pub fn RegisterClassExW(lp: *const WNDCLASSEXW) -> u16;
    pub fn CreateWindowExW(
        ex: u32,
        class: *const u16,
        title: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: HWND,
        menu: HMENU,
        instance: HINSTANCE,
        param: *mut c_void,
    ) -> HWND;
    pub fn DefWindowProcW(hwnd: HWND, msg: UINT, w: WPARAM, l: LPARAM) -> LRESULT;
    pub fn GetMessageW(msg: *mut MSG, hwnd: HWND, min: UINT, max: UINT) -> BOOL;
    pub fn TranslateMessage(msg: *const MSG) -> BOOL;
    pub fn DispatchMessageW(msg: *const MSG) -> LRESULT;
    pub fn PostQuitMessage(exit: i32);
    pub fn ShowWindow(hwnd: HWND, cmd: i32) -> BOOL;
    pub fn UpdateWindow(hwnd: HWND) -> BOOL;
    pub fn SetWindowTextW(hwnd: HWND, text: *const u16);
    pub fn GetClientRect(hwnd: HWND, rect: *mut RECT) -> BOOL;
    pub fn MoveWindow(hwnd: HWND, x: i32, y: i32, w: i32, h: i32, repaint: BOOL) -> BOOL;
    pub fn SetWindowPos(
        hwnd: HWND,
        hwnd_insert_after: HWND,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        flags: u32,
    ) -> BOOL;
    pub fn SendMessageW(hwnd: HWND, msg: UINT, w: WPARAM, l: LPARAM) -> LRESULT;
    pub fn SetWindowLongPtrW(hwnd: HWND, index: i32, val: isize) -> isize;
    pub fn GetWindowLongPtrW(hwnd: HWND, index: i32) -> isize;
    pub fn CallWindowProcW(
        prev: isize,
        hwnd: HWND,
        msg: UINT,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT;
    pub fn GetParent(hwnd: HWND) -> HWND;
    pub fn MessageBoxW(hwnd: HWND, text: *const u16, caption: *const u16, typ: u32) -> i32;
    pub fn LoadCursorW(instance: HINSTANCE, name: *const u16) -> isize;
    pub fn GetStockObject(obj: i32) -> isize;
    pub fn BeginPaint(hwnd: HWND, ps: *mut PAINTSTRUCT) -> isize;
    pub fn EndPaint(hwnd: HWND, ps: *const PAINTSTRUCT) -> BOOL;
    pub fn FillRect(hdc: isize, rect: *const RECT, brush: isize) -> i32;
    pub fn DrawTextW(hdc: isize, text: *const u16, count: i32, rect: *mut RECT, format: u32) -> i32;
    pub fn InvalidateRect(hwnd: HWND, rect: *const RECT, erase: BOOL) -> BOOL;
    pub fn RedrawWindow(hwnd: HWND, rect: *const RECT, rgn: isize, flags: u32) -> BOOL;
    pub fn GetWindowTextLengthW(hwnd: HWND) -> i32;
    pub fn GetWindowTextW(hwnd: HWND, buf: *mut u16, max: i32) -> i32;
    pub fn SetFocus(hwnd: HWND) -> HWND;
    pub fn GetSystemMetrics(index: i32) -> i32;
    pub fn GetKeyState(vk: i32) -> i16;
    pub fn GetDC(hwnd: HWND) -> isize;
    pub fn ReleaseDC(hwnd: HWND, hdc: isize) -> i32;
    pub fn OpenClipboard(hwnd: HWND) -> BOOL;
    pub fn EmptyClipboard() -> BOOL;
    pub fn SetClipboardData(format: u32, mem: isize) -> isize;
    pub fn CloseClipboard() -> BOOL;
    pub fn EnableWindow(hwnd: HWND, enable: BOOL) -> BOOL;
}

#[link(name = "uxtheme")]
extern "system" {
    pub fn SetWindowTheme(hwnd: HWND, sub_app_name: *const u16, sub_id_list: *const u16) -> i32;
}

#[link(name = "comctl32")]
extern "system" {
    pub fn InitCommonControlsEx(ic: *const INITCOMMONCONTROLSEX) -> BOOL;
}

#[link(name = "kernel32")]
extern "system" {
    pub fn LoadLibraryW(name: *const u16) -> HINSTANCE;
    pub fn GetLastError() -> u32;
    pub fn GlobalAlloc(flags: u32, bytes: usize) -> isize;
    pub fn GlobalLock(mem: isize) -> *mut c_void;
    pub fn GlobalUnlock(mem: isize) -> BOOL;
}

#[link(name = "comdlg32")]
extern "system" {
    pub fn GetOpenFileNameW(p: *mut OPENFILENAMEW) -> BOOL;
    pub fn GetSaveFileNameW(p: *mut OPENFILENAMEW) -> BOOL;
}

pub const OFN_OVERWRITEPROMPT: u32 = 0x00000002;
pub const OFN_PATHMUSTEXIST: u32 = 0x00000800;
pub const OFN_FILEMUSTEXIST: u32 = 0x00001000;
pub const OFN_HIDEREADONLY: u32 = 0x00000004;
pub const OFN_EXPLORER: u32 = 0x00080000;

#[repr(C)]
pub struct OPENFILENAMEW {
    pub lStructSize: u32,
    pub hwndOwner: HWND,
    pub hInstance: HINSTANCE,
    pub lpstrFilter: *const u16,
    pub lpstrCustomFilter: *mut u16,
    pub nMaxCustFilter: u32,
    pub nFilterIndex: u32,
    pub lpstrFile: *mut u16,
    pub nMaxFile: u32,
    pub lpstrFileTitle: *mut u16,
    pub nMaxFileTitle: u32,
    pub lpstrInitialDir: *const u16,
    pub lpstrTitle: *const u16,
    pub Flags: u32,
    pub nFileOffset: u16,
    pub nFileExtension: u16,
    pub lpstrDefExt: *const u16,
    pub lCustData: isize,
    pub lpfnHook: *mut c_void,
    pub lpTemplateName: *const u16,
    pub pvReserved: *mut c_void,
    pub dwReserved: u32,
    pub FlagsEx: u32,
}

#[link(name = "gdi32")]
extern "system" {
    pub fn CreateFontW(
        h: i32,
        w: i32,
        escapement: i32,
        orientation: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strike: u32,
        charset: u32,
        out: u32,
        clip: u32,
        quality: u32,
        pitch: u32,
        face: *const u16,
    ) -> HFONT;
    pub fn DeleteObject(obj: isize) -> BOOL;
    pub fn CreateSolidBrush(color: u32) -> isize;
    pub fn CreatePen(style: i32, width: i32, color: u32) -> isize;
    pub fn SelectObject(hdc: isize, obj: isize) -> isize;
    pub fn SetTextColor(hdc: isize, color: u32) -> u32;
    pub fn SetBkColor(hdc: isize, color: u32) -> u32;
    pub fn SetBkMode(hdc: isize, mode: i32) -> i32;
    pub fn RoundRect(hdc: isize, left: i32, top: i32, right: i32, bottom: i32, w: i32, h: i32) -> BOOL;
    pub fn Ellipse(hdc: isize, left: i32, top: i32, right: i32, bottom: i32) -> BOOL;
    pub fn GetDeviceCaps(hdc: isize, index: i32) -> i32;
}

#[repr(C)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: UINT,
    pub wParam: WPARAM,
    pub lParam: LPARAM,
    pub time: u32,
    pub pt: POINT,
}

pub const SW_SHOW: i32 = 5;
pub const HWND_TOP: HWND = 0;
pub const SWP_NOMOVE: u32 = 0x0002;
pub const SWP_NOSIZE: u32 = 0x0001;
pub const SWP_NOACTIVATE: u32 = 0x0010;
pub const WM_SETFONT: UINT = 0x0030;

pub const WC_TREEVIEWW: &str = "SysTreeView32";
pub const WC_EDITW: &str = "Edit";
pub const WC_BUTTONW: &str = "Button";
pub const WC_STATICW: &str = "Static";
