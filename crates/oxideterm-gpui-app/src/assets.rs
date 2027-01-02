use std::borrow::Cow;

use crate::bundled_fonts::BundledTerminalFace;
use anyhow::Result;
use gpui::{AssetSource, SharedString};

// SVG has its own font database; only regular faces are needed for its bundled fallbacks.
const SVG_FONTS: &[(&str, BundledTerminalFace)] = &[
    (
        "fonts/JetBrainsMono/JetBrainsMonoNerdFontMono-Subset-Regular.ttf",
        BundledTerminalFace::JetBrainsRegular,
    ),
    (
        "fonts/MapleMono/MapleMono-NF-CN-Subset-Regular.ttf",
        BundledTerminalFace::MapleRegular,
    ),
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum LucideIcon {
    Activity,
    AlertCircle,
    AlertTriangle,
    Apple,
    AppWindow,
    Archive,
    ArrowDown,
    ArrowDownRight,
    ArrowDownAZ,
    ArrowLeftRight,
    ArrowRight,
    ArrowUp,
    ArrowUpDown,
    ArrowUpAZ,
    Badge,
    BadgeCheck,
    BadgeMinus,
    BadgePercent,
    BadgeX,
    Bell,
    BookOpen,
    Bot,
    Brain,
    Cable,
    CalendarClock,
    Cat,
    Check,
    CheckCircle,
    CheckSquare,
    ChevronDown,
    ChevronLeft,
    ChevronRight,
    ChevronsDownUp,
    Circle,
    CirclePile,
    Clock,
    Cloud,
    CloudHail,
    CloudSun,
    Code2,
    Copy,
    CornerDownLeft,
    Cpu,
    Database,
    Docker,
    Download,
    Eye,
    EyeOff,
    ExternalLink,
    FaceSlightlySmilingPlus,
    File,
    FileArchive,
    FileAudio,
    FileCode,
    FileImage,
    FileJson,
    FileLock,
    FilePlay,
    FilePlus,
    FileSpreadsheet,
    FileTerminal,
    FileText,
    FileVideo,
    FolderArchive,
    FolderSync,
    FolderInput,
    Folder,
    FolderPlus,
    FolderOpen,
    Gauge,
    GitFork,
    Gpu,
    GraphStar,
    Grip,
    Hash,
    HardDrive,
    HelpCircle,
    History,
    Home,
    IceCreamCone,
    Image,
    Info,
    Inbox,
    Key,
    KeyRound,
    Keyboard,
    Layers,
    LayoutList,
    Leaf,
    ListChecks,
    ListFilter,
    ListTree,
    Link2,
    LoaderCircle,
    LoaderPinwheel,
    Lock,
    MessageSquare,
    MoonStar,
    MoreVertical,
    Monitor,
    Moon,
    MemoryStick,
    Network,
    Package,
    Palette,
    PanelLeft,
    PanelLeftClose,
    PanelRight,
    PanelRightClose,
    PawPrint,
    Pencil,
    Pause,
    PiggyBank,
    Pin,
    Play,
    Plus,
    Power,
    Puzzle,
    Radar,
    Radio,
    RefreshCcw,
    RefreshCw,
    RotateCcw,
    Rocket,
    Save,
    Search,
    Scissors,
    Send,
    Server,
    ServerCog,
    Settings,
    Shield,
    ShieldAlert,
    ShieldCheck,
    ShieldOff,
    Snowflake,
    Sparkles,
    SplitSquareHorizontal,
    SplitSquareVertical,
    Sprout,
    Square,
    Star,
    StopCircle,
    Sun,
    SunDim,
    Terminal,
    Trash2,
    Upload,
    Webhook,
    Wifi,
    WifiOff,
    Wrench,
    WrapText,
    X,
    Zap,
}

impl LucideIcon {
    /// Resolves plugin-facing Lucide names without case or separator sensitivity.
    pub(crate) fn from_plugin_name(name: &str) -> Self {
        let normalized = name
            .chars()
            .filter(|character| character.is_ascii_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect::<String>();
        match normalized.as_str() {
            "activity" => Self::Activity,
            "alertcircle" => Self::AlertCircle,
            "alerttriangle" => Self::AlertTriangle,
            "apple" => Self::Apple,
            "appwindow" | "layoutdashboard" => Self::AppWindow,
            "archive" => Self::Archive,
            "arrowdown" => Self::ArrowDown,
            "arrowdownright" => Self::ArrowDownRight,
            "arrowdownaz" => Self::ArrowDownAZ,
            "arrowleftright" => Self::ArrowLeftRight,
            "arrowright" => Self::ArrowRight,
            "arrowup" => Self::ArrowUp,
            "arrowupdown" => Self::ArrowUpDown,
            "arrowupaz" => Self::ArrowUpAZ,
            "bell" => Self::Bell,
            "bookopen" => Self::BookOpen,
            "bot" => Self::Bot,
            "brain" => Self::Brain,
            "cable" => Self::Cable,
            "calendarclock" => Self::CalendarClock,
            "cat" => Self::Cat,
            "check" => Self::Check,
            "checkcircle" => Self::CheckCircle,
            "checksquare" => Self::CheckSquare,
            "chevrondown" => Self::ChevronDown,
            "chevronleft" => Self::ChevronLeft,
            "chevronright" => Self::ChevronRight,
            "chevronsdownup" | "collapseall" | "collapse-all" => Self::ChevronsDownUp,
            "circle" => Self::Circle,
            "circlepile" => Self::CirclePile,
            "clock" => Self::Clock,
            "cloud" => Self::Cloud,
            "cloudhail" => Self::CloudHail,
            "cloudsun" => Self::CloudSun,
            "code" | "code2" => Self::Code2,
            "copy" => Self::Copy,
            "cornerdownleft" => Self::CornerDownLeft,
            "cpu" => Self::Cpu,
            "database" => Self::Database,
            "docker" => Self::Docker,
            "download" => Self::Download,
            "eye" => Self::Eye,
            "eyeoff" => Self::EyeOff,
            "externallink" => Self::ExternalLink,
            "faceslightlysmilingplus" => Self::FaceSlightlySmilingPlus,
            "file" => Self::File,
            "filearchive" => Self::FileArchive,
            "fileaudio" => Self::FileAudio,
            "filecode" => Self::FileCode,
            "fileimage" => Self::FileImage,
            "filejson" => Self::FileJson,
            "filelock" => Self::FileLock,
            "fileplay" => Self::FilePlay,
            "fileplus" => Self::FilePlus,
            "filespreadsheet" => Self::FileSpreadsheet,
            "fileterminal" => Self::FileTerminal,
            "filetext" => Self::FileText,
            "filevideo" => Self::FileVideo,
            "folderarchive" => Self::FolderArchive,
            "foldersync" => Self::FolderSync,
            "folderinput" => Self::FolderInput,
            "folder" => Self::Folder,
            "folderplus" => Self::FolderPlus,
            "folderopen" => Self::FolderOpen,
            "gauge" => Self::Gauge,
            "gitfork" => Self::GitFork,
            "gpu" => Self::Gpu,
            "graphstar" => Self::GraphStar,
            "grip" => Self::Grip,
            "hash" => Self::Hash,
            "harddrive" => Self::HardDrive,
            "helpcircle" => Self::HelpCircle,
            "history" => Self::History,
            "home" => Self::Home,
            "icecreamcone" => Self::IceCreamCone,
            "image" => Self::Image,
            "info" => Self::Info,
            "inbox" => Self::Inbox,
            "key" => Self::Key,
            "keyround" => Self::KeyRound,
            "keyboard" => Self::Keyboard,
            "layers" => Self::Layers,
            "layoutlist" => Self::LayoutList,
            "leaf" => Self::Leaf,
            "listchecks" => Self::ListChecks,
            "listfilter" => Self::ListFilter,
            "listtree" => Self::ListTree,
            "link" | "link2" => Self::Link2,
            "loader" | "loadercircle" => Self::LoaderCircle,
            "loaderpinwheel" => Self::LoaderPinwheel,
            "lock" => Self::Lock,
            "messagesquare" => Self::MessageSquare,
            "moonstar" => Self::MoonStar,
            "morevertical" => Self::MoreVertical,
            "monitor" => Self::Monitor,
            "moon" => Self::Moon,
            "memorystick" => Self::MemoryStick,
            "network" => Self::Network,
            "package" => Self::Package,
            "palette" => Self::Palette,
            "panelleft" => Self::PanelLeft,
            "panelleftclose" => Self::PanelLeftClose,
            "panelright" => Self::PanelRight,
            "panelrightclose" => Self::PanelRightClose,
            "pawprint" => Self::PawPrint,
            "pencil" => Self::Pencil,
            "pause" => Self::Pause,
            "piggybank" => Self::PiggyBank,
            "pin" => Self::Pin,
            "play" => Self::Play,
            "plus" => Self::Plus,
            "power" => Self::Power,
            "puzzle" => Self::Puzzle,
            "radar" => Self::Radar,
            "radio" => Self::Radio,
            "refreshccw" => Self::RefreshCcw,
            "refresh" | "refreshcw" => Self::RefreshCw,
            "rotateccw" => Self::RotateCcw,
            "rocket" => Self::Rocket,
            "save" => Self::Save,
            "search" => Self::Search,
            "scissors" => Self::Scissors,
            "send" => Self::Send,
            "server" => Self::Server,
            "servercog" => Self::ServerCog,
            "settings" => Self::Settings,
            "shield" => Self::Shield,
            "shieldalert" => Self::ShieldAlert,
            "shieldcheck" => Self::ShieldCheck,
            "shieldoff" => Self::ShieldOff,
            "snowflake" => Self::Snowflake,
            "sparkles" => Self::Sparkles,
            "splitsquarehorizontal" | "squaresplithorizontal" => Self::SplitSquareHorizontal,
            "splitsquarevertical" | "squaresplitvertical" => Self::SplitSquareVertical,
            "sprout" => Self::Sprout,
            "square" => Self::Square,
            "star" => Self::Star,
            "sun" => Self::Sun,
            "sundim" => Self::SunDim,
            "stopcircle" | "circlestop" => Self::StopCircle,
            "terminal" => Self::Terminal,
            "trash" | "trash2" => Self::Trash2,
            "upload" => Self::Upload,
            "webhook" => Self::Webhook,
            "wifi" => Self::Wifi,
            "wifioff" => Self::WifiOff,
            "wrench" => Self::Wrench,
            "wraptext" => Self::WrapText,
            "x" => Self::X,
            "zap" => Self::Zap,
            _ => Self::Puzzle,
        }
    }

    pub(crate) fn path(self) -> &'static str {
        match self {
            Self::Activity => "lucide/activity.svg",
            Self::AlertCircle => "lucide/alert-circle.svg",
            Self::AlertTriangle => "lucide/alert-triangle.svg",
            Self::Apple => "lucide/apple.svg",
            Self::AppWindow => "lucide/app-window.svg",
            Self::Archive => "lucide/archive.svg",
            Self::ArrowDown => "lucide/arrow-down.svg",
            Self::ArrowDownRight => "lucide/arrow-down-right.svg",
            Self::ArrowDownAZ => "lucide/arrow-down-a-z.svg",
            Self::ArrowLeftRight => "lucide/arrow-left-right.svg",
            Self::ArrowRight => "lucide/arrow-right.svg",
            Self::ArrowUp => "lucide/arrow-up.svg",
            Self::ArrowUpDown => "lucide/arrow-up-down.svg",
            Self::ArrowUpAZ => "lucide/arrow-up-a-z.svg",
            Self::Badge => "lucide/badge.svg",
            Self::BadgeCheck => "lucide/badge-check.svg",
            Self::BadgeMinus => "lucide/badge-minus.svg",
            Self::BadgePercent => "lucide/badge-percent.svg",
            Self::BadgeX => "lucide/badge-x.svg",
            Self::Bell => "lucide/bell.svg",
            Self::BookOpen => "lucide/book-open.svg",
            Self::Bot => "lucide/bot.svg",
            Self::Brain => "lucide/brain.svg",
            Self::Cable => "lucide/cable.svg",
            Self::CalendarClock => "lucide/calendar-clock.svg",
            Self::Cat => "lucide/cat.svg",
            Self::Check => "lucide/check.svg",
            Self::CheckCircle => "lucide/check-circle.svg",
            Self::CheckSquare => "lucide/check-square.svg",
            Self::ChevronDown => "lucide/chevron-down.svg",
            Self::ChevronLeft => "lucide/chevron-left.svg",
            Self::ChevronRight => "lucide/chevron-right.svg",
            Self::ChevronsDownUp => "lucide/chevrons-down-up.svg",
            Self::Circle => "lucide/circle.svg",
            Self::CirclePile => "lucide/circle-pile.svg",
            Self::Clock => "lucide/clock.svg",
            Self::Cloud => "lucide/cloud.svg",
            Self::CloudHail => "lucide/cloud-hail.svg",
            Self::CloudSun => "lucide/cloud-sun.svg",
            Self::Code2 => "lucide/code-2.svg",
            Self::Copy => "lucide/copy.svg",
            Self::CornerDownLeft => "lucide/corner-down-left.svg",
            Self::Cpu => "lucide/cpu.svg",
            Self::Database => "lucide/database.svg",
            Self::Docker => "material-icons/docker.svg",
            Self::Download => "lucide/download.svg",
            Self::Eye => "lucide/eye.svg",
            Self::EyeOff => "lucide/eye-off.svg",
            Self::ExternalLink => "lucide/external-link.svg",
            Self::FaceSlightlySmilingPlus => "lucide/face-slightly-smiling-plus.svg",
            Self::File => "lucide/file.svg",
            Self::FileArchive => "lucide/file-archive.svg",
            Self::FileAudio => "lucide/file-audio.svg",
            Self::FileCode => "lucide/file-code.svg",
            Self::FileImage => "lucide/file-image.svg",
            Self::FileJson => "lucide/file-json.svg",
            Self::FileLock => "lucide/file-lock.svg",
            Self::FilePlay => "lucide/file-play.svg",
            Self::FilePlus => "lucide/file-plus.svg",
            Self::FileSpreadsheet => "lucide/file-spreadsheet.svg",
            Self::FileTerminal => "lucide/file-terminal.svg",
            Self::FileText => "lucide/file-text.svg",
            Self::FileVideo => "lucide/file-video.svg",
            Self::FolderArchive => "lucide/folder-archive.svg",
            Self::FolderSync => "lucide/folder-sync.svg",
            Self::FolderInput => "lucide/folder-input.svg",
            Self::Folder => "lucide/folder.svg",
            Self::FolderPlus => "lucide/folder-plus.svg",
            Self::FolderOpen => "lucide/folder-open.svg",
            Self::Gauge => "lucide/gauge.svg",
            Self::GitFork => "lucide/git-fork.svg",
            Self::Gpu => "lucide/gpu.svg",
            Self::GraphStar => "lucide/graph-star.svg",
            Self::Grip => "lucide/grip.svg",
            Self::Hash => "lucide/hash.svg",
            Self::HardDrive => "lucide/hard-drive.svg",
            Self::HelpCircle => "lucide/help-circle.svg",
            Self::History => "lucide/history.svg",
            Self::Home => "lucide/home.svg",
            Self::IceCreamCone => "lucide/ice-cream-cone.svg",
            Self::Image => "lucide/image.svg",
            Self::Info => "lucide/info.svg",
            Self::Inbox => "lucide/inbox.svg",
            Self::Key => "lucide/key.svg",
            Self::KeyRound => "lucide/key-round.svg",
            Self::Keyboard => "lucide/keyboard.svg",
            Self::Layers => "lucide/layers.svg",
            Self::LayoutList => "lucide/layout-list.svg",
            Self::Leaf => "lucide/leaf.svg",
            Self::ListChecks => "lucide/list-checks.svg",
            Self::ListFilter => "lucide/list-filter.svg",
            Self::ListTree => "lucide/list-tree.svg",
            Self::Link2 => "lucide/link-2.svg",
            Self::LoaderCircle => "lucide/loader-circle.svg",
            Self::LoaderPinwheel => "lucide/loader-pinwheel.svg",
            Self::Lock => "lucide/lock.svg",
            Self::MessageSquare => "lucide/message-square.svg",
            Self::MoonStar => "lucide/moon-star.svg",
            Self::MoreVertical => "lucide/more-vertical.svg",
            Self::Monitor => "lucide/monitor.svg",
            Self::Moon => "lucide/moon.svg",
            Self::MemoryStick => "lucide/memory-stick.svg",
            Self::Network => "lucide/network.svg",
            Self::Package => "lucide/package.svg",
            Self::Palette => "lucide/palette.svg",
            Self::PanelLeft => "lucide/panel-left.svg",
            Self::PanelLeftClose => "lucide/panel-left-close.svg",
            Self::PanelRight => "lucide/panel-right.svg",
            Self::PanelRightClose => "lucide/panel-right-close.svg",
            Self::PawPrint => "lucide/paw-print.svg",
            Self::Pencil => "lucide/pencil.svg",
            Self::Pause => "lucide/pause.svg",
            Self::PiggyBank => "lucide/piggy-bank.svg",
            Self::Pin => "lucide/pin.svg",
            Self::Play => "lucide/play.svg",
            Self::Plus => "lucide/plus.svg",
            Self::Power => "lucide/power.svg",
            Self::Puzzle => "lucide/puzzle.svg",
            Self::Radar => "lucide/radar.svg",
            Self::Radio => "lucide/radio.svg",
            Self::RefreshCcw => "lucide/refresh-ccw.svg",
            Self::RefreshCw => "lucide/refresh-cw.svg",
            Self::RotateCcw => "lucide/rotate-ccw.svg",
            Self::Rocket => "lucide/rocket.svg",
            Self::Save => "lucide/save.svg",
            Self::Search => "lucide/search.svg",
            Self::Scissors => "lucide/scissors.svg",
            Self::Send => "lucide/send.svg",
            Self::Server => "lucide/server.svg",
            Self::ServerCog => "lucide/server-cog.svg",
            Self::Settings => "lucide/settings.svg",
            Self::Shield => "lucide/shield.svg",
            Self::ShieldAlert => "lucide/shield-alert.svg",
            Self::ShieldCheck => "lucide/shield-check.svg",
            Self::ShieldOff => "lucide/shield-off.svg",
            Self::Snowflake => "lucide/snowflake.svg",
            Self::Sparkles => "lucide/sparkles.svg",
            Self::SplitSquareHorizontal => "lucide/square-split-horizontal.svg",
            Self::SplitSquareVertical => "lucide/square-split-vertical.svg",
            Self::Sprout => "lucide/sprout.svg",
            Self::Square => "lucide/square.svg",
            Self::Star => "lucide/star.svg",
            Self::StopCircle => "lucide/circle-stop.svg",
            Self::Sun => "lucide/sun.svg",
            Self::SunDim => "lucide/sun-dim.svg",
            Self::Terminal => "lucide/terminal.svg",
            Self::Trash2 => "lucide/trash-2.svg",
            Self::Upload => "lucide/upload.svg",
            Self::Webhook => "lucide/webhook.svg",
            Self::Wifi => "lucide/wifi.svg",
            Self::WifiOff => "lucide/wifi-off.svg",
            Self::Wrench => "lucide/wrench.svg",
            Self::WrapText => "lucide/wrap-text.svg",
            Self::X => "lucide/x.svg",
            Self::Zap => "lucide/zap.svg",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct DistroIcon {
    pub(crate) id: &'static str,
    pub(crate) name: &'static str,
    pub(crate) path: &'static str,
    pub(crate) bytes: &'static [u8],
}

// Distribution artwork is bundled with source attribution and brand usage notes.
pub(crate) const DISTRO_ICONS: &[DistroIcon] = &[
    DistroIcon {
        id: "ubuntu",
        name: "Ubuntu",
        path: "distro-icons/ubuntu.svg",
        bytes: include_bytes!("../resources/distro-icons/ubuntu.svg"),
    },
    DistroIcon {
        id: "archlinux",
        name: "Arch Linux",
        path: "distro-icons/archlinux.svg",
        bytes: include_bytes!("../resources/distro-icons/archlinux.svg"),
    },
    DistroIcon {
        id: "debian",
        name: "Debian",
        path: "distro-icons/debian.svg",
        bytes: include_bytes!("../resources/distro-icons/debian.svg"),
    },
    DistroIcon {
        id: "gentoo",
        name: "Gentoo",
        path: "distro-icons/gentoo.svg",
        bytes: include_bytes!("../resources/distro-icons/gentoo.svg"),
    },
    DistroIcon {
        id: "nixos",
        name: "NixOS",
        path: "distro-icons/nixos.svg",
        bytes: include_bytes!("../resources/distro-icons/nixos.svg"),
    },
    DistroIcon {
        id: "rocky",
        name: "Rocky Linux",
        path: "distro-icons/rocky.svg",
        bytes: include_bytes!("../resources/distro-icons/rocky.svg"),
    },
    DistroIcon {
        id: "linuxmint",
        name: "Linux Mint",
        path: "distro-icons/linuxmint.svg",
        bytes: include_bytes!("../resources/distro-icons/linuxmint.svg"),
    },
    DistroIcon {
        id: "openbmc",
        name: "OpenBMC",
        path: "distro-icons/openbmc.svg",
        bytes: include_bytes!("../resources/distro-icons/openbmc.svg"),
    },
    DistroIcon {
        id: "openeuler",
        name: "openEuler",
        path: "distro-icons/openeuler.svg",
        bytes: include_bytes!("../resources/distro-icons/openeuler.svg"),
    },
    DistroIcon {
        id: "uos",
        name: "UnionTech OS",
        path: "distro-icons/uos.svg",
        bytes: include_bytes!("../resources/distro-icons/uos.svg"),
    },
    DistroIcon {
        id: "rhel",
        name: "Red Hat",
        path: "distro-icons/rhel.svg",
        bytes: include_bytes!("../resources/distro-icons/rhel.svg"),
    },
    DistroIcon {
        id: "centos",
        name: "CentOS",
        path: "distro-icons/centos.svg",
        bytes: include_bytes!("../resources/distro-icons/centos.svg"),
    },
    DistroIcon {
        id: "almalinux",
        name: "AlmaLinux",
        path: "distro-icons/almalinux.svg",
        bytes: include_bytes!("../resources/distro-icons/almalinux.svg"),
    },
    DistroIcon {
        id: "fedora",
        name: "Fedora",
        path: "distro-icons/fedora.svg",
        bytes: include_bytes!("../resources/distro-icons/fedora.svg"),
    },
    DistroIcon {
        // `SUSE` alone covers both `openSUSE Leap` (matched by id) and
        // `SUSE Linux Enterprise Server`, whose PRETTY_NAME never says "open".
        id: "opensuse",
        name: "SUSE",
        path: "distro-icons/opensuse.svg",
        bytes: include_bytes!("../resources/distro-icons/opensuse.svg"),
    },
    DistroIcon {
        id: "kali",
        name: "Kali Linux",
        path: "distro-icons/kali.svg",
        bytes: include_bytes!("../resources/distro-icons/kali.svg"),
    },
    DistroIcon {
        id: "alpine",
        name: "Alpine Linux",
        path: "distro-icons/alpine.svg",
        bytes: include_bytes!("../resources/distro-icons/alpine.svg"),
    },
    DistroIcon {
        id: "deepin",
        name: "Deepin",
        path: "distro-icons/deepin.svg",
        bytes: include_bytes!("../resources/distro-icons/deepin.svg"),
    },
    DistroIcon {
        // `raspbian` is the former name of the same distribution, so one
        // entry matches both the `ID=raspberrypi` and the legacy `ID=raspbian`
        // os-release forms without listing the artwork twice in the picker.
        id: "raspbian",
        name: "Raspberry Pi OS",
        path: "distro-icons/raspberrypi.svg",
        bytes: include_bytes!("../resources/distro-icons/raspberrypi.svg"),
    },
    DistroIcon {
        id: "opencloudos",
        name: "OpenCloudOS",
        path: "distro-icons/opencloudos.svg",
        bytes: include_bytes!("../resources/distro-icons/opencloudos.svg"),
    },
    DistroIcon {
        id: "openkylin",
        name: "openKylin",
        path: "distro-icons/openkylin.svg",
        bytes: include_bytes!("../resources/distro-icons/openkylin.svg"),
    },
    DistroIcon {
        id: "anolis",
        name: "Anolis OS",
        path: "distro-icons/anolis.svg",
        bytes: include_bytes!("../resources/distro-icons/anolis.svg"),
    },
    DistroIcon {
        id: "kylin",
        name: "Kylin",
        path: "distro-icons/kylin.svg",
        bytes: include_bytes!("../resources/distro-icons/kylin.svg"),
    },
    DistroIcon {
        id: "ami",
        name: "AMI",
        path: "distro-icons/ami.svg",
        bytes: include_bytes!("../resources/distro-icons/ami.svg"),
    },
];

pub(crate) struct NativeAssets;

impl AssetSource for NativeAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some((_, face)) = SVG_FONTS.iter().find(|(name, _)| *name == path) {
            return face.load().map(|bytes| Some(Cow::Owned(bytes)));
        }
        if let Some(icon) = DISTRO_ICONS.iter().find(|icon| icon.path == path) {
            return Ok(Some(Cow::Borrowed(icon.bytes)));
        }
        if let Some(bytes) = oxideterm_gpui_ui::file_icons::load_asset(path) {
            return Ok(Some(Cow::Borrowed(bytes)));
        }
        let svg = match path {
            "icons/oxide-mark.svg" => include_str!("../resources/icons/oxide-mark.svg"),
            "window-controls/minimize.svg" => WINDOW_CONTROL_MINIMIZE,
            "window-controls/maximize.svg" => WINDOW_CONTROL_MAXIMIZE,
            "window-controls/restore.svg" => WINDOW_CONTROL_RESTORE,
            "window-controls/close.svg" => WINDOW_CONTROL_CLOSE,
            "lucide/activity.svg" => ACTIVITY,
            "lucide/alert-circle.svg" => ALERT_CIRCLE,
            "lucide/alert-triangle.svg" => ALERT_TRIANGLE,
            "lucide/apple.svg" => APPLE,
            "lucide/app-window.svg" => APP_WINDOW,
            "lucide/archive.svg" => ARCHIVE,
            "lucide/arrow-down.svg" => ARROW_DOWN,
            "lucide/arrow-down-right.svg" => ARROW_DOWN_RIGHT,
            "lucide/arrow-down-a-z.svg" => ARROW_DOWN_A_Z,
            "lucide/arrow-left-right.svg" => ARROW_LEFT_RIGHT,
            "lucide/arrow-right.svg" => ARROW_RIGHT,
            "lucide/arrow-up.svg" => ARROW_UP,
            "lucide/arrow-up-down.svg" => ARROW_UP_DOWN,
            "lucide/arrow-up-a-z.svg" => ARROW_UP_A_Z,
            "lucide/badge.svg" => BADGE,
            "lucide/badge-check.svg" => BADGE_CHECK,
            "lucide/badge-minus.svg" => BADGE_MINUS,
            "lucide/badge-percent.svg" => BADGE_PERCENT,
            "lucide/badge-x.svg" => BADGE_X,
            "lucide/bell.svg" => BELL,
            "lucide/book-open.svg" => BOOK_OPEN,
            "lucide/bot.svg" => BOT,
            "lucide/brain.svg" => BRAIN,
            "lucide/cable.svg" => CABLE,
            "lucide/calendar-clock.svg" => CALENDAR_CLOCK,
            "lucide/cat.svg" => CAT,
            "lucide/check.svg" => CHECK,
            "lucide/check-circle.svg" => CHECK_CIRCLE,
            "lucide/check-square.svg" => CHECK_SQUARE,
            "lucide/chevron-down.svg" => CHEVRON_DOWN,
            "lucide/chevron-left.svg" => CHEVRON_LEFT,
            "lucide/chevron-right.svg" => CHEVRON_RIGHT,
            "lucide/chevrons-down-up.svg" => CHEVRONS_DOWN_UP,
            "lucide/circle.svg" => CIRCLE,
            "lucide/circle-pile.svg" => CIRCLE_PILE,
            "lucide/clock.svg" => CLOCK,
            "lucide/cloud.svg" => CLOUD,
            "lucide/cloud-hail.svg" => CLOUD_HAIL,
            "lucide/cloud-sun.svg" => CLOUD_SUN,
            "lucide/code-2.svg" => CODE_2,
            "lucide/copy.svg" => COPY,
            "lucide/corner-down-left.svg" => CORNER_DOWN_LEFT,
            "lucide/cpu.svg" => CPU,
            "lucide/database.svg" => DATABASE,
            "lucide/download.svg" => DOWNLOAD,
            "lucide/edit-3.svg" => EDIT_3,
            "lucide/eye.svg" => EYE,
            "lucide/eye-off.svg" => EYE_OFF,
            "lucide/external-link.svg" => EXTERNAL_LINK,
            "lucide/face-slightly-smiling-plus.svg" => FACE_SLIGHTLY_SMILING_PLUS,
            "lucide/file.svg" => FILE,
            "lucide/file-play.svg" => FILE_PLAY,
            "lucide/file-archive.svg" => FILE_ARCHIVE,
            "lucide/file-audio.svg" => FILE_AUDIO,
            "lucide/file-code.svg" => FILE_CODE,
            "lucide/file-code-2.svg" => FILE_CODE_2,
            "lucide/file-cog.svg" => FILE_COG,
            "lucide/file-image.svg" => FILE_IMAGE,
            "lucide/file-json.svg" => FILE_JSON,
            "lucide/file-json-2.svg" => FILE_JSON_2,
            "lucide/file-lock.svg" => FILE_LOCK,
            "lucide/file-plus.svg" => FILE_PLUS,
            "lucide/file-spreadsheet.svg" => FILE_SPREADSHEET,
            "lucide/file-terminal.svg" => FILE_TERMINAL,
            "lucide/file-text.svg" => FILE_TEXT,
            "lucide/file-video.svg" => FILE_VIDEO,
            "lucide/folder-archive.svg" => FOLDER_ARCHIVE,
            "lucide/folder-sync.svg" => FOLDER_SYNC,
            "lucide/folder-input.svg" => FOLDER_INPUT,
            "lucide/folder.svg" => FOLDER,
            "lucide/folder-git.svg" => FOLDER_GIT,
            "lucide/folder-git-2.svg" => FOLDER_GIT_2,
            "lucide/folder-open.svg" => FOLDER_OPEN,
            "lucide/folder-plus.svg" => FOLDER_PLUS,
            "lucide/gauge.svg" => GAUGE,
            "lucide/git-fork.svg" => GIT_FORK,
            "lucide/gpu.svg" => GPU,
            "lucide/graph-star.svg" => GRAPH_STAR,
            "lucide/grip.svg" => GRIP,
            "lucide/hash.svg" => HASH,
            "lucide/hard-drive.svg" => HARD_DRIVE,
            "lucide/help-circle.svg" => HELP_CIRCLE,
            "lucide/history.svg" => HISTORY,
            "lucide/home.svg" => HOME,
            "lucide/ice-cream-cone.svg" => ICE_CREAM_CONE,
            "lucide/image.svg" => IMAGE,
            "lucide/info.svg" => INFO,
            "lucide/inbox.svg" => INBOX,
            "lucide/key.svg" => KEY,
            "lucide/key-round.svg" => KEY_ROUND,
            "lucide/keyboard.svg" => KEYBOARD,
            "lucide/layers.svg" => LAYERS,
            "lucide/layout-list.svg" => LAYOUT_LIST,
            "lucide/leaf.svg" => LEAF,
            "lucide/link.svg" => LINK,
            "lucide/link-2.svg" => LINK_2,
            "lucide/loader-circle.svg" => LOADER_CIRCLE,
            "lucide/loader-pinwheel.svg" => LOADER_PINWHEEL,
            "lucide/lock.svg" => LOCK,
            "lucide/message-square.svg" => MESSAGE_SQUARE,
            "lucide/moon-star.svg" => MOON_STAR,
            "lucide/list-tree.svg" => LIST_TREE,
            "lucide/list-checks.svg" => LIST_CHECKS,
            "lucide/list-filter.svg" => LIST_FILTER,
            "lucide/more-horizontal.svg" => MORE_HORIZONTAL,
            "lucide/more-vertical.svg" => MORE_VERTICAL,
            "lucide/monitor.svg" => MONITOR,
            "lucide/moon.svg" => MOON,
            "lucide/memory-stick.svg" => MEMORY_STICK,
            "lucide/network.svg" => NETWORK,
            "lucide/package.svg" => PACKAGE,
            "lucide/palette.svg" => PALETTE,
            "lucide/panel-left.svg" => PANEL_LEFT,
            "lucide/panel-left-close.svg" => PANEL_LEFT_CLOSE,
            "lucide/panel-right.svg" => PANEL_RIGHT,
            "lucide/panel-right-close.svg" => PANEL_RIGHT_CLOSE,
            "lucide/paw-print.svg" => PAW_PRINT,
            "lucide/pencil.svg" => PENCIL,
            "lucide/pin.svg" => PIN,
            "lucide/pause.svg" => PAUSE,
            "lucide/piggy-bank.svg" => PIGGY_BANK,
            "lucide/play.svg" => PLAY,
            "lucide/plus.svg" => PLUS,
            "lucide/power.svg" => POWER,
            "lucide/puzzle.svg" => PUZZLE,
            "lucide/radar.svg" => RADAR,
            "lucide/radio.svg" => RADIO,
            "lucide/refresh-ccw.svg" => REFRESH_CCW,
            "lucide/refresh-cw.svg" => REFRESH_CW,
            "lucide/rotate-ccw.svg" => ROTATE_CCW,
            "lucide/rocket.svg" => ROCKET,
            "lucide/save.svg" => SAVE,
            "lucide/search.svg" => SEARCH,
            "lucide/scissors.svg" => SCISSORS,
            "lucide/send.svg" => SEND,
            "lucide/server.svg" => SERVER,
            "lucide/server-cog.svg" => SERVER_COG,
            "lucide/settings.svg" => SETTINGS,
            "lucide/shield.svg" => SHIELD,
            "lucide/shield-alert.svg" => SHIELD_ALERT,
            "lucide/shield-check.svg" => SHIELD_CHECK,
            "lucide/shield-off.svg" => SHIELD_OFF,
            "lucide/shield-question.svg" => SHIELD_QUESTION,
            "lucide/snowflake.svg" => SNOWFLAKE,
            "lucide/sparkles.svg" => SPARKLES,
            "lucide/square-split-horizontal.svg" => SQUARE_SPLIT_HORIZONTAL,
            "lucide/square-split-vertical.svg" => SQUARE_SPLIT_VERTICAL,
            "lucide/sprout.svg" => SPROUT,
            "lucide/square.svg" => SQUARE,
            "lucide/star.svg" => STAR,
            "lucide/circle-stop.svg" => CIRCLE_STOP,
            "lucide/sun.svg" => SUN,
            "lucide/sun-dim.svg" => SUN_DIM,
            "lucide/terminal.svg" => TERMINAL,
            "lucide/trash-2.svg" => TRASH_2,
            "lucide/upload.svg" => UPLOAD,
            "lucide/webhook.svg" => WEBHOOK,
            "lucide/wifi.svg" => WIFI,
            "lucide/wifi-off.svg" => WIFI_OFF,
            "lucide/wrench.svg" => WRENCH,
            "lucide/wrap-text.svg" => WRAP_TEXT,
            "lucide/x.svg" => X,
            "lucide/zap.svg" => ZAP,
            _ => return Ok(None),
        };
        Ok(Some(Cow::Borrowed(svg.as_bytes())))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        if path == "fonts" {
            return Ok(SVG_FONTS
                .iter()
                .map(|(path, _)| SharedString::from(*path))
                .collect());
        }
        if path == "lucide" {
            return Ok([
                "activity.svg",
                "alert-circle.svg",
                "alert-triangle.svg",
                "apple.svg",
                "app-window.svg",
                "archive.svg",
                "arrow-down.svg",
                "arrow-down-right.svg",
                "arrow-down-a-z.svg",
                "arrow-left-right.svg",
                "arrow-up.svg",
                "arrow-up-down.svg",
                "arrow-up-a-z.svg",
                "badge.svg",
                "badge-check.svg",
                "badge-minus.svg",
                "badge-percent.svg",
                "badge-x.svg",
                "bell.svg",
                "book-open.svg",
                "bot.svg",
                "brain.svg",
                "cable.svg",
                "cat.svg",
                "check.svg",
                "check-circle.svg",
                "check-square.svg",
                "chevron-down.svg",
                "chevron-left.svg",
                "chevron-right.svg",
                "chevrons-down-up.svg",
                "circle-pile.svg",
                "clock.svg",
                "cloud.svg",
                "cloud-hail.svg",
                "cloud-sun.svg",
                "code-2.svg",
                "copy.svg",
                "corner-down-left.svg",
                "cpu.svg",
                "download.svg",
                "edit-3.svg",
                "eye.svg",
                "eye-off.svg",
                "external-link.svg",
                "face-slightly-smiling-plus.svg",
                "file.svg",
                "file-archive.svg",
                "file-audio.svg",
                "file-code.svg",
                "file-code-2.svg",
                "file-cog.svg",
                "file-image.svg",
                "file-json.svg",
                "file-json-2.svg",
                "file-lock.svg",
                "file-plus.svg",
                "file-spreadsheet.svg",
                "file-terminal.svg",
                "file-text.svg",
                "file-video.svg",
                "folder-archive.svg",
                "folder-sync.svg",
                "folder-input.svg",
                "folder.svg",
                "folder-git.svg",
                "folder-git-2.svg",
                "folder-open.svg",
                "folder-plus.svg",
                "gauge.svg",
                "git-fork.svg",
                "grip.svg",
                "hash.svg",
                "hard-drive.svg",
                "help-circle.svg",
                "history.svg",
                "home.svg",
                "ice-cream-cone.svg",
                "image.svg",
                "info.svg",
                "inbox.svg",
                "key.svg",
                "key-round.svg",
                "keyboard.svg",
                "layers.svg",
                "layout-list.svg",
                "leaf.svg",
                "link.svg",
                "link-2.svg",
                "loader-circle.svg",
                "loader-pinwheel.svg",
                "lock.svg",
                "list-tree.svg",
                "list-checks.svg",
                "list-filter.svg",
                "memory-stick.svg",
                "message-square.svg",
                "moon-star.svg",
                "more-horizontal.svg",
                "more-vertical.svg",
                "monitor.svg",
                "network.svg",
                "package.svg",
                "palette.svg",
                "panel-left.svg",
                "panel-left-close.svg",
                "panel-right.svg",
                "panel-right-close.svg",
                "paw-print.svg",
                "pencil.svg",
                "pin.svg",
                "pause.svg",
                "piggy-bank.svg",
                "play.svg",
                "plus.svg",
                "power.svg",
                "puzzle.svg",
                "radar.svg",
                "radio.svg",
                "refresh-ccw.svg",
                "refresh-cw.svg",
                "rotate-ccw.svg",
                "rocket.svg",
                "save.svg",
                "search.svg",
                "scissors.svg",
                "server.svg",
                "settings.svg",
                "shield.svg",
                "shield-alert.svg",
                "shield-check.svg",
                "shield-off.svg",
                "shield-question.svg",
                "snowflake.svg",
                "sparkles.svg",
                "square-split-horizontal.svg",
                "square-split-vertical.svg",
                "sprout.svg",
                "square.svg",
                "circle-stop.svg",
                "sun.svg",
                "sun-dim.svg",
                "terminal.svg",
                "trash-2.svg",
                "upload.svg",
                "webhook.svg",
                "wifi.svg",
                "wifi-off.svg",
                "wrench.svg",
                "x.svg",
                "zap.svg",
            ]
            .into_iter()
            .map(SharedString::from)
            .collect());
        }
        Ok(Vec::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distribution_assets_render_in_color_through_the_native_image_pipeline() {
        let assets = NativeAssets;
        let renderer = gpui::SvgRenderer::new(std::sync::Arc::new(NativeAssets));
        for icon in DISTRO_ICONS {
            let bytes = assets
                .load(icon.path)
                .unwrap()
                .expect("bundled distribution icon");
            let svg = renderer.parse_svg(&bytes).unwrap();
            let image = renderer
                .render_parsed(
                    &svg,
                    gpui::SvgSize::Size(gpui::Size::new(
                        gpui::DevicePixels(24),
                        gpui::DevicePixels(24),
                    )),
                )
                .unwrap();
            assert!(
                image.as_bytes(0).unwrap().chunks_exact(4).any(|pixel| {
                    let brightest = pixel[0].max(pixel[1]).max(pixel[2]);
                    let darkest = pixel[0].min(pixel[1]).min(pixel[2]);
                    pixel[3] > 128 && brightest - darkest > 20
                }),
                "{} lost its brand colors",
                icon.id
            );
        }
    }

    #[test]
    fn svg_font_assets_are_loadable_and_keep_latin_and_cjk_coverage() {
        let assets = NativeAssets;
        let paths = assets.list("fonts").unwrap();
        let expected = [
            (
                "fonts/JetBrainsMono/JetBrainsMonoNerdFontMono-Subset-Regular.ttf",
                oxideterm_settings::JETBRAINS_MONO_SUBSET_FAMILY,
                'A',
            ),
            (
                "fonts/MapleMono/MapleMono-NF-CN-Subset-Regular.ttf",
                oxideterm_settings::MAPLE_MONO_SUBSET_FAMILY,
                '中',
            ),
        ];
        assert_eq!(
            paths
                .iter()
                .map(|path| path.as_ref())
                .collect::<Vec<&str>>(),
            expected
                .iter()
                .map(|(path, _, _)| *path)
                .collect::<Vec<_>>()
        );
        for (path, family, glyph) in expected {
            let data = assets.load(path).unwrap().unwrap();
            let face = ttf_parser::Face::parse(&data, 0).unwrap();
            assert!(
                face.names()
                    .into_iter()
                    .any(|name| name.name_id == ttf_parser::name_id::FAMILY
                        && name.to_string().as_deref() == Some(family))
            );
            assert!(
                face.glyph_index(glyph).is_some(),
                "{family} must cover {glyph}"
            );
        }
    }
}

// Lucide icons are from lucide, licensed ISC. Settings navigation icons match
// the lucide-react v0.577.0 package used by the Tauri frontend.
// These four icons come from https://github.com/lucide-icons/lucide/tree/main/icons.
// ISC License — Copyright (c) 2026 Lucide Icons and Contributors
//
// Permission to use, copy, modify, and/or distribute this software for any
// purpose with or without fee is hereby granted, provided that the above
// copyright notice and this permission notice appear in all copies.
//
// THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES
// WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
// MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR
// ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
// WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN
// ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF
// OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.
const SERVER_COG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m10.852 14.772-.383.923"/><path d="M13.148 14.772a3 3 0 1 0-2.296-5.544l-.383-.923"/><path d="m13.148 9.228.383-.923"/><path d="m13.53 15.696-.382-.924a3 3 0 1 1-2.296-5.544"/><path d="m14.772 10.852.923-.383"/><path d="m14.772 13.148.923.383"/><path d="M4.5 10H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v4a2 2 0 0 1-2 2h-.5"/><path d="M4.5 14H4a2 2 0 0 0-2 2v4a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-4a2 2 0 0 0-2-2h-.5"/><path d="M6 18h.01"/><path d="M6 6h.01"/><path d="m9.228 10.852-.923-.383"/><path d="m9.228 13.148-.923.383"/></svg>"#;
const CALENDAR_CLOCK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M16 14v2.2l1.6 1"/><path d="M16 2v3"/><path d="M21 7.338V5a2 2 0 00-2-2H5a2 2 0 00-2 2v14a2 2 0 002 2h2.338"/><path d="M3 9h5.859"/><path d="M8 2v3"/><circle cx="16" cy="16" r="6"/></svg>"#;
const GPU: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M2 17h18a2 2 0 0 0 2-2V7a2 2 0 0 0-2-2H2"/><path d="M2 21V3"/><path d="M7 17v3a1 1 0 0 0 1 1h5a1 1 0 0 0 1-1v-3"/><circle cx="16" cy="11" r="2"/><circle cx="8" cy="11" r="2"/></svg>"#;
const PACKAGE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M11 21.73a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16V8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73z"/><path d="M12 22V12"/><polyline points="3.29 7 12 12 20.71 7"/><path d="m7.5 4.27 9 5.15"/></svg>"#;
const ACTIVITY: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M22 12h-2.48a2 2 0 0 0-1.93 1.46l-2.35 8.36a.25.25 0 0 1-.48 0L9.24 2.18a.25.25 0 0 0-.48 0l-2.35 8.36A2 2 0 0 1 4.49 12H2"/></svg>"#;
const ALERT_CIRCLE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="M12 8v4"/><path d="M12 16h.01"/></svg>"#;
const ALERT_TRIANGLE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3"/><path d="M12 9v4"/><path d="M12 17h.01"/></svg>"#;
const APP_WINDOW: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="4" width="20" height="16" rx="2"/><path d="M10 4v4"/><path d="M2 8h20"/><path d="M6 4v4"/></svg>"#;
const ARROW_DOWN: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 5v14"/><path d="m19 12-7 7-7-7"/></svg>"#;
const ARROW_DOWN_RIGHT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m7 7 10 10"/><path d="M17 7v10H7"/></svg>"#;
const ARROW_DOWN_A_Z: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m3 16 4 4 4-4"/><path d="M7 20V4"/><path d="M20 8h-5"/><path d="M15 10V6.5a2.5 2.5 0 0 1 5 0V10"/><path d="M15 14h5l-5 6h5"/></svg>"#;
const ARROW_LEFT_RIGHT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M8 3 4 7l4 4"/><path d="M4 7h16"/><path d="m16 21 4-4-4-4"/><path d="M20 17H4"/></svg>"#;
const ARROW_RIGHT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14"/><path d="m12 5 7 7-7 7"/></svg>"#;
const ARROW_UP: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m5 12 7-7 7 7"/><path d="M12 19V5"/></svg>"#;
const ARROW_UP_DOWN: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m21 16-4 4-4-4"/><path d="M17 20V4"/><path d="m3 8 4-4 4 4"/><path d="M7 4v16"/></svg>"#;
const ARROW_UP_A_Z: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m3 8 4-4 4 4"/><path d="M7 4v16"/><path d="M20 8h-5"/><path d="M15 10V6.5a2.5 2.5 0 0 1 5 0V10"/><path d="M15 14h5l-5 6h5"/></svg>"#;
const BELL: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M10.268 21a2 2 0 0 0 3.464 0"/><path d="M3.262 15.326A1 1 0 0 0 4 17h16a1 1 0 0 0 .74-1.673C19.41 13.956 18 12.499 18 8A6 6 0 0 0 6 8c0 4.499-1.411 5.956-2.738 7.326"/></svg>"#;
const BOOK_OPEN: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 7v14"/><path d="M3 18a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1h5a4 4 0 0 1 4 4 4 4 0 0 1 4-4h5a1 1 0 0 1 1 1v13a1 1 0 0 1-1 1h-6a3 3 0 0 0-3 3 3 3 0 0 0-3-3z"/></svg>"#;
const BOT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 8V4H8"/><rect width="16" height="12" x="4" y="8" rx="2"/><path d="M2 14h2"/><path d="M20 14h2"/><path d="M15 13v2"/><path d="M9 13v2"/></svg>"#;
const CABLE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M17 19a1 1 0 0 1-1-1v-2a2 2 0 0 1 2-2h2a2 2 0 0 1 2 2v2a1 1 0 0 1-1 1z"/><path d="M17 21v-2"/><path d="M19 14V6.5a1 1 0 0 0-7 0v11a1 1 0 0 1-7 0V10"/><path d="M21 21v-2"/><path d="M3 5V3"/><path d="M4 10a2 2 0 0 1-2-2V6a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2a2 2 0 0 1-2 2z"/><path d="M7 5V3"/></svg>"#;
const CHECK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 6 9 17l-5-5"/></svg>"#;
const CHECK_CIRCLE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m9 12 2 2 4-4"/><circle cx="12" cy="12" r="10"/></svg>"#;
const CHECK_SQUARE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m9 12 2 2 4-4"/><rect width="18" height="18" x="3" y="3" rx="2"/></svg>"#;
const CHEVRON_DOWN: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg>"#;
const CHEVRON_LEFT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m15 18-6-6 6-6"/></svg>"#;
const CHEVRON_RIGHT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m9 18 6-6-6-6"/></svg>"#;
const CHEVRONS_DOWN_UP: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m7 20 5-5 5 5"/><path d="m7 4 5 5 5-5"/></svg>"#;
const CIRCLE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/></svg>"#;
const CLOCK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><polyline points="12 6 12 12 16 14"/></svg>"#;
const CLOUD: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M17.5 19H9a7 7 0 1 1 6.71-9h1.79a4.5 4.5 0 1 1 0 9Z"/></svg>"#;
const CODE_2: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m18 16 4-4-4-4"/><path d="m6 8-4 4 4 4"/><path d="m14.5 4-5 16"/></svg>"#;
const COPY: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/></svg>"#;
const CORNER_DOWN_LEFT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="9 10 4 15 9 20"/><path d="M20 4v7a4 4 0 0 1-4 4H4"/></svg>"#;
const CPU: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 20v2"/><path d="M12 2v2"/><path d="M17 20v2"/><path d="M17 2v2"/><path d="M2 12h2"/><path d="M2 17h2"/><path d="M2 7h2"/><path d="M20 12h2"/><path d="M20 17h2"/><path d="M20 7h2"/><path d="M7 20v2"/><path d="M7 2v2"/><rect x="4" y="4" width="16" height="16" rx="2"/><rect x="8" y="8" width="8" height="8" rx="1"/></svg>"#;
const DATABASE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><ellipse cx="12" cy="5" rx="9" ry="3"/><path d="M3 5V19A9 3 0 0 0 21 19V5"/><path d="M3 12A9 3 0 0 0 21 12"/></svg>"#;
const DOWNLOAD: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3v12"/><path d="m7 10 5 5 5-5"/><path d="M5 21h14"/></svg>"#;
const EDIT_3: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M13 21h8"/><path d="M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z"/></svg>"#;
const EYE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0"/><circle cx="12" cy="12" r="3"/></svg>"#;
const EYE_OFF: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M10.733 5.076a10.744 10.744 0 0 1 11.205 6.575 1 1 0 0 1 0 .696 10.747 10.747 0 0 1-1.444 2.49"/><path d="M14.084 14.158a3 3 0 0 1-4.242-4.242"/><path d="M17.479 17.499a10.75 10.75 0 0 1-15.417-5.151 1 1 0 0 1 0-.696 10.75 10.75 0 0 1 4.446-5.143"/><path d="m2 2 20 20"/></svg>"#;
const EXTERNAL_LINK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 3h6v6"/><path d="M10 14 21 3"/><path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/></svg>"#;
const FILE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/></svg>"#;
const FILE_PLAY: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/><path d="m10 11 5 3-5 3v-6Z"/></svg>"#;
const FILE_ARCHIVE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M13.659 22H18a2 2 0 0 0 2-2V8a2.4 2.4 0 0 0-.706-1.706l-3.588-3.588A2.4 2.4 0 0 0 14 2H6a2 2 0 0 0-2 2v11.5"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M8 12v-1"/><path d="M8 18v-2"/><path d="M8 7V6"/><circle cx="8" cy="20" r="2"/></svg>"#;
const FILE_AUDIO: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 6.835V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.706.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2h-.343"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M2 19a2 2 0 0 1 4 0v1a2 2 0 0 1-4 0v-4a6 6 0 0 1 12 0v4a2 2 0 0 1-4 0v-1a2 2 0 0 1 4 0"/></svg>"#;
const FILE_CODE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M10 12.5 8 15l2 2.5"/><path d="m14 12.5 2 2.5-2 2.5"/></svg>"#;
const FILE_CODE_2: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 12.15V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.706.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2h-3.35"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="m5 16-3 3 3 3"/><path d="m9 22 3-3-3-3"/></svg>"#;
const FILE_COG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 8a1 1 0 0 1-1-1V2a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8z"/><path d="M20 8v12a2 2 0 0 1-2 2h-4.182"/><path d="m3.305 19.53.923-.382"/><path d="M4 10.592V4a2 2 0 0 1 2-2h8"/><path d="m4.228 16.852-.924-.383"/><path d="m5.852 15.228-.383-.923"/><path d="m5.852 20.772-.383.924"/><path d="m8.148 15.228.383-.923"/><path d="m8.53 21.696-.382-.924"/><path d="m9.773 16.852.922-.383"/><path d="m9.773 19.148.922.383"/><circle cx="7" cy="18" r="3"/></svg>"#;
const FILE_IMAGE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><circle cx="10" cy="12" r="2"/><path d="m20 17-1.296-1.296a2.41 2.41 0 0 0-3.408 0L9 22"/></svg>"#;
const FILE_JSON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M10 12a1 1 0 0 0-1 1v1a1 1 0 0 1-1 1 1 1 0 0 1 1 1v1a1 1 0 0 0 1 1"/><path d="M14 18a1 1 0 0 0 1-1v-1a1 1 0 0 1 1-1 1 1 0 0 1-1-1v-1a1 1 0 0 0-1-1"/></svg>"#;
const FILE_JSON_2: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M14 22h4a2 2 0 0 0 2-2V8a2.4 2.4 0 0 0-.706-1.706l-3.588-3.588A2.4 2.4 0 0 0 14 2H6a2 2 0 0 0-2 2v6"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M5 14a1 1 0 0 0-1 1v2a1 1 0 0 1-1 1 1 1 0 0 1 1 1v2a1 1 0 0 0 1 1"/><path d="M9 22a1 1 0 0 0 1-1v-2a1 1 0 0 1 1-1 1 1 0 0 1-1-1v-2a1 1 0 0 0-1-1"/></svg>"#;
const FILE_LOCK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 9.8V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.706.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2h-3"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M9 17v-2a2 2 0 0 0-4 0v2"/><rect width="8" height="5" x="3" y="17" rx="1"/></svg>"#;
const FILE_PLUS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M9 15h6"/><path d="M12 18v-6"/></svg>"#;
const FILE_SPREADSHEET: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M8 13h2"/><path d="M14 13h2"/><path d="M8 17h2"/><path d="M14 17h2"/></svg>"#;
const FILE_TERMINAL: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="m8 16 2-2-2-2"/><path d="M12 18h4"/></svg>"#;
const FILE_TEXT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M10 9H8"/><path d="M16 13H8"/><path d="M16 17H8"/></svg>"#;
const FILE_VIDEO: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M15.033 13.44a.647.647 0 0 1 0 1.12l-4.065 2.352a.645.645 0 0 1-.968-.56v-4.704a.645.645 0 0 1 .967-.56z"/></svg>"#;
const FOLDER_ARCHIVE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="15" cy="19" r="2"/><path d="M20.9 19.8A2 2 0 0 0 22 18V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2h5.1"/><path d="M15 11v-1"/><path d="M15 17v-2"/></svg>"#;
const FOLDER_SYNC: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 20H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H20a2 2 0 0 1 2 2v.5"/><path d="M12 10v4h4"/><path d="m12 14 1.535-1.605a5 5 0 0 1 8 1.5"/><path d="M22 22v-4h-4"/><path d="m22 18-1.535 1.605a5 5 0 0 1-8-1.5"/></svg>"#;
const FOLDER_INPUT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M2 9V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2A2 2 0 0 0 12.07 6H20a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H2"/><path d="M2 13h10"/><path d="m9 16 3-3-3-3"/></svg>"#;
const FOLDER: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/></svg>"#;
const FOLDER_GIT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="13" r="2"/><path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/><path d="M14 13h3"/><path d="M7 13h3"/></svg>"#;
const FOLDER_GIT_2: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M18 19a5 5 0 0 1-5-5v8"/><path d="M9 20H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H20a2 2 0 0 1 2 2v5"/><circle cx="13" cy="12" r="2"/><circle cx="20" cy="19" r="2"/></svg>"#;
const FOLDER_OPEN: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m6 14 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2"/></svg>"#;
const FOLDER_PLUS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 10v6"/><path d="M9 13h6"/><path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/></svg>"#;
const GAUGE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m12 14 4-4"/><path d="M3.34 19a10 10 0 1 1 17.32 0"/></svg>"#;
const GIT_FORK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="18" r="3"/><circle cx="6" cy="6" r="3"/><circle cx="18" cy="6" r="3"/><path d="M18 9v2c0 .6-.4 1-1 1H7c-.6 0-1-.4-1-1V9"/><path d="M12 12v3"/></svg>"#;
const GRAPH_STAR: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m12.342 9.316 1.764-3.527"/><path d="m12.59 14.545 2.35 3.759"/><path d="m13.982 12.332 4.03.447"/><path d="M5.414 17.586 8.88 14.12"/><path d="M9.025 9.742 5.317 5.505"/><circle cx="11" cy="12" r="3"/><circle cx="15" cy="4" r="2"/><circle cx="16" cy="20" r="2"/><circle cx="20" cy="13" r="2"/><circle cx="4" cy="19" r="2"/><circle cx="4" cy="4" r="2"/></svg>"#;
const HASH: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="4" x2="20" y1="9" y2="9"/><line x1="4" x2="20" y1="15" y2="15"/><line x1="10" x2="8" y1="3" y2="21"/><line x1="16" x2="14" y1="3" y2="21"/></svg>"#;
const HARD_DRIVE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M10 16h.01"/><path d="M2.212 11.577a2 2 0 0 0-.212.896V18a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-5.527a2 2 0 0 0-.212-.896L18.55 5.11A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z"/><path d="M21.946 12.013H2.054"/><path d="M6 16h.01"/></svg>"#;
const HELP_CIRCLE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="M9.09 9a3 3 0 0 1 5.83 1c0 2-3 3-3 3"/><path d="M12 17h.01"/></svg>"#;
const HISTORY: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/><path d="M3 3v5h5"/><path d="M12 7v5l4 2"/></svg>"#;
const HOME: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8"/><path d="M3 10a2 2 0 0 1 .709-1.528l7-5.999a2 2 0 0 1 2.582 0l7 5.999A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/></svg>"#;
const IMAGE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="18" x="3" y="3" rx="2" ry="2"/><circle cx="9" cy="9" r="2"/><path d="m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21"/></svg>"#;
const INFO: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="M12 16v-4"/><path d="M12 8h.01"/></svg>"#;
const INBOX: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="22 12 16 12 14 15 10 15 8 12 2 12"/><path d="M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z"/></svg>"#;
const KEY: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m15.5 7.5 2.3 2.3a1 1 0 0 0 1.4 0l2.1-2.1a1 1 0 0 0 0-1.4L19 4"/><path d="m21 2-9.6 9.6"/><circle cx="7.5" cy="15.5" r="5.5"/></svg>"#;
const KEY_ROUND: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M2.586 17.414A2 2 0 0 0 2 18.828V21a1 1 0 0 0 1 1h3a1 1 0 0 0 1-1v-1a1 1 0 0 1 1-1h1a1 1 0 0 0 1-1v-1a1 1 0 0 1 1-1h.172a2 2 0 0 0 1.414-.586l.814-.814a6.5 6.5 0 1 0-4-4z"/><circle cx="16.5" cy="7.5" r=".5" fill="currentColor"/></svg>"#;
const KEYBOARD: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M10 8h.01"/><path d="M12 12h.01"/><path d="M14 8h.01"/><path d="M16 12h.01"/><path d="M18 8h.01"/><path d="M6 8h.01"/><path d="M7 16h10"/><path d="M8 12h.01"/><rect width="20" height="16" x="2" y="4" rx="2"/></svg>"#;
const LAYOUT_LIST: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="7" height="7" x="3" y="3" rx="1"/><rect width="7" height="7" x="3" y="14" rx="1"/><path d="M14 4h7"/><path d="M14 9h7"/><path d="M14 15h7"/><path d="M14 20h7"/></svg>"#;
const LINK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"/></svg>"#;
const LINK_2: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 17H7A5 5 0 0 1 7 7h2"/><path d="M15 7h2a5 5 0 1 1 0 10h-2"/><line x1="8" x2="16" y1="12" y2="12"/></svg>"#;
const LOADER_CIRCLE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12a9 9 0 1 1-6.219-8.56"/></svg>"#;
const LOCK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="11" x="3" y="11" rx="2" ry="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/></svg>"#;
const LIST_TREE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12h-8"/><path d="M21 6H8"/><path d="M21 18h-8"/><path d="M3 6v4c0 1.1.9 2 2 2h3"/><path d="M3 10v6c0 1.1.9 2 2 2h3"/></svg>"#;
const LIST_CHECKS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m3 17 2 2 4-4"/><path d="m3 7 2 2 4-4"/><path d="M13 6h8"/><path d="M13 12h8"/><path d="M13 18h8"/></svg>"#;
const LIST_FILTER: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 6h18"/><path d="M7 12h10"/><path d="M10 18h4"/></svg>"#;
const MORE_HORIZONTAL: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/><circle cx="5" cy="12" r="1"/></svg>"#;
const MONITOR: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="20" height="14" x="2" y="3" rx="2"/><line x1="8" x2="16" y1="21" y2="21"/><line x1="12" x2="12" y1="17" y2="21"/></svg>"#;
const MOON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"/></svg>"#;
const SUN: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="4"/><path d="M12 2v2m0 16v2M2 12h2m16 0h2M4.93 4.93l1.42 1.42m11.3 11.3 1.42 1.42M4.93 19.07l1.42-1.42m11.3-11.3 1.42-1.42"/></svg>"#;
const MEMORY_STICK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 19v-3"/><path d="M10 19v-3"/><path d="M14 19v-3"/><path d="M18 19v-3"/><path d="M8 11V9"/><path d="M16 11V9"/><path d="M12 11V9"/><path d="M2 15h20"/><path d="M2 7a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2Z"/></svg>"#;
const NETWORK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="16" y="16" width="6" height="6" rx="1"/><rect x="2" y="16" width="6" height="6" rx="1"/><rect x="9" y="2" width="6" height="6" rx="1"/><path d="M5 16v-3a1 1 0 0 1 1-1h12a1 1 0 0 1 1 1v3"/><path d="M12 12V8"/></svg>"#;
const PANEL_LEFT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="18" x="3" y="3" rx="2"/><path d="M9 3v18"/></svg>"#;
const PANEL_LEFT_CLOSE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="18" x="3" y="3" rx="2"/><path d="M9 3v18"/><path d="m16 15-3-3 3-3"/></svg>"#;
const PANEL_RIGHT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="18" x="3" y="3" rx="2"/><path d="M15 3v18"/></svg>"#;
const PANEL_RIGHT_CLOSE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="18" x="3" y="3" rx="2"/><path d="M15 3v18"/><path d="m8 9 3 3-3 3"/></svg>"#;
const PENCIL: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z"/><path d="m15 5 4 4"/></svg>"#;
const PIN: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 17v5"/><path d="M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8a2 2 0 0 0 0 4 1 1 0 0 1 1 1z"/></svg>"#;
const PAUSE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="14" y="4" width="4" height="16" rx="1"/><rect x="6" y="4" width="4" height="16" rx="1"/></svg>"#;
const PLAY: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="6 3 20 12 6 21 6 3"/></svg>"#;
const PLUS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14"/><path d="M12 5v14"/></svg>"#;
const POWER: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2v10"/><path d="M18.4 6.6a9 9 0 1 1-12.77.04"/></svg>"#;
const PUZZLE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15.39 4.39a1 1 0 0 0 1.68-.474 2.5 2.5 0 1 1 3.014 3.015 1 1 0 0 0-.474 1.68l1.683 1.682a2.414 2.414 0 0 1 0 3.414L19.61 15.39a1 1 0 0 1-1.68-.474 2.5 2.5 0 1 0-3.014 3.015 1 1 0 0 1 .474 1.68l-1.683 1.682a2.414 2.414 0 0 1-3.414 0L8.61 19.61a1 1 0 0 0-1.68.474 2.5 2.5 0 1 1-3.014-3.015 1 1 0 0 0 .474-1.68l-1.683-1.682a2.414 2.414 0 0 1 0-3.414L4.39 8.61a1 1 0 0 1 1.68.474 2.5 2.5 0 1 0 3.014-3.015 1 1 0 0 1-.474-1.68l1.683-1.682a2.414 2.414 0 0 1 3.414 0z"/></svg>"#;
const RADIO: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4.93 19.07a10 10 0 0 1 0-14.14"/><path d="M7.76 16.24a6 6 0 0 1 0-8.48"/><circle cx="12" cy="12" r="2"/><path d="M16.24 7.76a6 6 0 0 1 0 8.48"/><path d="M19.07 4.93a10 10 0 0 1 0 14.14"/></svg>"#;
const REFRESH_CCW: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/><path d="M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16"/><path d="M8 16H3v5"/></svg>"#;
const REFRESH_CW: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16"/><path d="M3 21v-5h5"/><path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8"/><path d="M16 8h5V3"/></svg>"#;
const ROTATE_CCW: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/><path d="M3 3v5h5"/></svg>"#;
const ROCKET: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4.5 16.5c-1.5 1.26-2 5-2 5s3.74-.5 5-2c.71-.84.7-2.13-.09-2.91a2.18 2.18 0 0 0-2.91-.09z"/><path d="m12 15-3-3a22 22 0 0 1 2-3.95A12.88 12.88 0 0 1 22 2c0 2.72-.78 7.5-6 11a22.35 22.35 0 0 1-4 2z"/><path d="M9 12H4s.55-3.03 2-4c1.62-1.08 5 0 5 0"/><path d="M12 15v5s3.03-.55 4-2c1.08-1.62 0-5 0-5"/></svg>"#;
const SAVE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15.2 3a2 2 0 0 1 1.4.6l3.8 3.8a2 2 0 0 1 .6 1.4V19a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z"/><path d="M17 21v-7a1 1 0 0 0-1-1H8a1 1 0 0 0-1 1v7"/><path d="M7 3v4a1 1 0 0 0 1 1h7"/></svg>"#;
const SEARCH: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m21 21-4.34-4.34"/><circle cx="11" cy="11" r="8"/></svg>"#;
const SCISSORS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="6" cy="6" r="3"/><path d="M8.12 8.12 12 12"/><path d="M20 4 8.12 15.88"/><circle cx="6" cy="18" r="3"/><path d="M14.8 14.8 20 20"/></svg>"#;
const SEND: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M14.536 21.686a.5.5 0 0 0 .937-.024l6.5-19a.496.496 0 0 0-.635-.635l-19 6.5a.5.5 0 0 0-.024.937l7.93 3.18a2 2 0 0 1 1.112 1.11z"/><path d="m21.854 2.147-10.94 10.939"/></svg>"#;
const SERVER: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="20" height="8" x="2" y="2" rx="2" ry="2"/><rect width="20" height="8" x="2" y="14" rx="2" ry="2"/><line x1="6" x2="6.01" y1="6" y2="6"/><line x1="6" x2="6.01" y1="18" y2="18"/></svg>"#;
const SETTINGS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z"/><circle cx="12" cy="12" r="3"/></svg>"#;
const SHIELD: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/></svg>"#;
const SHIELD_OFF: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 13V6a1 1 0 0 0-1-1c-2 0-4.5-1.2-6.24-2.72a1.17 1.17 0 0 0-1.52 0A13 13 0 0 1 8 4.13"/><path d="M4 6v7c0 5 3.5 7.5 7.67 8.94a1 1 0 0 0 .67.01 12.8 12.8 0 0 0 5.27-3.11"/><path d="m2 2 20 20"/></svg>"#;
const SHIELD_QUESTION: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="M9.1 9a3 3 0 0 1 5.82 1c0 2-3 3-3 3"/><path d="M12 17h.01"/></svg>"#;
const SPARKLES: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9.937 15.5A2 2 0 0 0 8.5 14.063l-6.135-1.582a.5.5 0 0 1 0-.962L8.5 9.936A2 2 0 0 0 9.937 8.5l1.582-6.135a.5.5 0 0 1 .963 0L14.063 8.5A2 2 0 0 0 15.5 9.937l6.135 1.581a.5.5 0 0 1 0 .964L15.5 14.063a2 2 0 0 0-1.437 1.437l-1.582 6.135a.5.5 0 0 1-.963 0z"/><path d="M20 3v4"/><path d="M22 5h-4"/><path d="M4 17v2"/><path d="M5 18H3"/></svg>"#;
const SQUARE_SPLIT_HORIZONTAL: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M8 19H5c-1 0-2-1-2-2V7c0-1 1-2 2-2h3"/><path d="M16 5h3c1 0 2 1 2 2v10c0 1-1 2-2 2h-3"/><line x1="12" x2="12" y1="4" y2="20"/></svg>"#;
const SQUARE_SPLIT_VERTICAL: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 8V5c0-1 1-2 2-2h10c1 0 2 1 2 2v3"/><path d="M19 16v3c0 1-1 2-2 2H7c-1 0-2-1-2-2v-3"/><line x1="4" x2="20" y1="12" y2="12"/></svg>"#;
const SQUARE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="18" x="3" y="3" rx="2"/></svg>"#;
const STAR: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M11.525 2.295a.53.53 0 0 1 .95 0l2.31 4.679a2.12 2.12 0 0 0 1.595 1.16l5.166.756a.53.53 0 0 1 .294.904l-3.736 3.638a2.12 2.12 0 0 0-.611 1.878l.882 5.14a.53.53 0 0 1-.771.56l-4.618-2.428a2.12 2.12 0 0 0-1.973 0L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.12 2.12 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.12 2.12 0 0 0 1.597-1.16z"/></svg>"#;
const TERMINAL: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="4 17 10 11 4 5"/><line x1="12" x2="20" y1="19" y2="19"/></svg>"#;
const TRASH_2: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 6h18"/><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/><path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/><line x1="10" x2="10" y1="11" y2="17"/><line x1="14" x2="14" y1="11" y2="17"/></svg>"#;
const UPLOAD: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3v12"/><path d="m17 8-5-5-5 5"/><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/></svg>"#;
const WIFI: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 20h.01"/><path d="M2 8.82a15 15 0 0 1 20 0"/><path d="M5 12.859a10 10 0 0 1 14 0"/><path d="M8.5 16.429a5 5 0 0 1 7 0"/></svg>"#;
const WIFI_OFF: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 20h.01"/><path d="M8.5 16.429a5 5 0 0 1 7 0"/><path d="M5 12.859a10 10 0 0 1 5.17-2.69"/><path d="M19 12.859a10 10 0 0 0-2.007-1.523"/><path d="M2 8.82a15 15 0 0 1 4.177-2.643"/><path d="M22 8.82a15 15 0 0 0-11.288-3.764"/><path d="m2 2 20 20"/></svg>"#;
const X: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M18 6 6 18"/><path d="m6 6 12 12"/></svg>"#;
const ZAP: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 14a1 1 0 0 1-.78-1.63l9.9-10.2a.5.5 0 0 1 .86.46l-1.92 6.02A1 1 0 0 0 13 10h7a1 1 0 0 1 .78 1.63l-9.9 10.2a.5.5 0 0 1-.86-.46l1.92-6.02A1 1 0 0 0 11 14z"/></svg>"#;
const WINDOW_CONTROL_MINIMIZE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="12" height="12" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1" stroke-linecap="square"><path d="M2.5 6.5h7"/></svg>"#;
const WINDOW_CONTROL_MAXIMIZE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="12" height="12" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1"><rect x="2.5" y="2.5" width="7" height="7"/></svg>"#;
const WINDOW_CONTROL_RESTORE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="12" height="12" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1" stroke-linejoin="miter"><path d="M4.5 2.5h5v5"/><rect x="2.5" y="4.5" width="5" height="5"/></svg>"#;
const WINDOW_CONTROL_CLOSE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="12" height="12" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1" stroke-linecap="square"><path d="m2.5 2.5 7 7M9.5 2.5l-7 7"/></svg>"#;
const ARCHIVE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="20" height="5" x="2" y="3" rx="1"/><path d="M4 8v11a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8"/><path d="M10 12h4"/></svg>"#;
const BRAIN: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 5a3 3 0 1 0-5.997.125 4 4 0 0 0-2.526 5.77 4 4 0 0 0 .556 6.588A4 4 0 1 0 12 18Z"/><path d="M12 5a3 3 0 1 1 5.997.125 4 4 0 0 1 2.526 5.77 4 4 0 0 1-.556 6.588A4 4 0 1 1 12 18Z"/><path d="M15 13a4.5 4.5 0 0 1-3-4 4.5 4.5 0 0 1-3 4"/><path d="M17.599 6.5a3 3 0 0 0 .399-1.375"/><path d="M6.003 5.125A3 3 0 0 0 6.401 6.5"/><path d="M3.477 10.896a4 4 0 0 1 .585-.396"/><path d="M19.938 10.5a4 4 0 0 1 .585.396"/><path d="M6 18a4 4 0 0 1-1.967-.516"/><path d="M19.967 17.484A4 4 0 0 1 18 18"/></svg>"#;
const MORE_VERTICAL: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="1"/><circle cx="12" cy="5" r="1"/><circle cx="12" cy="19" r="1"/></svg>"#;
const LAYERS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m12.83 2.18a2 2 0 0 0-1.66 0L2.6 6.08a1 1 0 0 0 0 1.83l8.58 3.91a2 2 0 0 0 1.66 0l8.58-3.9a1 1 0 0 0 0-1.83z"/><path d="m22 12.5-9.17 4.17a2 2 0 0 1-1.66 0L2 12.5"/><path d="m22 17.5-9.17 4.17a2 2 0 0 1-1.66 0L2 17.5"/></svg>"#;
const MESSAGE_SQUARE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"/></svg>"#;
const SHIELD_ALERT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="M12 8v4"/><path d="M12 16h.01"/></svg>"#;
const SHIELD_CHECK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="m9 12 2 2 4-4"/></svg>"#;
const CIRCLE_STOP: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><rect width="6" height="6" x="9" y="9"/></svg>"#;
const WRENCH: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.77-3.77a6 6 0 0 1-7.94 7.94l-6.91 6.91a2.12 2.12 0 0 1-3-3l6.91-6.91a6 6 0 0 1 7.94-7.94z"/></svg>"#;
const WRAP_TEXT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="3" x2="21" y1="6" y2="6"/><path d="M3 12h15a3 3 0 1 1 0 6h-4"/><polyline points="16 16 14 18 16 20"/><line x1="3" x2="10" y1="18" y2="18"/></svg>"#;
const GRIP: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="5" r="1"/><circle cx="19" cy="5" r="1"/><circle cx="5" cy="5" r="1"/><circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/><circle cx="5" cy="12" r="1"/><circle cx="12" cy="19" r="1"/><circle cx="19" cy="19" r="1"/><circle cx="5" cy="19" r="1"/></svg>"#;
const SUN_DIM: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="4"/><path d="M12 4h.01"/><path d="M20 12h.01"/><path d="M12 20h.01"/><path d="M4 12h.01"/><path d="M17.657 6.343h.01"/><path d="M17.657 17.657h.01"/><path d="M6.343 17.657h.01"/><path d="M6.343 6.343h.01"/></svg>"#;
const CAT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M11.25 16.25h1.5L12 17l-.75-.75Z"/><path d="M12 5c.67 0 1.35.09 2 .26 1.78-2 5.03-2.84 6.42-2.26 1.4.58-.42 7-.42 7 .57 1.07 1 2.24 1 3.44C21 17.9 16.97 21 12 21s-9-3-9-7.56c0-1.25.5-2.4 1-3.44 0 0-1.89-6.42-.5-7 1.39-.58 4.72.23 6.5 2.23A9.04 9.04 0 0 1 12 5Z"/><path d="M16 14v.5"/><path d="M8 14v.5"/></svg>"#;
const FACE_SLIGHTLY_SMILING_PLUS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M13.267 2.08a10 10 0 1 0 8.653 8.653"/><path d="M15 10V9"/><path d="M16 5h6"/><path d="M16.472 15a6 6 0 0 1-8.943 0"/><path d="M19 2v6"/><path d="M9 10V9"/></svg>"#;
const ICE_CREAM_CONE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m7 11 4.08 10.35a1 1 0 0 0 1.84 0L17 11"/><path d="M17 7A5 5 0 0 0 7 7"/><path d="M17 7a2 2 0 0 1 0 4H7a2 2 0 0 1 0-4"/></svg>"#;
const CLOUD_HAIL: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 14.899A7 7 0 1 1 15.71 8h1.79a4.5 4.5 0 0 1 2.5 8.242"/><path d="M16 14v2"/><path d="M8 14v2"/><path d="M16 20h.01"/><path d="M8 20h.01"/></svg>"#;
const RADAR: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M19.07 4.93A10 10 0 0 0 6.99 3.34M4 6h.01M2.29 9.62a10 10 0 1 0 19.02-1.27"/><path d="M16.24 7.76a6 6 0 1 0-8.01 8.91M12 18h.01m5.98-6.34a6 6 0 0 1-2.22 5.01"/><circle cx="12" cy="12" r="2"/><path d="m13.41 10.59 5.66-5.66"/></svg>"#;
const LEAF: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M11 20A7 7 0 0 1 9.8 6.1C15.5 5 17 4.48 19 2c1 2 2 4.18 2 8c0 5.5-4.78 10-10 10Z"/><path d="M2 21c0-3 1.85-5.36 5.08-6C9.5 14.52 12 13 13 12"/></svg>"#;
const APPLE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 6.528V3a1 1 0 0 1 1-1h0"/><path d="M18.237 21A15 15 0 0 0 22 11a6 6 0 0 0-10-4.472A6 6 0 0 0 2 11a15.1 15.1 0 0 0 3.763 10 3 3 0 0 0 3.648.648 5.5 5.5 0 0 1 5.178 0A3 3 0 0 0 18.237 21"/></svg>"#;
const WEBHOOK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M10 12a4 4 0 0 0 8 0 8 8 0 1 0-16 0c0 3.584 1.571 6.801 4.063 9"/><path d="M14 12a4 4 0 0 0-8 0 8 8 0 1 0 16 0 11.97 11.97 0 0 0-4-8.944"/></svg>"#;
const CIRCLE_PILE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="19" r="2"/><circle cx="12" cy="5" r="2"/><circle cx="16" cy="12" r="2"/><circle cx="20" cy="19" r="2"/><circle cx="4" cy="19" r="2"/><circle cx="8" cy="12" r="2"/></svg>"#;
const PALETTE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 22a1 1 0 0 1 0-20 10 9 0 0 1 10 9 5 5 0 0 1-5 5h-2.25a1.75 1.75 0 0 0-1.4 2.8l.3.4a1.75 1.75 0 0 1-1.4 2.8z"/><circle cx="13.5" cy="6.5" r=".5" fill="currentColor"/><circle cx="17.5" cy="10.5" r=".5" fill="currentColor"/><circle cx="6.5" cy="12.5" r=".5" fill="currentColor"/><circle cx="8.5" cy="7.5" r=".5" fill="currentColor"/></svg>"#;
const SPROUT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M14 9.536V7a4 4 0 0 1 4-4h1.5a.5.5 0 0 1 .5.5V5a4 4 0 0 1-4 4 4 4 0 0 0-4 4c0 2 1 3 1 5a5 5 0 0 1-1 3"/><path d="M4 9a5 5 0 0 1 8 4 5 5 0 0 1-8-4"/><path d="M5 21h14"/></svg>"#;
const PIGGY_BANK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M11 17h3v2a1 1 0 0 0 1 1h2a1 1 0 0 0 1-1v-3a3.16 3.16 0 0 0 2-2h1a1 1 0 0 0 1-1v-2a1 1 0 0 0-1-1h-1a5 5 0 0 0-2-4V3a4 4 0 0 0-3.2 1.6l-.3.4H11a6 6 0 0 0-6 6v1a5 5 0 0 0 2 4v3a1 1 0 0 0 1 1h2a1 1 0 0 0 1-1z"/><path d="M16 10h.01"/><path d="M2 8v1a2 2 0 0 0 2 2h1"/></svg>"#;
const CLOUD_SUN: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2v2"/><path d="m4.93 4.93 1.41 1.41"/><path d="M20 12h2"/><path d="m19.07 4.93-1.41 1.41"/><path d="M15.947 12.65a4 4 0 0 0-5.925-4.128"/><path d="M13 22H7a5 5 0 1 1 4.9-6H13a3 3 0 0 1 0 6Z"/></svg>"#;
const MOON_STAR: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M18 5h4"/><path d="M20 3v4"/><path d="M12 2a10 10 0 1 0 7.54 16.54c-1.78-.65-3.54-.78-5.54-.54-4 .48-7.5-3-7.5-7s3.5-7.5 7-7.5c2 0 3.89.2 5.54.54A10.02 10.02 0 0 0 12 2z"/></svg>"#;
const SNOWFLAKE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m10 20-1.25-2.5L6 18"/><path d="M10 4 8.75 6.5 6 6"/><path d="m14 20 1.25-2.5L18 18"/><path d="m14 4 1.25 2.5L18 6"/><path d="m17 21-3-6h-4"/><path d="m17 3-3 6 1.5 3"/><path d="M2 12h6.5L10 9"/><path d="m20 10-1.5 2 1.5 2"/><path d="M22 12h-6.5L14 15"/><path d="m4 10 1.5 2L4 14"/><path d="m7 21 3-6-1.5-3"/><path d="m7 3 3 6h4"/></svg>"#;
const PAW_PRINT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="4" r="2"/><circle cx="18" cy="8" r="2"/><circle cx="20" cy="16" r="2"/><path d="M9 10a5 5 0 0 1 5 5v3.5a3.5 3.5 0 0 1-6.84 1.045q-.64-2.065-2.7-2.705A3.5 3.5 0 0 1 5.5 10Z"/></svg>"#;
const LOADER_PINWHEEL: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M22 12a1 1 0 0 1-10 0 1 1 0 0 0-10 0"/><path d="M7 20.7a1 1 0 1 1 5-8.7 1 1 0 1 0 5-8.6"/><path d="M7 3.3a1 1 0 1 1 5 8.6 1 1 0 1 0 5 8.6"/><circle cx="12" cy="12" r="10"/></svg>"#;
const BADGE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3.85 8.62a4 4 0 0 1 4.78-4.77 4 4 0 0 1 6.74 0 4 4 0 0 1 4.78 4.78 4 4 0 0 1 0 6.74 4 4 0 0 1-4.77 4.78 4 4 0 0 1-6.75 0 4 4 0 0 1-4.78-4.77 4 4 0 0 1 0-6.76"/></svg>"#;
const BADGE_CHECK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3.85 8.62a4 4 0 0 1 4.78-4.77 4 4 0 0 1 6.74 0 4 4 0 0 1 4.78 4.78 4 4 0 0 1 0 6.74 4 4 0 0 1-4.77 4.78 4 4 0 0 1-6.75 0 4 4 0 0 1-4.78-4.77 4 4 0 0 1 0-6.76"/><path d="m16 9-5.5 5.5L8 12"/></svg>"#;
const BADGE_MINUS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3.85 8.62a4 4 0 0 1 4.78-4.77 4 4 0 0 1 6.74 0 4 4 0 0 1 4.78 4.78 4 4 0 0 1 0 6.74 4 4 0 0 1-4.77 4.78 4 4 0 0 1-6.75 0 4 4 0 0 1-4.78-4.77 4 4 0 0 1 0-6.76"/><line x1="8" x2="16" y1="12" y2="12"/></svg>"#;
const BADGE_PERCENT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3.85 8.62a4 4 0 0 1 4.78-4.77 4 4 0 0 1 6.74 0 4 4 0 0 1 4.78 4.78 4 4 0 0 1 0 6.74 4 4 0 0 1-4.77 4.78 4 4 0 0 1-6.75 0 4 4 0 0 1-4.78-4.77 4 4 0 0 1 0-6.76"/><path d="m15 9-6 6"/><path d="M9 9h.01"/><path d="M15 15h.01"/></svg>"#;
const BADGE_X: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3.85 8.62a4 4 0 0 1 4.78-4.77 4 4 0 0 1 6.74 0 4 4 0 0 1 4.78 4.78 4 4 0 0 1 0 6.74 4 4 0 0 1-4.77 4.78 4 4 0 0 1-6.75 0 4 4 0 0 1-4.78-4.77 4 4 0 0 1 0-6.76"/><line x1="15" x2="9" y1="9" y2="15"/><line x1="9" x2="15" y1="9" y2="15"/></svg>"#;
