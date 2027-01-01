//! The icon at the left of a row, by what the row is about.

use super::*;
use crate::look::Appearance;

/// The row's icon; None for the rows that are pictures, facts or titles.
pub(crate) fn glyph(row: &Row) -> Option<&'static str> {
    Some(match row {
        Row::Hint(inner, _) | Row::Sub(inner) => return glyph(inner),
        Row::Toggle { name, .. } => toggle(name),
        Row::Cycle(_, _, op) | Row::Switch(_, _, op) => of_op(*op)?,
        Row::Slider(_, dial, None) => match dial {
            Dial::Sound(audio::Src::Mic) => "\u{E720}",
            Dial::Sound(_) => "\u{E767}",
            Dial::Bright => "\u{E706}",
            Dial::Night => "\u{E9CA}",
            Dial::Tweak(tweaks::SPEED | tweaks::LINES) => "\u{E962}",
            Dial::Tweak(_) => "\u{E765}",
        },
        Row::Item(_, _, cmd) => of_cmd(cmd)?,
        Row::Progress(..) => "\u{EDA2}",
        Row::Menu(_) => "\u{E8FD}",
        Row::Optional(Cmd::PickUpdate(_) | Cmd::PickAllUpdates, ..) => "\u{E895}",
        Row::Optional(..) => "\u{E7AC}",
        _ => return None,
    })
}

fn toggle(name: &str) -> &'static str {
    match name {
        "ToastEnabled" => "\u{EA8F}",
        "NOC_GLOBAL_SETTING_ALLOW_NOTIFICATION_SOUND" => "\u{E767}",
        "NOC_GLOBAL_SETTING_ALLOW_TOASTS_ABOVE_LOCK" => "\u{E90E}",
        "SnapAssist" | "EnableSnapAssistFlyout" | "EnableSnapBar" | "EnableTaskGroups" | "DisallowShaking" => "\u{E7C4}",
        "EnableClipboardHistory" => "\u{F0E3}",
        "DisableAutoplay" => "\u{E768}",
        "AppsUseLightTheme" => "\u{E793}",
        "SystemUsesLightTheme" => "\u{E708}",
        "EnableTransparency" => "\u{E81E}",
        "ColorPrevalence" => "\u{E790}",
        "ProxyEnable" => "\u{E774}",
        "01" => "\u{E74D}",
        "AutoGameModeEnabled" => "\u{E7FC}",
        "GameDVR_Enabled" => "\u{E7C8}",
        "DynamicScrollbars" => "\u{E8CB}",
        "PrintScreenKeyForSnippingEnabled" => "\u{E722}",
        "Enabled" | "HttpAcceptLanguageOptOut" | "Start_TrackProgs" => "\u{E72E}",
        _ => "\u{E7F4}",
    }
}

fn of_op(op: Op) -> Option<&'static str> {
    Some(match op {
        Op::Res => "\u{E740}",
        Op::Hz => "\u{E823}",
        Op::Orient => "\u{E7AD}",
        Op::Scale => "\u{E8A3}",
        Op::Hdr | Op::AdaptiveBrightness => "\u{E706}",
        Op::Monitor | Op::Primary | Op::PictureScreen | Op::LiveScreen => "\u{E7F4}",
        Op::Topology => "\u{EBC6}",
        Op::BarHere => "\u{E90E}",
        Op::Mute => "\u{E74F}",
        Op::MicMute => "\u{F781}",
        Op::OutDev => "\u{E7F5}",
        Op::InDev => "\u{E720}",
        Op::AppOut(_) => "\u{E7F5}",
        Op::Screen => "\u{E7F4}",
        Op::Sleep => "\u{E708}",
        Op::Lid { .. } => "\u{E7F8}",
        Op::SaverAt => "\u{E83E}",
        Op::Plan => "\u{E945}",
        Op::PowerMode => "\u{EC4A}",
        Op::Radio => "\u{E701}",
        Op::Night | Op::NightSchedule => "\u{E708}",
        Op::Proxy | Op::Pac => "\u{E774}",
        Op::DnsAdapter | Op::DnsPreset | Op::DnsCustom | Op::IpMode | Op::IpCustom => "\u{E968}",
        Op::Bt => "\u{E702}",
        Op::Air => "\u{E709}",
        Op::Hot => "\u{E88A}",
        Op::HotName => "\u{E8AC}",
        Op::HotPass => "\u{E8D7}",
        Op::UiLang => "\u{F2B7}",
        Op::Tweak(id) => match id {
            tweaks::SNAP => "\u{E7C4}",
            tweaks::QUIET => "\u{E708}",
            tweaks::ANIMATION => "\u{E916}",
            tweaks::MESSAGE_TIME => "\u{EA8F}",
            tweaks::MODE => "\u{E790}",
            tweaks::PRECISION | tweaks::SCROLL_INACTIVE | tweaks::BUTTON => "\u{E962}",
            tweaks::POINTER_SHADOW | tweaks::POINTER_SONAR | tweaks::POINTER_VANISH => "\u{E8B0}",
            _ => "\u{E765}",
        },
        Op::Permission(id) => ["\u{E81D}", "\u{E722}", "\u{E720}", "\u{EA8F}", "\u{E77B}", "\u{E787}", "\u{E715}", "\u{E8A5}", "\u{EB9F}", "\u{E8B2}", "\u{E8D6}", "\u{E896}", "\u{E722}", "\u{E9D9}"]
            .get(id as usize).copied().unwrap_or("\u{E72E}"),
        Op::Aurora => "\u{E793}",
        Op::Terminal => "\u{E756}",
        Op::Look(7 | 10) => "\u{E8B9}",
        Op::Look(8) => "\u{E7FB}",
        Op::Look(9) => "\u{E70B}",
        Op::Appearance(a) => match a {
            Appearance::Landscape => "\u{EB9F}",
            _ => "\u{E771}",
        },
        Op::CaelestiaMode | Op::Gallery => "\u{E771}",
        Op::StartList => "\u{E8FD}",
        Op::StartGroups => "\u{E8D2}",
        Op::ExplorerOpt(_) => "\u{E8A5}",
        Op::ExplorerFlag(_) => "\u{E74D}",
        Op::PictureFit | Op::LiveFit => "\u{E740}",
        Op::LiveVolume => "\u{E767}",
        Op::LiveSpeed => "\u{EC4A}",
        Op::LivePause => "\u{E769}",
        Op::DeskColor => "\u{E790}",
        Op::WallpaperLink => "\u{E71B}",
        Op::FwDomain | Op::FwPrivate | Op::FwPublic => "\u{E774}",
        Op::SmartScreen | Op::Pua | Op::EdgeSmartScreen | Op::EdgePua | Op::Cfa => "\u{EA18}",
        Op::MemoryIntegrity => "\u{E950}",
        // the options of the taskbar: their sections say what they are about
        Op::BarFlag(topbar_opts::tiler::FLAG) => "\u{ECA5}",
        Op::BarOpt(_) | Op::BarFlag(_) | Op::Look(_) => return None,
    })
}

fn of_cmd(cmd: &Cmd) -> Option<&'static str> {
    Some(match cmd {
        Cmd::OpenPage(p) => tree::NODES.get(*p)?.glyph,
        Cmd::BarView(v) => topbar_opts::views::glyph(*v),
        Cmd::SecView(v) => security::glyph(*v),
        Cmd::Vpn(_) => "\u{E705}",
        Cmd::CleanTemp => "\u{E7B8}",
        Cmd::EmptyBin => "\u{E74D}",
        Cmd::BtPair(_) | Cmd::BtDevice(_) | Cmd::BtRemove(_) | Cmd::BtScan | Cmd::BtStop => "\u{E702}",
        Cmd::BtFiles(_) => "\u{E8E5}",
        Cmd::HiddenWifi | Cmd::DisconnectWifi(_) => "\u{E701}",
        Cmd::AppsSort => "\u{E8CB}",
        Cmd::Check | Cmd::Install(_) | Cmd::PickUpdate(_) | Cmd::PickAllUpdates => "\u{E895}",
        Cmd::Wallpaper | Cmd::LockWallpaper | Cmd::LockFromDesktop | Cmd::WallpaperSite(_) => "\u{E91B}",
        Cmd::OpenShortcuts(None) => "\u{E92E}",
        Cmd::Video(_) | Cmd::LiveOff | Cmd::Engine | Cmd::MoreWalls | Cmd::AddVideo | Cmd::RemoveVideo(_) => "\u{E8B2}",
        Cmd::ResetColors | Cmd::ThemesPage => "\u{E771}",
        Cmd::UiFont | Cmd::ResetUiFont => "\u{E8D2}",
        Cmd::DefaultApps(..) => "\u{ECAA}",
        Cmd::Defender(_) | Cmd::DefenderUri(_) | Cmd::ScanFolder | Cmd::Restore(_) | Cmd::SecToggle(_) | Cmd::AddExclusion | Cmd::RemoveExclusion(_) => "\u{EA18}",
        Cmd::Reveal(_) => "\u{E8B7}",
        Cmd::ClearClipboard => "\u{F0E3}",
        Cmd::CopyWindowsInfo(_) | Cmd::CopyHardwareInfo(_) => "\u{E8C8}",
        Cmd::NativeSettings(uri) | Cmd::ControlApplet(uri) => outside(uri),
        Cmd::CtxMenuAction(_) => "\u{E70F}",
        Cmd::BarAction(_) | Cmd::Uninstall(..) | Cmd::Portal | Cmd::AdapterStatus(..) | Cmd::OpenShortcuts(Some(_)) | Cmd::Startup(..) | Cmd::StartupTask(_) => return None,
    })
}

/// The icon Windows shows for one of its own pages or panels.
fn outside(uri: &str) -> &'static str {
    match uri.trim_start_matches("ms-settings:") {
        "activation" => "\u{E930}",
        "troubleshoot" => "\u{E90F}",
        "recovery" => "\u{E777}",
        "remotedesktop" => "\u{E8AF}",
        "optionalfeatures" => "\u{E710}",
        "printers" => "\u{E749}",
        "camera" => "\u{E722}",
        "yourinfo" => "\u{E77B}",
        "signinoptions" => "\u{E8D7}",
        "otherusers" | "nusrmgr.cpl" => "\u{E716}",
        "easeofaccess-display" => "\u{E8E9}",
        "easeofaccess-magnifier" => "\u{E8A3}",
        "easeofaccess-colorfilter" => "\u{E790}",
        "easeofaccess-highcontrast" => "\u{E793}",
        "easeofaccess-narrator" => "\u{ED4D}",
        "easeofaccess-audio" | "sound" | "mmsys.cpl" => "\u{E767}",
        "easeofaccess-closedcaptioning" => "\u{E7F0}",
        "easeofaccess-mouse" | "main.cpl" => "\u{E962}",
        "easeofaccess-mousepointer" => "\u{E8B0}",
        "notifications" => "\u{EA8F}",
        "typing" => "\u{E765}",
        "autoplay" => "\u{E768}",
        "colors" => "\u{E790}",
        "fonts" => "\u{E8D2}",
        "dateandtime" | "timedate.cpl" => "\u{E787}",
        "intl.cpl" | "regionlanguage" => "\u{F2B7}",
        "privacy-feedback" => "\u{E9D9}",
        "network-vpn" => "\u{E705}",
        "powercfg.cpl" => "\u{E7E8}",
        "display-advancedgraphics" => "\u{E7F4}",
        _ => "\u{E713}",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A page where only some rows have an icon looks unfinished.
    #[test]
    fn the_rows_of_a_category_all_have_an_icon() {
        for page in tree::SIDEBAR {
            for row in crate::rows::page_rows(page) {
                if !matches!(plain(&row), Row::Header(_) | Row::Hero(..) | Row::Preview(_) | Row::Info(..) | Row::Title(..) | Row::Aside | Row::Styles(_)) {
                    assert!(glyph(&row).is_some(), "page {page}: {:?}", find::label(&row));
                }
            }
        }
    }
}
