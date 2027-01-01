//! Start drawn into memory, no window shown. With WINRUST_START_BMP set to a folder the pictures are kept, then with the
//! programs of this computer instead of made-up ones.
#![allow(unsafe_op_in_unsafe_fn)]
use super::*;
use std::process::Command;

const NAME: &str = "fly::draw::pages::start_shot::start_is_laid_out_as_in_windows_11";
const CHILD: &str = "WINRUST_START_SHOT_CHILD";

#[test]
fn start_is_laid_out_as_in_windows_11() {
    if std::env::var_os(CHILD).is_some() {
        unsafe { child() };
        return;
    }
    // settings are read once per process: a profile of its own each, so the user's are neither read nor changed
    let runs: Vec<_> = ["win11-dark", "win11-light"].map(|look| {
        let profile = std::env::temp_dir().join(format!("winrust-start-{look}-{}", std::process::id()));
        std::fs::create_dir_all(&profile).unwrap();
        let child = Command::new(std::env::current_exe().unwrap()).args(["--exact", NAME, "--nocapture"])
            .env(CHILD, look).env("APPDATA", &profile).env("WINRUST_STYLE", look)
            .stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().unwrap();
        (child, profile)
    }).into();
    for (child, profile) in runs {
        let out = child.wait_with_output().unwrap();
        let _ = std::fs::remove_dir_all(&profile);
        let said = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success() && said.contains("1 passed"), "{said}\n{}", String::from_utf8_lossy(&out.stderr));
    }
}

unsafe fn child() {
    let look = std::env::var(CHILD).unwrap();
    let keep = std::env::var_os("WINRUST_START_BMP").map(PathBuf::from);
    let (mut tok, mut inp): (usize, windows_sys::Win32::Graphics::GdiPlus::GdiplusStartupInput) = (0, zeroed());
    inp.GdiplusVersion = 1;
    assert_eq!(windows_sys::Win32::Graphics::GdiPlus::GdiplusStartup(&mut tok, &inp, null_mut()), 0);
    SCALE.set(std::env::var("WINRUST_START_SCALE").ok().and_then(|s| s.parse().ok()).unwrap_or(1.0));
    BAR_ROOM.set(sc(900));
    apps(keep.is_some());
    let (w, h) = size(Kind::Start);
    assert_eq!((w, h), (600 + phone::panel_w(), 660));
    let mut canvas = crate::surface::Surface::default();
    let screen = GetDC(null_mut());
    let cr = RECT { left: 0, top: 0, right: sc(w), bottom: sc(h) };
    assert!(canvas.resize(screen, cr.right, cr.bottom, true));
    ReleaseDC(null_mut(), screen);
    let mut draw = |name: &str| {
        for _ in 0..if keep.is_some() { 40 } else { 2 } { // the icons come from other threads, the glow fades in
            PatBlt(canvas.dc, 0, 0, cr.right, cr.bottom, BLACKNESS);
            super::super::paint_panel(null_mut(), Kind::Start, &mut canvas, cr, false);
            if keep.is_some() {
                std::thread::sleep(std::time::Duration::from_millis(25));
                drain_ready_icons();
            }
        }
        GdiFlush();
        let px = std::slice::from_raw_parts(canvas.bits, (cr.right * cr.bottom) as usize).to_vec();
        if let Some(dir) = &keep { crate::paint::save_bmp(&dir.join(format!("start-{look}-{name}.bmp")), &px, cr.right, cr.bottom); }
        px
    };

    let at = |px: &[u32], x: i32, y: i32| px[(sc(y) * cr.right + sc(x)) as usize] & 0x00FF_FFFF;
    let plain = draw("open");
    let (body, foot) = (at(&plain, 12, 300), at(&plain, w / 2, h - 10));
    assert_ne!(body, foot, "the foot is a strip of its own");
    for y in (90..h - FOOT - 2).step_by(3) {
        assert!((4..MARGIN - 2).all(|x| at(&plain, x, y) == body), "nothing left of the margin at {y}");
    }
    let rects_now = rects(Kind::Start);
    let has = |a: Act| rects_now.iter().any(|r| r.1 == a);
    assert!(has(Act::PinsAll) && has(Act::PowerMenu) && has(Act::Settings("ms-settings:yourinfo")) && !has(Act::Power(3)));
    assert_eq!(rects_now.iter().filter(|r| matches!(r.1, Act::PinItem(_))).count(), 18);
    assert!(rects_now.iter().filter(|r| !matches!(r.1, Act::StartScroll)).all(|(r, _)| r.left >= sc(MARGIN - 4) && r.right <= sc(w)));

    OVER.set(Some(Act::PinItem(2)));
    toggle_all_pins();
    assert_ne!(draw("all-pins"), plain);
    forget_all_pins();

    OVER.set(Some(Act::Power(3)));
    POWER_MENU.set(true);
    assert_ne!(draw("power"), plain);
    assert!(rects(Kind::Start).iter().any(|r| r.1 == Act::Power(3)));
    POWER_MENU.set(false);
    CONFIRM.set(3);
    draw("question");
    CONFIRM.set(-1);
    OVER.set(None);

    SCROLL_Y.set(i32::MAX / 4);
    clamp_start_scroll(w);
    assert!(SCROLL_Y.get() > 0);
    draw("end");
    crate::start_prefs::set_grid(true);
    SCROLL_Y.set(400);
    clamp_start_scroll(w);
    draw("grid");
    crate::start_prefs::set_grid(false);
    SCROLL_Y.set(0);
    QUERY.set("e".into());
    QUERY_GEN.set(QUERY_GEN.get() + 1);
    draw("search");
    QUERY.set(String::new());
    QUERY_GEN.set(QUERY_GEN.get() + 1);
}

/// Fills Start: with this computer's programs, or with forty of no meaning.
unsafe fn apps(real: bool) {
    if real {
        load_apps();
    } else {
        *lock_apps() = (0..40).map(|i| {
            let name = format!("{}pp {i}", (b'A' + i % 20) as char);
            AppEntry::new(name.clone(), wide(&format!("C:\\none\\{name}.lnk")), false)
        }).collect();
    }
    APPS_GEN.fetch_add(1, Release);
    let mut paths: Vec<String> = lock_apps().iter().filter(|a| !a.is_group).map(|a| a.path_str.clone()).collect();
    paths.truncate(23);
    let mut items: Vec<_> = paths[..19].iter().map(|p| crate::start_pins::StartItem::App(p.clone())).collect();
    items.insert(5, crate::start_pins::StartItem::Group { name: "Tools".into(), apps: paths[19..].to_vec() });
    lock_pins().items = items;
    PINNED_GEN.set(PINNED_GEN.get() + 1);
}
