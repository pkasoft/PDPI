use std::ptr::{null, null_mut};

use crate::backend::{
    Backend, ServiceState, PAYLOAD_GOODBYEDPI, PAYLOAD_WINDIVERT_DLL, PAYLOAD_WINDIVERT_SYS,
    PROFILES,
};
use crate::win32::*;

// VS Code Dark+ renk paleti
const COL_ACTIVITY_BG: COLORREF = rgb(51, 51, 51);
const COL_SIDEBAR_BG: COLORREF = rgb(37, 37, 38);
const COL_EDITOR_BG: COLORREF = rgb(30, 30, 30);
const COL_CARD_BG: COLORREF = rgb(37, 37, 38);
const COL_CARD_BORDER: COLORREF = rgb(60, 60, 60);
const COL_DIVIDER: COLORREF = rgb(45, 45, 48);
const COL_TAB_ACTIVE_BG: COLORREF = rgb(30, 30, 30);
const COL_TAB_BAR_BG: COLORREF = rgb(37, 37, 38);
const COL_HOVER: COLORREF = rgb(42, 45, 46);
const COL_SELECTED: COLORREF = rgb(55, 55, 61);
const COL_INPUT_BG: COLORREF = rgb(60, 60, 60);
const COL_TEXT: COLORREF = rgb(204, 204, 204);
const COL_TEXT_BRIGHT: COLORREF = rgb(255, 255, 255);
const COL_TEXT_MUTED: COLORREF = rgb(133, 133, 133);
const COL_ACCENT: COLORREF = rgb(0, 122, 204);
const COL_ACCENT_HOVER: COLORREF = rgb(17, 119, 187);
const COL_GREEN: COLORREF = rgb(22, 130, 93);
const COL_GREEN_HOVER: COLORREF = rgb(28, 156, 112);
const COL_GREEN_TEXT: COLORREF = rgb(78, 201, 176);
const COL_AMBER: COLORREF = rgb(184, 134, 11);
const COL_AMBER_TEXT: COLORREF = rgb(220, 220, 170);
const COL_RED: COLORREF = rgb(161, 38, 13);
const COL_RED_HOVER: COLORREF = rgb(197, 48, 18);
const COL_RED_TEXT: COLORREF = rgb(241, 76, 76);
const COL_BTN_SEC: COLORREF = rgb(58, 61, 65);
const COL_BTN_SEC_HOVER: COLORREF = rgb(72, 75, 80);

const ID_ARGS_EDIT: usize = 101;
const TIMER_REFRESH: usize = 1;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ActivityTab {
    Profiles,
    Service,
    About,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum HitId {
    None,
    Activity(usize),
    SidebarToggle,
    ProfileItem(usize),
    Tab(usize),
    BtnInstallService,
    BtnToggleService,
    BtnRemoveService,
    BtnToggleProcess,
    BtnRefresh,
    BtnElevate,
    BtnClearLogs,
    BtnCopyArgs,
}

#[derive(Clone)]
struct HitBox {
    rect: RECT,
    id: HitId,
    hand: bool,
}

pub struct AppState {
    pub hwnd: HWND,
    pub edit_hwnd: HWND,
    pub backend: Backend,
    pub is_admin: bool,
    active_tab: ActivityTab,
    sidebar_open: bool,
    selected_profile: usize,
    custom_args: String,
    hovered: HitId,
    hitboxes: Vec<HitBox>,
    term_scroll: usize,
    dpi: f32,
    width: i32,
    height: i32,
    font_ui: HFONT,
    font_ui_bold: HFONT,
    font_title: HFONT,
    font_small: HFONT,
    font_mono: HFONT,
    brush_input: HBRUSH,
}

impl AppState {
    pub fn new(hwnd: HWND) -> Self {
        let dpi = get_window_dpi(hwnd) as f32;
        let dpi = if dpi > 0.0 { dpi / 96.0 } else { 1.0 };

        let mut s = Self {
            hwnd,
            edit_hwnd: null_mut(),
            backend: Backend::new(),
            is_admin: is_admin(),
            active_tab: ActivityTab::Profiles,
            sidebar_open: true,
            selected_profile: 0,
            custom_args: PROFILES[0].args.to_string(),
            hovered: HitId::None,
            hitboxes: Vec::new(),
            term_scroll: 0,
            dpi,
            width: 920,
            height: 600,
            font_ui: null_mut(),
            font_ui_bold: null_mut(),
            font_title: null_mut(),
            font_small: null_mut(),
            font_mono: null_mut(),
            brush_input: unsafe { CreateSolidBrush(COL_INPUT_BG) },
        };
        s.rebuild_fonts();
        s
    }

    fn s(&self, px: i32) -> i32 {
        ((px as f32) * self.dpi).round() as i32
    }

    fn rebuild_fonts(&mut self) {
        unsafe {
            for f in [
                self.font_ui,
                self.font_ui_bold,
                self.font_title,
                self.font_small,
                self.font_mono,
            ] {
                if !f.is_null() {
                    DeleteObject(f);
                }
            }
            let segoe = to_wide("Segoe UI");
            let consolas = to_wide("Consolas");
            self.font_ui = CreateFontW(
                -self.s(13), 0, 0, 0, FW_NORMAL, 0, 0, 0,
                DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, DEFAULT_PITCH,
                segoe.as_ptr(),
            );
            self.font_ui_bold = CreateFontW(
                -self.s(13), 0, 0, 0, FW_SEMIBOLD, 0, 0, 0,
                DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, DEFAULT_PITCH,
                segoe.as_ptr(),
            );
            self.font_title = CreateFontW(
                -self.s(17), 0, 0, 0, FW_SEMIBOLD, 0, 0, 0,
                DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, DEFAULT_PITCH,
                segoe.as_ptr(),
            );
            self.font_small = CreateFontW(
                -self.s(11), 0, 0, 0, FW_NORMAL, 0, 0, 0,
                DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, DEFAULT_PITCH,
                segoe.as_ptr(),
            );
            self.font_mono = CreateFontW(
                -self.s(12), 0, 0, 0, FW_NORMAL, 0, 0, 0,
                DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, DEFAULT_PITCH,
                consolas.as_ptr(),
            );
            if !self.edit_hwnd.is_null() {
                SendMessageW(self.edit_hwnd, WM_SETFONT, self.font_mono as WPARAM, 1);
            }
        }
    }

    pub fn create_children(&mut self) {
        let class = to_wide("EDIT");
        let text = to_wide(&self.custom_args);
        unsafe {
            let hinst = GetModuleHandleW(null());
            self.edit_hwnd = CreateWindowExW(
                0,
                class.as_ptr(),
                text.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_AUTOHSCROLL,
                0,
                0,
                100,
                24,
                self.hwnd,
                ID_ARGS_EDIT as HMENU,
                hinst,
                null_mut(),
            );
            SendMessageW(self.edit_hwnd, WM_SETFONT, self.font_mono as WPARAM, 1);
            let orig = SetWindowLongPtrW(self.edit_hwnd, GWLP_WNDPROC, edit_subclass_proc as isize);
            SetWindowLongPtrW(self.edit_hwnd, GWLP_USERDATA, orig);
        }
        self.layout_children();
    }

    pub fn layout_children(&mut self) {
        if self.edit_hwnd.is_null() {
            return;
        }
        let act_w = self.s(48);
        let side_w = if self.sidebar_open && self.width >= self.s(740) {
            self.s(210)
        } else {
            0
        };
        let ed_x = act_w + side_w;
        let ed_w = (self.width - ed_x).max(self.s(200));
        let tab_h = self.s(34);
        let pad = self.s(18);

        if self.active_tab == ActivityTab::Profiles {
            let copy_w = self.s(78);
            let box_x = ed_x + pad + self.s(14);
            let box_y = tab_h + pad + self.s(92) + self.s(40);
            let box_w = (ed_w - pad * 2 - self.s(36) - copy_w).max(self.s(100));
            let box_h = self.s(22);
            unsafe {
                ShowWindow(self.edit_hwnd, SW_SHOW);
                MoveWindow(self.edit_hwnd, box_x, box_y, box_w, box_h, TRUE);
            }
        } else {
            unsafe {
                ShowWindow(self.edit_hwnd, 0);
            }
        }
    }

    fn sync_args_from_edit(&mut self) {
        if self.edit_hwnd.is_null() {
            return;
        }
        unsafe {
            let len = GetWindowTextLengthW(self.edit_hwnd);
            if len >= 0 {
                let mut buf = vec![0u16; (len + 1) as usize];
                GetWindowTextW(self.edit_hwnd, buf.as_mut_ptr(), len + 1);
                self.custom_args = from_wide(&buf);
            }
        }
    }

    fn set_edit_text(&mut self, text: &str) {
        self.custom_args = text.to_string();
        if !self.edit_hwnd.is_null() {
            let w = to_wide(text);
            unsafe {
                SetWindowTextW(self.edit_hwnd, w.as_ptr());
            }
        }
    }

    fn require_admin_or_prompt(&mut self) -> bool {
        if self.is_admin {
            return true;
        }
        self.backend.log("Yönetici izni gerekiyor.");
        let msg = to_wide(
            "Bu işlem için Yönetici (UAC) izni gerekiyor.\n\nPDPI yönetici olarak yeniden başlatılsın mı?",
        );
        let title = to_wide("PDPI — Yönetici İzni");
        let res = unsafe { MessageBoxW(self.hwnd, msg.as_ptr(), title.as_ptr(), 0x24) };
        if res == 6 {
            if relaunch_as_admin() {
                unsafe { PostQuitMessage(0) };
            } else {
                self.backend.log("Yönetici izni iptal edildi.");
            }
        }
        false
    }

    pub fn handle_click(&mut self, x: i32, y: i32) {
        let hit = self
            .hitboxes
            .iter()
            .rev()
            .find(|hb| pt_in_rect(x, y, &hb.rect))
            .map(|hb| hb.id)
            .unwrap_or(HitId::None);

        match hit {
            HitId::Activity(idx) => {
                let target = match idx {
                    0 => ActivityTab::Profiles,
                    1 => ActivityTab::Service,
                    _ => ActivityTab::About,
                };
                if self.active_tab == target && target == ActivityTab::Profiles {
                    self.sidebar_open = !self.sidebar_open;
                } else {
                    self.active_tab = target;
                    if target == ActivityTab::Profiles {
                        self.sidebar_open = true;
                    }
                }
                self.layout_children();
            }
            HitId::SidebarToggle => {
                self.sidebar_open = !self.sidebar_open;
                self.layout_children();
            }
            HitId::Tab(idx) => {
                self.active_tab = match idx {
                    0 => ActivityTab::Profiles,
                    1 => ActivityTab::Service,
                    _ => ActivityTab::About,
                };
                self.layout_children();
            }
            HitId::ProfileItem(idx) => {
                if idx < PROFILES.len() {
                    self.selected_profile = idx;
                    if PROFILES[idx].id != "custom" {
                        self.set_edit_text(PROFILES[idx].args);
                    }
                    self.backend.log(&format!("Profil: {}", PROFILES[idx].name));
                }
            }
            HitId::BtnInstallService => {
                if self.require_admin_or_prompt() {
                    self.sync_args_from_edit();
                    let args = self.custom_args.clone();
                    if let Err(e) = self.backend.install_service(&args) {
                        self.backend.log(&format!("HATA: {}", e));
                    }
                    self.term_scroll = 0;
                }
            }
            HitId::BtnToggleService => {
                if self.require_admin_or_prompt() {
                    let res = match self.backend.service_state {
                        ServiceState::Running => self.backend.stop_service(),
                        ServiceState::Stopped => self.backend.start_service(),
                        _ => {
                            self.sync_args_from_edit();
                            let args = self.custom_args.clone();
                            self.backend.install_service(&args)
                        }
                    };
                    if let Err(e) = res {
                        self.backend.log(&format!("HATA: {}", e));
                    }
                    self.term_scroll = 0;
                }
            }
            HitId::BtnRemoveService => {
                if self.require_admin_or_prompt() {
                    if let Err(e) = self.backend.remove_service() {
                        self.backend.log(&format!("HATA: {}", e));
                    }
                    self.term_scroll = 0;
                }
            }
            HitId::BtnToggleProcess => {
                if self.require_admin_or_prompt() {
                    if self.backend.is_process_running() {
                        if let Err(e) = self.backend.stop_process() {
                            self.backend.log(&format!("HATA: {}", e));
                        }
                    } else {
                        self.sync_args_from_edit();
                        let args = self.custom_args.clone();
                        if let Err(e) = self.backend.start_process(&args) {
                            self.backend.log(&format!("HATA: {}", e));
                        }
                    }
                    self.term_scroll = 0;
                }
            }
            HitId::BtnRefresh => {
                self.backend.refresh_service_status();
                self.backend.log("Durum yenilendi.");
            }
            HitId::BtnElevate => {
                if !self.is_admin {
                    if relaunch_as_admin() {
                        unsafe { PostQuitMessage(0) };
                    } else {
                        self.backend.log("Yönetici izni iptal edildi.");
                    }
                }
            }
            HitId::BtnClearLogs => {
                self.backend.clear_logs();
                self.term_scroll = 0;
            }
            HitId::BtnCopyArgs => {
                self.sync_args_from_edit();
                if copy_to_clipboard(self.hwnd, &self.custom_args) {
                    self.backend.log("Parametreler panoya kopyalandı.");
                } else {
                    self.backend.log("HATA: Panoya kopyalanamadı.");
                }
            }
            HitId::None => {}
        }
        self.invalidate();
    }

    pub fn handle_mouse_move(&mut self, x: i32, y: i32) {
        let hit = self
            .hitboxes
            .iter()
            .rev()
            .find(|hb| pt_in_rect(x, y, &hb.rect))
            .map(|hb| hb.id)
            .unwrap_or(HitId::None);

        if hit != self.hovered {
            self.hovered = hit;
            self.invalidate();
        }
    }

    pub fn cursor_is_hand(&self) -> bool {
        self.hitboxes
            .iter()
            .rev()
            .find(|hb| hb.id == self.hovered)
            .map(|hb| hb.hand)
            .unwrap_or(false)
    }

    pub fn handle_wheel(&mut self, delta: i16) {
        let total = self.backend.get_logs().len();
        if delta > 0 {
            if self.term_scroll + 2 < total {
                self.term_scroll += 2;
            }
        } else if self.term_scroll > 0 {
            self.term_scroll = self.term_scroll.saturating_sub(2);
        }
        self.invalidate();
    }

    pub fn invalidate(&self) {
        unsafe {
            InvalidateRect(self.hwnd, null(), FALSE);
        }
    }

    pub fn paint(&mut self, hdc_win: HDC) {
        let w = self.width.max(1);
        let h = self.height.max(1);
        self.hitboxes.clear();

        unsafe {
            let mem_dc = CreateCompatibleDC(hdc_win);
            let bmp = CreateCompatibleBitmap(hdc_win, w, h);
            let old_bmp = SelectObject(mem_dc, bmp);
            SetBkMode(mem_dc, TRANSPARENT);

            let act_w = self.s(48);
            let side_w = if self.sidebar_open && w >= self.s(740) {
                self.s(210)
            } else {
                0
            };
            let status_h = self.s(24);
            let term_h = self.s(145).min((h - self.s(240)).max(self.s(85)));
            let content_h = (h - status_h).max(self.s(100));
            let ed_x = act_w + side_w;
            let ed_w = (w - ed_x).max(self.s(200));
            let ed_h = (content_h - term_h).max(self.s(160));
            let tab_h = self.s(34);

            // 1. Etkinlik Çubuğu
            fill_rect_col(mem_dc, rect(0, 0, act_w, content_h), COL_ACTIVITY_BG);
            self.draw_activity_bar(mem_dc, act_w);

            // 2. Kenar Çubuğu
            if side_w > 0 {
                fill_rect_col(mem_dc, rect(act_w, 0, act_w + side_w, content_h), COL_SIDEBAR_BG);
                fill_rect_col(
                    mem_dc,
                    rect(act_w + side_w - 1, 0, act_w + side_w, content_h),
                    COL_DIVIDER,
                );
                self.draw_sidebar(mem_dc, act_w, side_w);
            }

            // 3. Ana Alan
            fill_rect_col(mem_dc, rect(ed_x, 0, w, ed_h), COL_EDITOR_BG);
            self.draw_tab_bar(mem_dc, ed_x, ed_w, tab_h);

            match self.active_tab {
                ActivityTab::Profiles => {
                    self.draw_profiles_editor(mem_dc, ed_x, tab_h, ed_w, ed_h - tab_h);
                }
                ActivityTab::Service => {
                    self.draw_service_editor(mem_dc, ed_x, tab_h, ed_w, ed_h - tab_h);
                }
                ActivityTab::About => {
                    self.draw_about_editor(mem_dc, ed_x, tab_h, ed_w, ed_h - tab_h);
                }
            }

            // 4. Konsol Paneli
            self.draw_terminal(mem_dc, ed_x, ed_h, ed_w, term_h);

            // 5. Durum Çubuğu (sadece önemli bilgiler)
            self.draw_status_bar(mem_dc, 0, content_h, w, status_h);

            BitBlt(hdc_win, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);
            SelectObject(mem_dc, old_bmp);
            DeleteObject(bmp);
            DeleteDC(mem_dc);
        }
    }

    fn draw_activity_bar(&mut self, hdc: HDC, act_w: i32) {
        let items = [("≡", 0, ActivityTab::Profiles), ("⚙", 1, ActivityTab::Service), ("ⓘ", 2, ActivityTab::About)];
        let item_h = self.s(48);
        for (idx, (glyph, id_idx, tab)) in items.iter().enumerate() {
            let y0 = (idx as i32) * item_h;
            let r = rect(0, y0, act_w, y0 + item_h);
            let active = self.active_tab == *tab;
            let hovered = self.hovered == HitId::Activity(*id_idx);

            if active {
                fill_rect_col(hdc, rect(0, y0 + self.s(8), self.s(2), y0 + item_h - self.s(8)), COL_ACCENT);
            } else if hovered {
                fill_rect_col(hdc, r, COL_HOVER);
            }

            let col = if active || hovered {
                COL_TEXT_BRIGHT
            } else {
                COL_TEXT_MUTED
            };
            draw_text(
                hdc,
                glyph,
                r,
                self.font_title,
                col,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
            self.hitboxes.push(HitBox {
                rect: r,
                id: HitId::Activity(*id_idx),
                hand: true,
            });
        }
    }

    fn draw_sidebar(&mut self, hdc: HDC, x: i32, w: i32) {
        let hdr_r = rect(x + self.s(14), self.s(10), x + w - self.s(10), self.s(30));
        draw_text(
            hdc,
            "PROFİLLER",
            hdr_r,
            self.font_small,
            COL_TEXT_MUTED,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );

        let row_h = self.s(30);
        let mut y = self.s(38);
        for (idx, prof) in PROFILES.iter().enumerate() {
            let r = rect(x + 1, y, x + w - 2, y + row_h);
            let selected = self.selected_profile == idx;
            let hovered = self.hovered == HitId::ProfileItem(idx);
            if selected {
                fill_rect_col(hdc, r, COL_SELECTED);
                fill_rect_col(hdc, rect(x + 1, y, x + self.s(3), y + row_h), COL_ACCENT);
            } else if hovered {
                fill_rect_col(hdc, r, COL_HOVER);
            }

            let label_r = rect(x + self.s(16), y, x + w - self.s(58), y + row_h);
            draw_text(
                hdc,
                prof.name,
                label_r,
                self.font_ui,
                if selected { COL_TEXT_BRIGHT } else { COL_TEXT },
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );

            let tag_r = rect(x + w - self.s(58), y, x + w - self.s(10), y + row_h);
            draw_text(
                hdc,
                prof.tag,
                tag_r,
                self.font_small,
                if selected { COL_GREEN_TEXT } else { COL_TEXT_MUTED },
                DT_RIGHT | DT_VCENTER | DT_SINGLELINE,
            );

            self.hitboxes.push(HitBox {
                rect: r,
                id: HitId::ProfileItem(idx),
                hand: true,
            });
            y += row_h;
        }
    }

    fn draw_tab_bar(&mut self, hdc: HDC, x: i32, w: i32, tab_h: i32) {
        fill_rect_col(hdc, rect(x, 0, x + w, tab_h), COL_TAB_BAR_BG);
        fill_rect_col(hdc, rect(x, tab_h - 1, x + w, tab_h), COL_DIVIDER);

        let tabs = [
            ("Kontrol", ActivityTab::Profiles, 0),
            ("Servis", ActivityTab::Service, 1),
            ("Hakkında", ActivityTab::About, 2),
        ];

        let mut tx = x;
        for (title, tab, idx) in tabs {
            let tw = self.s(110);
            let r = rect(tx, 0, tx + tw, tab_h);
            let active = self.active_tab == tab;
            let hovered = self.hovered == HitId::Tab(idx);
            if active {
                fill_rect_col(hdc, r, COL_TAB_ACTIVE_BG);
                fill_rect_col(hdc, rect(tx, 0, tx + tw, self.s(2)), COL_ACCENT);
            } else if hovered {
                fill_rect_col(hdc, r, COL_HOVER);
            }
            fill_rect_col(hdc, rect(tx + tw - 1, 0, tx + tw, tab_h), COL_DIVIDER);
            draw_text(
                hdc,
                title,
                r,
                if active { self.font_ui_bold } else { self.font_ui },
                if active { COL_TEXT_BRIGHT } else { COL_TEXT_MUTED },
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
            self.hitboxes.push(HitBox {
                rect: r,
                id: HitId::Tab(idx),
                hand: true,
            });
            tx += tw;
        }
    }

    fn draw_profiles_editor(&mut self, hdc: HDC, x: i32, y: i32, w: i32, h: i32) {
        let pad = self.s(18);
        let cw = (w - pad * 2).max(self.s(180));
        let mut cy = y + pad;

        // Kart 1: Durum
        let card1_h = self.s(78);
        draw_card(hdc, rect(x + pad, cy, x + pad + cw, cy + card1_h), self.s(6));

        let title_r = rect(x + pad + self.s(14), cy + self.s(8), x + pad + cw - self.s(100), cy + self.s(30));
        draw_text(
            hdc,
            "Durum",
            title_r,
            self.font_ui_bold,
            COL_TEXT_BRIGHT,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );

        let refresh_r = rect(x + pad + cw - self.s(84), cy + self.s(8), x + pad + cw - self.s(12), cy + self.s(30));
        self.draw_button(hdc, refresh_r, "Yenile", HitId::BtnRefresh, COL_BTN_SEC, COL_BTN_SEC_HOVER);

        let svc_state = self.backend.service_state;
        let proc_running = self.backend.is_process_running();
        let pill_y = cy + self.s(38);
        let pill_h = self.s(26);
        let pill_w = ((cw - self.s(48)) / 3).max(self.s(90));

        let svc_col = match svc_state {
            ServiceState::Running => COL_GREEN_TEXT,
            ServiceState::Stopped => COL_AMBER_TEXT,
            ServiceState::NotInstalled => COL_TEXT_MUTED,
            _ => COL_RED_TEXT,
        };
        draw_kv_pill(
            hdc,
            rect(x + pad + self.s(14), pill_y, x + pad + self.s(14) + pill_w, pill_y + pill_h),
            "Servis:",
            svc_state.label(),
            svc_col,
            self.font_small,
            self.font_ui_bold,
        );

        let proc_col = if proc_running { COL_GREEN_TEXT } else { COL_TEXT_MUTED };
        draw_kv_pill(
            hdc,
            rect(x + pad + self.s(24) + pill_w, pill_y, x + pad + self.s(24) + pill_w * 2, pill_y + pill_h),
            "İşlem:",
            if proc_running { "AKTİF" } else { "KAPALI" },
            proc_col,
            self.font_small,
            self.font_ui_bold,
        );

        let admin_r = rect(x + pad + self.s(34) + pill_w * 2, pill_y, x + pad + cw - self.s(14), pill_y + pill_h);
        draw_kv_pill(
            hdc,
            admin_r,
            "Yetki:",
            if self.is_admin { "YÖNETİCİ" } else { "YÜKSELT ↗" },
            if self.is_admin { COL_GREEN_TEXT } else { COL_AMBER_TEXT },
            self.font_small,
            self.font_ui_bold,
        );
        if !self.is_admin {
            self.hitboxes.push(HitBox {
                rect: admin_r,
                id: HitId::BtnElevate,
                hand: true,
            });
        }

        cy += card1_h + self.s(14);

        // Kart 2: Profil ve İşlemler
        let prof = &PROFILES[self.selected_profile];
        let card2_h = (y + h - cy - pad).max(self.s(128));
        draw_card(hdc, rect(x + pad, cy, x + pad + cw, cy + card2_h), self.s(6));

        let p_title = format!("Profil: {}", prof.name);
        draw_text(
            hdc,
            &p_title,
            rect(x + pad + self.s(14), cy + self.s(10), x + pad + cw - self.s(14), cy + self.s(30)),
            self.font_ui_bold,
            COL_TEXT_BRIGHT,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );

        let copy_w = self.s(78);
        let box_rect = rect(
            x + pad + self.s(10),
            cy + self.s(36),
            x + pad + cw - self.s(18) - copy_w,
            cy + self.s(66),
        );
        draw_bordered_rect(hdc, box_rect, COL_INPUT_BG, COL_CARD_BORDER, self.s(4));

        let copy_r = rect(
            box_rect.right + self.s(8),
            cy + self.s(36),
            x + pad + cw - self.s(10),
            cy + self.s(66),
        );
        self.draw_button(hdc, copy_r, "Kopyala", HitId::BtnCopyArgs, COL_BTN_SEC, COL_BTN_SEC_HOVER);

        let btn_y = cy + self.s(80);
        let btn_h = self.s(32);
        let gap = self.s(10);
        let btn_w = ((cw - self.s(28) - gap * 3) / 4).max(self.s(80));
        let bx0 = x + pad + self.s(14);

        self.draw_button(
            hdc,
            rect(bx0, btn_y, bx0 + btn_w, btn_y + btn_h),
            "Servis Kur",
            HitId::BtnInstallService,
            COL_ACCENT,
            COL_ACCENT_HOVER,
        );

        let (svc_lbl, svc_bg, svc_hov) = match svc_state {
            ServiceState::Running => ("Servisi Durdur", COL_AMBER, COL_AMBER),
            ServiceState::Stopped => ("Servisi Başlat", COL_GREEN, COL_GREEN_HOVER),
            _ => ("Otomatik Kur", COL_GREEN, COL_GREEN_HOVER),
        };
        self.draw_button(
            hdc,
            rect(bx0 + btn_w + gap, btn_y, bx0 + btn_w * 2 + gap, btn_y + btn_h),
            svc_lbl,
            HitId::BtnToggleService,
            svc_bg,
            svc_hov,
        );

        let (proc_lbl, proc_bg, proc_hov) = if proc_running {
            ("Durdur", COL_AMBER, COL_AMBER)
        } else {
            ("Çalıştır", COL_BTN_SEC, COL_BTN_SEC_HOVER)
        };
        self.draw_button(
            hdc,
            rect(bx0 + (btn_w + gap) * 2, btn_y, bx0 + btn_w * 3 + gap * 2, btn_y + btn_h),
            proc_lbl,
            HitId::BtnToggleProcess,
            proc_bg,
            proc_hov,
        );

        self.draw_button(
            hdc,
            rect(bx0 + (btn_w + gap) * 3, btn_y, x + pad + cw - self.s(14), btn_y + btn_h),
            "Servisi Kaldır",
            HitId::BtnRemoveService,
            COL_RED,
            COL_RED_HOVER,
        );
    }

    fn draw_service_editor(&mut self, hdc: HDC, x: i32, y: i32, w: i32, h: i32) {
        let pad = self.s(18);
        let cw = (w - pad * 2).max(self.s(180));
        let card_h = (h - pad * 2).max(self.s(180));
        draw_card(hdc, rect(x + pad, y + pad, x + pad + cw, y + pad + card_h), self.s(6));

        let ix = x + pad + self.s(16);
        let iw = cw - self.s(32);
        let mut cy = y + pad + self.s(14);

        draw_text(
            hdc,
            "Windows Servisi",
            rect(ix, cy, ix + iw, cy + self.s(26)),
            self.font_title,
            COL_TEXT_BRIGHT,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
        cy += self.s(34);

        let lines = [
            "Servis Adı : GoodbyeDPI".to_string(),
            format!("Durum      : {}", self.backend.service_state.label()),
            "Başlangıç  : Otomatik".to_string(),
            format!("Klasör     : {}", self.backend.install_dir.display()),
            format!(
                "Komut      : {}",
                if self.backend.service_bin_path.is_empty() {
                    "(kurulu değil)".to_string()
                } else {
                    self.backend.service_bin_path.clone()
                }
            ),
        ];

        for line in lines {
            draw_text(
                hdc,
                &line,
                rect(ix, cy, ix + iw, cy + self.s(22)),
                self.font_mono,
                COL_TEXT,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
            cy += self.s(24);
        }

        cy += self.s(14);
        let btn_h = self.s(32);
        let btn_w = self.s(145);
        self.draw_button(
            hdc,
            rect(ix, cy, ix + btn_w, cy + btn_h),
            "Servisi Kur / Güncelle",
            HitId::BtnInstallService,
            COL_ACCENT,
            COL_ACCENT_HOVER,
        );
        self.draw_button(
            hdc,
            rect(ix + btn_w + self.s(10), cy, ix + btn_w * 2 + self.s(10), cy + btn_h),
            "Servisi Kaldır",
            HitId::BtnRemoveService,
            COL_RED,
            COL_RED_HOVER,
        );
    }

    fn draw_about_editor(&mut self, hdc: HDC, x: i32, y: i32, w: i32, h: i32) {
        let pad = self.s(18);
        let cw = (w - pad * 2).max(self.s(180));
        let card_h = (h - pad * 2).max(self.s(180));
        draw_card(hdc, rect(x + pad, y + pad, x + pad + cw, y + pad + card_h), self.s(6));

        let ix = x + pad + self.s(16);
        let iw = cw - self.s(32);
        let mut cy = y + pad + self.s(14);

        draw_text(
            hdc,
            "Gömülü Dosyalar",
            rect(ix, cy, ix + iw, cy + self.s(26)),
            self.font_title,
            COL_TEXT_BRIGHT,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
        cy += self.s(34);

        let total_kb = (PAYLOAD_GOODBYEDPI.len() + PAYLOAD_WINDIVERT_DLL.len() + PAYLOAD_WINDIVERT_SYS.len()) / 1024;
        let info = [
            format!("goodbyedpi.exe  : {} KB", PAYLOAD_GOODBYEDPI.len() / 1024),
            format!("WinDivert.dll   : {} KB", PAYLOAD_WINDIVERT_DLL.len() / 1024),
            format!("WinDivert64.sys : {} KB", PAYLOAD_WINDIVERT_SYS.len() / 1024),
            format!("Toplam Gömülü   : {} KB", total_kb),
            format!("Hedef Klasör    : {}", self.backend.install_dir.display()),
        ];

        for line in info {
            draw_text(
                hdc,
                &line,
                rect(ix, cy, ix + iw, cy + self.s(22)),
                self.font_mono,
                COL_TEXT,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
            cy += self.s(24);
        }
    }

    fn draw_terminal(&mut self, hdc: HDC, x: i32, y: i32, w: i32, h: i32) {
        fill_rect_col(hdc, rect(x, y, x + w, y + h), COL_EDITOR_BG);
        fill_rect_col(hdc, rect(x, y, x + w, y + 1), COL_CARD_BORDER);

        let hdr_h = self.s(26);
        draw_text(
            hdc,
            "KONSOL",
            rect(x + self.s(16), y + 2, x + self.s(120), y + hdr_h),
            self.font_small,
            COL_TEXT_BRIGHT,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
        fill_rect_col(hdc, rect(x + self.s(16), y + hdr_h - 1, x + self.s(72), y + hdr_h), COL_ACCENT);

        let clr_r = rect(x + w - self.s(76), y + self.s(3), x + w - self.s(12), y + hdr_h - self.s(2));
        self.draw_button(hdc, clr_r, "Temizle", HitId::BtnClearLogs, COL_BTN_SEC, COL_BTN_SEC_HOVER);

        let logs = self.backend.get_logs();
        let line_h = self.s(16);
        let body_y = y + hdr_h + self.s(4);
        let body_h = (h - hdr_h - self.s(8)).max(line_h);
        let max_lines = (body_h / line_h).max(1) as usize;

        let total = logs.len();
        let end = total.saturating_sub(self.term_scroll);
        let start = end.saturating_sub(max_lines);

        let mut ly = body_y;
        for line in &logs[start..end] {
            let col = if line.contains("HATA") || line.contains("başarısız") {
                COL_RED_TEXT
            } else if line.contains("başlatıldı") || line.contains("kuruldu") || line.contains("Hazır") {
                COL_GREEN_TEXT
            } else {
                COL_TEXT
            };
            draw_text(
                hdc,
                line,
                rect(x + self.s(16), ly, x + w - self.s(12), ly + line_h),
                self.font_mono,
                col,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
            ly += line_h;
        }
    }

    fn draw_status_bar(&mut self, hdc: HDC, x: i32, y: i32, w: i32, h: i32) {
        let active = self.backend.service_state == ServiceState::Running || self.backend.is_process_running();
        let bg = if active { COL_GREEN } else { COL_ACCENT };
        fill_rect_col(hdc, rect(x, y, x + w, y + h), bg);

        let side_btn = rect(x, y, x + self.s(34), y + h);
        draw_text(
            hdc,
            "◧",
            side_btn,
            self.font_ui_bold,
            COL_TEXT_BRIGHT,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );
        self.hitboxes.push(HitBox {
            rect: side_btn,
            id: HitId::SidebarToggle,
            hand: true,
        });

        let left_txt = if let Some(active_prof) = self.backend.active_service_profile_name() {
            format!("Servis: {} [{}]", self.backend.service_state.label(), active_prof)
        } else if self.backend.is_process_running() {
            format!("İşlem: AKTİF [{}]", PROFILES[self.selected_profile].name)
        } else {
            format!("Servis: {}", self.backend.service_state.label())
        };
        draw_text(
            hdc,
            &left_txt,
            rect(x + self.s(38), y, x + w - self.s(140), y + h),
            self.font_small,
            COL_TEXT_BRIGHT,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );

        let right_txt = if self.is_admin {
            "Yönetici"
        } else {
            "Yönetici Aç ↗"
        };
        let right_r = rect(x + w - self.s(130), y, x + w - self.s(12), y + h);
        draw_text(
            hdc,
            right_txt,
            right_r,
            self.font_small,
            COL_TEXT_BRIGHT,
            DT_RIGHT | DT_VCENTER | DT_SINGLELINE,
        );
        if !self.is_admin {
            self.hitboxes.push(HitBox {
                rect: right_r,
                id: HitId::BtnElevate,
                hand: true,
            });
        }
    }

    fn draw_button(
        &mut self,
        hdc: HDC,
        r: RECT,
        label: &str,
        id: HitId,
        bg: COLORREF,
        hover_bg: COLORREF,
    ) {
        let hovered = self.hovered == id;
        draw_bordered_rect(
            hdc,
            r,
            if hovered { hover_bg } else { bg },
            if hovered { COL_TEXT_MUTED } else { bg },
            self.s(4),
        );
        draw_text(
            hdc,
            label,
            r,
            self.font_ui_bold,
            COL_TEXT_BRIGHT,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
        self.hitboxes.push(HitBox {
            rect: r,
            id,
            hand: true,
        });
    }
}

fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
    RECT { left, top, right, bottom }
}

fn pt_in_rect(x: i32, y: i32, r: &RECT) -> bool {
    x >= r.left && x < r.right && y >= r.top && y < r.bottom
}

fn fill_rect_col(hdc: HDC, r: RECT, col: COLORREF) {
    unsafe {
        let br = CreateSolidBrush(col);
        FillRect(hdc, &r, br);
        DeleteObject(br);
    }
}

fn draw_card(hdc: HDC, r: RECT, radius: i32) {
    draw_bordered_rect(hdc, r, COL_CARD_BG, COL_CARD_BORDER, radius);
}

fn draw_bordered_rect(hdc: HDC, r: RECT, fill: COLORREF, border: COLORREF, radius: i32) {
    unsafe {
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
}

fn draw_kv_pill(
    hdc: HDC,
    r: RECT,
    key: &str,
    val: &str,
    val_col: COLORREF,
    key_font: HFONT,
    val_font: HFONT,
) {
    draw_bordered_rect(hdc, r, COL_EDITOR_BG, COL_CARD_BORDER, 4);
    let mid = r.left + ((r.right - r.left) * 40 / 100);
    draw_text(
        hdc,
        key,
        rect(r.left + 8, r.top, mid, r.bottom),
        key_font,
        COL_TEXT_MUTED,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    draw_text(
        hdc,
        val,
        rect(mid, r.top, r.right - 8, r.bottom),
        val_font,
        val_col,
        DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
    );
}

fn draw_text(hdc: HDC, text: &str, mut r: RECT, font: HFONT, col: COLORREF, fmt: UINT) {
    let wide = to_wide(text);
    unsafe {
        let old_f = SelectObject(hdc, font);
        SetTextColor(hdc, col);
        DrawTextW(hdc, wide.as_ptr(), -1, &mut r, fmt | DT_NOPREFIX);
        SelectObject(hdc, old_f);
    }
}

pub unsafe extern "system" fn edit_subclass_proc(
    hwnd: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let orig = GetWindowLongPtrW(hwnd, GWLP_USERDATA);
    if msg == WM_KEYDOWN && wparam == b'A' as WPARAM && (GetKeyState(VK_CONTROL) < 0) {
        SendMessageW(hwnd, EM_SETSEL, 0, -1);
        return 0;
    }
    if msg == WM_CHAR && wparam == 1 {
        return 0;
    }
    CallWindowProcW(orig, hwnd, msg, wparam, lparam)
}

pub unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState;

    match msg {
        WM_CREATE => {
            let mut state = Box::new(AppState::new(hwnd));
            state.create_children();
            let raw = Box::into_raw(state);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, raw as isize);
            SetTimer(hwnd, TIMER_REFRESH, 1500, null());
            0
        }
        WM_SIZE => {
            if !ptr.is_null() {
                let state = &mut *ptr;
                state.width = (lparam & 0xFFFF) as i16 as i32;
                state.height = ((lparam >> 16) & 0xFFFF) as i16 as i32;
                state.layout_children();
                state.invalidate();
            }
            0
        }
        WM_GETMINMAXINFO => {
            let mmi = &mut *(lparam as *mut MINMAXINFO);
            mmi.ptMinTrackSize.x = 700;
            mmi.ptMinTrackSize.y = 480;
            0
        }
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps = std::mem::zeroed::<PAINTSTRUCT>();
            let hdc = BeginPaint(hwnd, &mut ps);
            if !ptr.is_null() {
                (&mut *ptr).paint(hdc);
            }
            EndPaint(hwnd, &ps);
            0
        }
        WM_MOUSEMOVE => {
            if !ptr.is_null() {
                let x = (lparam & 0xFFFF) as i16 as i32;
                let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as DWORD,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                TrackMouseEvent(&mut tme);
                (&mut *ptr).handle_mouse_move(x, y);
            }
            0
        }
        WM_MOUSELEAVE => {
            if !ptr.is_null() {
                let state = &mut *ptr;
                if state.hovered != HitId::None {
                    state.hovered = HitId::None;
                    state.invalidate();
                }
            }
            0
        }
        WM_SETCURSOR => {
            if !ptr.is_null() && (lparam & 0xFFFF) as u16 == 1 {
                let cur = if (&*ptr).cursor_is_hand() {
                    LoadCursorW(null_mut(), IDC_HAND)
                } else {
                    LoadCursorW(null_mut(), IDC_ARROW)
                };
                SetCursor(cur);
                return 1;
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_LBUTTONDOWN => {
            if !ptr.is_null() {
                let x = (lparam & 0xFFFF) as i16 as i32;
                let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
                (&mut *ptr).handle_click(x, y);
            }
            0
        }
        WM_MOUSEWHEEL => {
            if !ptr.is_null() {
                let delta = ((wparam >> 16) & 0xFFFF) as i16;
                (&mut *ptr).handle_wheel(delta);
            }
            0
        }
        WM_CTLCOLOREDIT => {
            if !ptr.is_null() {
                let hdc = wparam as HDC;
                SetTextColor(hdc, COL_TEXT_BRIGHT);
                SetBkColor(hdc, COL_INPUT_BG);
                return (&*ptr).brush_input as LRESULT;
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_COMMAND => {
            if !ptr.is_null() {
                let id = (wparam & 0xFFFF) as usize;
                let code = ((wparam >> 16) & 0xFFFF) as u16;
                if id == ID_ARGS_EDIT && code == EN_CHANGE {
                    (&mut *ptr).sync_args_from_edit();
                }
            }
            0
        }
        WM_TIMER => {
            if !ptr.is_null() && wparam == TIMER_REFRESH {
                let state = &mut *ptr;
                let prev_svc = state.backend.service_state;
                let was_proc = state.backend.child.is_some();
                let now_proc = state.backend.is_process_running();
                state.backend.refresh_service_status();
                if prev_svc != state.backend.service_state || was_proc != now_proc {
                    state.invalidate();
                }
            }
            0
        }
        WM_DPICHANGED => {
            if !ptr.is_null() {
                let state = &mut *ptr;
                let new_dpi = (wparam & 0xFFFF) as f32 / 96.0;
                if new_dpi > 0.0 {
                    state.dpi = new_dpi;
                    state.rebuild_fonts();
                    state.layout_children();
                    state.invalidate();
                }
            }
            0
        }
        WM_DESTROY => {
            KillTimer(hwnd, TIMER_REFRESH);
            if !ptr.is_null() {
                let mut state = Box::from_raw(ptr);
                if state.backend.is_process_running() {
                    let _ = state.backend.stop_process();
                }
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            }
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
