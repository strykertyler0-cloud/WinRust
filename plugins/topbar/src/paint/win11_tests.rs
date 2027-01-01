//! The Windows 11 bar drawn into memory: no taskbar is touched. With WINRUST_BAR_BMP set to a folder the picture is kept.
use crate::i18n::style::{OwnStyle, Style, set_own_style};
use crate::*;
use std::ptr::null_mut;

const NAME: &str = "paint::win11_tests::the_bar_is_laid_out_and_painted_as_in_windows_11";
const CHILD: &str = "WINRUST_WIN11_BAR_TEST_CHILD";

#[test]
fn the_bar_is_laid_out_and_painted_as_in_windows_11() {
    if std::env::var_os(CHILD).is_none() {
        // settings are read once per process: a profile of its own, so the user's are neither read nor changed
        let profile = std::env::temp_dir().join(format!("winrust-win11-bar-{}", std::process::id()));
        std::fs::create_dir_all(&profile).unwrap();
        let out = std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact", NAME, "--nocapture"])
            .env(CHILD, "1").env("APPDATA", &profile).env_remove("WINRUST_STYLE").output().unwrap();
        let _ = std::fs::remove_dir_all(&profile);
        assert!(out.status.success() && String::from_utf8_lossy(&out.stdout).contains("1 passed"), "{}\n{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        return;
    }
    unsafe {
        let (mut tok, mut inp): (usize, GdiplusStartupInput) = (0, zeroed());
        inp.GdiplusVersion = 1;
        assert_eq!(GdiplusStartup(&mut tok, &inp, null_mut()), 0);
        let icon = |file: &str| {
            let mut ic = null_mut();
            windows_sys::Win32::UI::WindowsAndMessaging::PrivateExtractIconsW(wide_260(file).as_ptr(), 0, 24, 24, &mut ic, null_mut(), 1, 0);
            ic
        };
        let front = GetForegroundWindow();
        let btn = |file: &str, wins: Vec<HWND>| Btn { pin: None, wins, icon: icon(file), mon: 0, title: String::new() };
        let (other, third) = (1 as HWND, 2 as HWND); // no such windows: only their number counts here
        SCALE.set(1.0);
        set_own_style(OwnStyle::Fixed(Style::Win11Dark));
        BTNS.set(vec![btn("", vec![]), btn(r"C:\Windows\explorer.exe", vec![front]), btn(r"C:\Windows\regedit.exe", vec![other]),
            btn(r"C:\Windows\System32\mmc.exe", vec![other, third]), btn(r"C:\Windows\System32\cmd.exe", vec![])]);
        VOL.set((40, false));
        BAT.set((80, false));

        let (w, h) = (1920, 48);
        let l = layout(w);
        // Start, then the apps: one centred group of 44 px steps, without Search, Task View or the input language
        assert_eq!((l.lead, l.bw + l.gap), (0, 44));
        assert_eq!(l.start_x, l.x0);
        assert_eq!((l.lead_pos(SEARCH), l.lead_pos(TASKVIEW)), (None, None));
        assert!(opt(Opt::NoLang) != 0);
        let (left, right) = (l.x0, l.btn_pos(4) + l.bw);
        assert!((left - (w - right)).abs() <= 1, "centred: {left}..{right}");
        // no gear and no power buttons; the clock reaches the show-desktop corner
        assert!(!gear_on_bar() && power_keys().is_empty());
        assert_eq!((l.power.1 - l.power.0, l.clock.1, l.showdesk_x), (0, l.showdesk_x, w - showdesk_w()));
        // someone who wants the buttons there gets them back, and a reset takes them away again
        set_power_shown(true);
        set_opt(Opt::NoGear, 0);
        assert!(gear_on_bar() && !power_keys().is_empty());
        assert_eq!(options::read_opt_files()[Opt::NoGear as usize], 0, "kept in the file");
        for o in [Opt::NoSearch, Opt::NoTaskView] { set_opt(o, 0); }
        let shown = layout(w);
        assert_eq!((shown.lead, shown.start_x, shown.lead_pos(SEARCH)), (2, shown.x0, Some(shown.x0 + 44)), "Start stays first");
        for o in [Opt::NoSearch, Opt::NoTaskView] { reset_opt(o); }
        reset_power_shown();
        reset_opt(Opt::NoGear);
        assert!(!gear_on_bar() && power_keys().is_empty());
        // the other styles are as they were
        set_own_style(OwnStyle::Fixed(Style::Normal));
        assert!([Opt::NoSearch, Opt::NoTaskView, Opt::NoLang].iter().all(|&o| opt(o) == 0));
        assert!(gear_on_bar() && opt(Opt::NoTrayLine) == 0 && opt(Opt::StartFirst) == 0 && !power_keys().is_empty());

        let scr = GetDC(null_mut());
        let dc = CreateCompatibleDC(scr);
        let (bmp, bits) = back_buffer(scr, w, h, true);
        ReleaseDC(null_mut(), scr);
        let old = SelectObject(dc, bmp);
        SetBkMode(dc, TRANSPARENT as i32);
        let cr = RECT { left: 0, top: 0, right: w, bottom: h };
        for (style, name) in [(Style::Win11Dark, "dark"), (Style::Win11Light, "light")] {
            set_own_style(OwnStyle::Fixed(style));

            HV.with_borrow_mut(|m| m.clear());
            HOT.set(2);
            for _ in 0..14 { // the plates fade in
                paint::bar_background(dc, cr);
                winrust_common::dwrite::begin_text_frame(dc, w, h);
                super::bar::row(dc, cr, bar_fonts(), 255);
                winrust_common::dwrite::finish_text_frame();
                std::thread::sleep(std::time::Duration::from_millis(16));
            }
            GdiFlush();
            let px = std::slice::from_raw_parts(bits, (w * h) as usize);
            if let Some(dir) = std::env::var_os("WINRUST_BAR_BMP") { save(&std::path::Path::new(&dir).join(format!("bar-{name}.bmp")), px, w, h); }
            let at = |x: i32, y: i32| px[(y * w + x) as usize] & 0x00FF_FFFF;
            let bare = at(200, 24);
            let l = layout(w);
            assert!((4..l.x0 - 4).all(|x| at(x, 24) == bare), "{name}: nothing left of the group");
            assert_ne!(at(l.btn_pos(1) + 4, 24), bare, "{name}: a plate under the app in front");
            assert_ne!(at(l.btn_pos(2) + 4, 24), bare, "{name}: and under the pointer");
            assert_eq!(at(l.btn_pos(4) + 4, 24), bare, "{name}: none under a pin at rest");
            let mark = |i: i32| (l.btn_pos(i) + 6..l.btn_pos(i) + l.bw - 6).filter(|&x| at(x, 41) != at(l.btn_pos(i) + 6, 41)).count();
            // 16 and 6 px with their softened ends
            assert!((14..=18).contains(&mark(1)) && (5..=8).contains(&mark(2)) && mark(4) == 0, "{name}: {} {} {}", mark(1), mark(2), mark(4));
        }
        SelectObject(dc, old);
        DeleteObject(bmp);
        DeleteDC(dc);
    }
}

#[test]
fn the_settings_that_follow_the_style_are_those_the_settings_app_knows() {
    let mut own: Vec<&str> = OPTS.iter().filter(|o| super::win11::follows_style(o.0)).map(|o| o.1).chain(["topbar-no-power.txt"]).collect();
    let mut shared = i18n::style::BAR_ON.to_vec();
    own.sort_unstable();
    shared.sort_unstable();
    assert_eq!(own, shared);
}

fn wide_260(s: &str) -> [u16; 260] {
    let mut a = [0; 260];
    for (to, c) in a.iter_mut().zip(s.encode_utf16().take(259)) { *to = c; }
    a
}

pub(crate) fn save(to: &std::path::Path, px: &[u32], w: i32, h: i32) {
    let size = 54 + px.len() as u32 * 4;
    let mut out = b"BM".to_vec();
    for v in [size, 0, 54, 40, w as u32, (-h) as u32, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] { out.extend(v.to_le_bytes()); }
    for p in px { out.extend((p | 0xFF00_0000).to_le_bytes()); }
    std::fs::write(to, out).unwrap();
}
