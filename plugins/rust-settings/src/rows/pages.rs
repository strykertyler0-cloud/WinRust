//! Which rows each page has, and those of About.

use super::*;

/// The processor model from the registry ("" when Windows does not say).
pub(crate) fn cpu_name() -> String {
    sys::string(HKEY_LOCAL_MACHINE, r"HARDWARE\DESCRIPTION\System\CentralProcessor\0", "ProcessorNameString").map(|s| s.trim().to_string()).unwrap_or_default()
}

/// RelationProcessorCore records among the relationships of a GetLogicalProcessorInformationEx buffer.
pub(crate) fn core_records(rels: &[i32]) -> u32 {
    rels.iter().filter(|&&r| r == RelationProcessorCore).count() as u32
}

/// Physical cores, counted from the RelationProcessorCore records (0 when the call fails).
pub(crate) fn cpu_cores() -> u32 {
    let mut len = 0u32;
    unsafe { GetLogicalProcessorInformationEx(RelationProcessorCore, std::ptr::null_mut(), &mut len) };
    if len == 0 {
        return 0;
    }
    let mut buf = vec![0u8; len as usize];
    if unsafe { GetLogicalProcessorInformationEx(RelationProcessorCore, buf.as_mut_ptr().cast(), &mut len) } == 0 {
        return 0;
    }
    // records are as long as their Size says, shorter than the struct (a core's is 48 bytes, the struct 80): read only the
    // Relationship and Size at the head of each, or the last core is lost
    let (mut rels, mut off) = (vec![], 0usize);
    let field = |o: usize| u32::from_le_bytes(buf[o..o + 4].try_into().unwrap());
    while off + 8 <= len as usize {
        let size = field(off + 4) as usize;
        if size < 8 || off + size > len as usize {
            break;
        }
        rels.push(field(off) as i32);
        off += size;
    }
    core_records(&rels)
}

/// Logical processors on the machine, across all processor groups (0 when the call fails).
pub(crate) fn logical_processors() -> u32 {
    use windows_sys::Win32::System::Threading::{ALL_PROCESSOR_GROUPS, GetActiveProcessorCount};
    unsafe { GetActiveProcessorCount(ALL_PROCESSOR_GROUPS) }
}

/// "Intel Core i7 (ядер: 8, логических процессоров: 16)"; a count the system did not give is left out.
pub(crate) fn cpu_text(name: &str, cores: u32, logical: u32) -> String {
    let name = if name.trim().is_empty() { "?" } else { name };
    match (cores, logical) {
        (0, 0) => name.to_string(),
        (c, 0) => trf!("rust_settings.cores", name, c),
        (0, l) => trf!("rust_settings.logical_processors", name, l),
        (c, l) => trf!("rust_settings.cores_logical_processors", name, c, l),
    }
}

/// "Диск C:", the name of a drive's row (System and About).
pub(super) fn drive_name(l: char) -> String {
    trf!("rust_settings.drive", l)
}

/// Copy the displayed processor and memory, intentionally excluding the computer name.
fn device_rows(computer_name: String, cpu: String, ram: String) -> Vec<Row> {
    let mut rows = vec![
        Row::Header(tr!("rust_settings.device").into()),
        Row::Info(tr!("rust_settings.computer_name").into(), computer_name),
        Row::Info(tr!("rust_settings.processor").into(), cpu),
        Row::Info(tr!("rust_settings.memory").into(), ram),
    ];
    let text = rows[2..].iter().filter_map(|r| match r {
        Row::Info(label, value) => Some(format!("{label}: {value}")),
        _ => None,
    }).collect::<Vec<_>>().join("\r\n");
    rows.push(Row::Item(tr!("rust_settings.copy_processor_and_memory").into(), String::new(), Cmd::CopyHardwareInfo(text)));
    rows
}

#[cfg(test)]
mod device_rows_tests {
    use super::*;

    #[test]
    fn copy_contains_exactly_processor_and_memory_without_device_name() {
        let rows = device_rows("PRIVATE-HOST".into(), "Example CPU".into(), "16 GB".into());
        let [Row::Header(_), Row::Info(_, name), Row::Info(cpu_label, cpu), Row::Info(ram_label, ram), Row::Item(_, _, Cmd::CopyHardwareInfo(text))] = rows.as_slice() else {
            panic!("expected device rows and one hardware copy action");
        };
        assert_eq!(name, "PRIVATE-HOST");
        assert_eq!(text, &format!("{cpu_label}: {cpu}\r\n{ram_label}: {ram}"));
        assert_eq!(text.lines().count(), 2);
        assert!(!text.contains(name));
    }
}

/// Windows details are safe to share on their own; leave device name and hardware outside the copy.
fn windows_rows(edition: String, version: String, build: String) -> Vec<Row> {
    let mut rows = vec![
        Row::Info(tr!("rust_settings.edition").into(), edition),
        Row::Info(tr!("rust_settings.version_2").into(), version),
        Row::Info(tr!("rust_settings.build").into(), build),
    ];
    let text = rows.iter().filter_map(|r| match r {
        Row::Info(label, value) => Some(format!("{label}: {value}")),
        _ => None,
    }).collect::<Vec<_>>().join("\r\n");
    rows.push(Row::Item(tr!("rust_settings.copy_windows_details").into(), String::new(), Cmd::CopyWindowsInfo(text)));
    rows
}

#[cfg(test)]
mod windows_rows_tests {
    use super::*;

    #[test]
    fn copy_contains_exactly_the_three_displayed_windows_fields() {
        let rows = windows_rows("Windows 11 Pro".into(), "24H2".into(), "26100".into());
        let [Row::Info(edition_label, edition), Row::Info(version_label, version), Row::Info(build_label, build), Row::Item(_, _, Cmd::CopyWindowsInfo(text))] = rows.as_slice() else {
            panic!("expected three details and one copy action");
        };
        assert_eq!((edition.as_str(), version.as_str(), build.as_str()), ("Windows 11 Pro", "24H2", "26100"));
        assert_eq!(text, &format!("{edition_label}: {edition}\r\n{version_label}: {version}\r\n{build_label}: {build}"));
        assert_eq!(text.lines().count(), 3);
    }
}

pub(crate) fn pages() -> Vec<Page> {
    pages_for(|_| true)
}

/// Every page with its title; the rows only of those `build` asks for: reading all of them was a third of the start.
pub(crate) fn pages_for(build: impl Fn(usize) -> bool) -> Vec<Page> {
    (0..PAGES).map(|i| Page { title: title_of(i).into(), rows: if build(i) && page_visible(i) { page_rows(i) } else { vec![] } }).collect()
}

/// The rows of page `i` as they are now. The installed programs come later, from a thread.
pub(crate) fn page_rows(i: usize) -> Vec<Row> {
    let mut rows = match i {
        0 => display_rows(),
        1 => sound_rows(),
        2 => power_rows(),
        NET_PAGE => adapter_rows(),
        BT_PAGE => bt_rows(),
        DEFAULT_APPS_PAGE => default_apps::rows(),
        WU_PAGE => wu_rows(),
        THEMES_PAGE => super::more::themes(),
        WALL_PAGE => super::more::background(),
        TOPBAR_PAGE => topbar_opts::rows(),
        MENU_PAGE => menu_rows(),
        SECURITY_PAGE => security::rows(),
        SHORTCUTS_PAGE => shortcuts_rows(),
        ABOUT_PAGE => about_rows(),
        STORAGE_PAGE => storage_rows(),
        NOTIFY_PAGE => super::more::notifications(),
        MULTITASK_PAGE => super::more::multitasking(),
        CLIPBOARD_PAGE => super::more::clipboard(),
        MOUSE_PAGE => super::more::mouse(),
        KEYBOARD_PAGE => super::more::keyboard(),
        AUTOPLAY_PAGE => super::more::autoplay(),
        WIFI_PAGE => wifi_rows(),
        VPN_PAGE => vpn_rows(),
        PROXY_PAGE => proxy_rows(),
        HOTSPOT_PAGE => hotspot_rows(),
        COLORS_PAGE => super::more::colors(),
        START_PAGE => startmenu_rows::rows(),
        EXPLORER_PAGE => crate::explorer_opts::rows(),
        FONTS_PAGE => super::more::fonts(),
        STARTUP_PAGE => super::more::startup_apps(),
        DATE_PAGE => super::more::date(),
        LANGUAGE_PAGE => super::more::language(),
        GAME_MODE_PAGE => super::more::game_mode(),
        CAPTURES_PAGE => super::more::captures(),
        EFFECTS_PAGE => super::more::effects(),
        POINTER_PAGE => super::more::pointer(),
        ACCESS_KEYS_PAGE => super::more::access_keys(),
        GENERAL_PAGE => super::more::general(),
        PERMISSIONS_PAGE => super::more::permissions(),
        LOCK_PAGE => wall::lock::rows(),
        APPS_PAGE => vec![],
        _ => super::category::rows(i),
    };
    if matches!(rows.first(), Some(Row::Header(h)) if h == title_of(i)) { rows.remove(0); } // the page says it already
    rows
}

fn about_rows() -> Vec<Row> {
    let reg = |n| sys::string(HKEY_LOCAL_MACHINE, NT, n).unwrap_or_default();
    let build: u32 = reg("CurrentBuild").parse().unwrap_or(0);
    let mut mem: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    mem.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
    let ram = if unsafe { GlobalMemoryStatusEx(&mut mem) } != 0 { gb(mem.ullTotalPhys) } else { "?".into() };
    let mut rows = vec![super::category::device_hero()];
    rows.extend(device_rows(std::env::var("COMPUTERNAME").unwrap_or_default(), cpu_text(&cpu_name(), cpu_cores(), logical_processors()), ram));
    rows.push(Row::Header(tr!("rust_settings.windows_specifications").into()));
    rows.extend(windows_rows(os_name(&reg("ProductName"), build), reg("DisplayVersion"), match sys::dword(HKEY_LOCAL_MACHINE, NT, "UBR") {
        Some(u) => format!("{}.{u}", reg("CurrentBuild")),
        None => reg("CurrentBuild"),
    }));
    rows.extend([
        Row::Header("WinRust".into()),
        Row::Info(tr!("rust_settings.version_2").into(), winrust_common::install::installed_version().unwrap_or_else(|| "-".into())),
        Row::Header(tr!("rust_settings.head_related").into()),
        hinted(Row::Item(tr!("rust_settings.system_advanced").into(), String::new(), Cmd::ControlApplet("sysdm.cpl")), tr!("rust_settings.system_advanced_2")),
    ]);
    rows
}

/// The topbar is installed: only it reads the list of displays without a taskbar and exposes its page.
pub(crate) fn topbar_installed() -> bool {
    std::path::PathBuf::from(std::env::var("ProgramFiles").unwrap_or_else(|_| r"C:\Program Files".into())).join(r"topbar\topbar.exe").is_file()
}

/// Whether the page is listed: this PC has what it is about.
pub(crate) fn page_visible_with(page: usize, has_topbar: bool) -> bool { have::page(page, has_topbar) }

pub(crate) fn page_visible(page: usize) -> bool {
    page_visible_with(page, topbar_installed())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_does_not_repeat_its_name_and_only_visible_ones_have_rows() {
        let pages = pages();
        assert_eq!(pages.len(), PAGES);
        for (i, p) in pages.iter().enumerate() {
            assert!(!matches!(p.rows.first(), Some(Row::Header(h)) if *h == p.title), "page {i}");
            if !page_visible(i) { assert!(p.rows.is_empty(), "page {i}"); }
        }
    }
}
