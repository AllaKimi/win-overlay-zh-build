//! The rows in F10. The game definitions own the values and how they apply.
use std::borrow::Cow;

use larp_game::settings::{Choice, Page, Setting};
use crate::settings::definitions;

use crate::modules::gameinput::mnk;
use crate::modules::gameinput::remap::Set;

use super::controls::Id;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tab {
    Graphics,
    Display,
    Controls,
    KeyBindings,
    Controller,
    DualSense,
    Advanced,
}

impl Tab {
    pub(super) const ALL: [Tab; 7] = [
        Self::Graphics, Self::Display, Self::Controls, Self::KeyBindings, Self::Controller, Self::DualSense,
        Self::Advanced,
    ];

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Graphics => "画面",
            Self::Display => "显示",
            Self::Controls => "操控",
            Self::KeyBindings => "按键绑定",
            Self::Controller => "手柄",
            Self::DualSense => "DualSense",
            Self::Advanced => "高级",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Item {
    Option(&'static str),
    Control(Id),
    /// One of [`PAD_ACTIONS`], or [`RESET_BUTTONS`].
    Pad(u8),
}

pub(super) struct Group {
    pub title: &'static str,
    pub note: Option<&'static str>,
    pub major: bool,
    pub items: &'static [Item],
}

const fn group(title: &'static str, items: &'static [Item]) -> Group {
    Group { title, items, note: None, major: false }
}

/// What the DualSense tab says at its top while no PlayStation controller is
/// connected.
pub(super) const FOR_PLAYSTATION: &str = "仅适用于 PlayStation 手柄。";

/// What only PlayStation controllers have. The text of what a PS4 controller
/// can use too says so; the rest needs a DualSense.
const PLAYSTATION: &[Group] = &[
    group("手柄", &[
        Item::Option("controller_connection"), Item::Option("controller_vibration_strength"),
        Item::Option("controller_haptics_boost"),
        Item::Option("controller_trigger_strength"), Item::Option("controller_trigger_aim"),
        Item::Option("controller_trigger_shoot"), Item::Option("controller_trigger_brake"),
        Item::Option("controller_trigger_gas"), Item::Option("controller_trigger_stiffness"),
    ]),
    group("声音与灯光", &[
        Item::Option("controller_speaker"), Item::Option("controller_speaker_volume"),
        Item::Option("controller_mute_button"), Item::Option("controller_speaker_phone"),
        Item::Option("controller_cop_scanner"), Item::Option("controller_light_bar"),
        Item::Option("controller_light_bar_color"), Item::Option("controller_light_bar_jason"),
        Item::Option("controller_light_bar_lucia"), Item::Option("controller_wanted_stars"),
    ]),
    group("触摸板", &[
        Item::Option("controller_touchpad"), Item::Option("controller_touchpad_sensitivity"),
        Item::Option("controller_touchpad_invert"), Item::Option("controller_swipe_up"),
        Item::Option("controller_swipe_up_hold"), Item::Option("controller_swipe_down"),
        Item::Option("controller_swipe_down_hold"), Item::Option("controller_swipe_left"),
        Item::Option("controller_swipe_left_hold"), Item::Option("controller_swipe_right"),
        Item::Option("controller_swipe_right_hold"),
    ]),
];

/// Whether a setting can do something in this run. One whose controller is not
/// connected still shows.
pub(super) fn usable(key: &str) -> bool {
    match key {
        // Not with the adaptive triggers turned off in the launcher.
        "controller_trigger_aim" | "controller_trigger_shoot" | "controller_trigger_brake" | "controller_trigger_gas"
        | "controller_trigger_stiffness" => cfg!(test) || crate::modules::gameinput::adaptive_triggers_available(),
        _ => true,
    }
}

/// One trigger's own strength, which is Trigger strength's until it is set.
pub(super) fn follows_trigger_strength(def: &Setting) -> bool {
    def.target.layer_default() == Some("match trigger strength")
}

/// "light bar color" as "Light bar color".
pub(super) fn capital(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect())
}

pub(super) fn groups(tab: Tab) -> &'static [Group] {
    match tab {
        Tab::Graphics => &[IMAGE, SMOOTHNESS, DETAIL, EFFECTS, EXPERIMENTAL],
        Tab::Display => &[SCREEN, BRIGHTNESS, CAMERA, OVERLAYS],
        Tab::Controls => CONTROLS,
        Tab::KeyBindings => BINDINGS,
        Tab::Controller => BUTTONS,
        Tab::DualSense => PLAYSTATION,
        Tab::Advanced => &[RENDERING, OVERRIDES, SHADOWS, LIGHTING, WATER, TEXTURES, WORLD],
    }
}

const OVERRIDES: Group = Group {
    title: "引擎覆盖项",
    note: Some("从未在 PC 上测试过的游戏主机设置。有些不起作用，有些会破坏画面。"),
    major: true,
    items: &[],
};

const CONTROLS: &[Group] = &[
    group("鼠标", &[
        Item::Control(Id::AimSensitivity),
        Item::Control(Id::StickSensitivity),
        Item::Control(Id::InvertY),
        Item::Control(Id::WheelWeaponSwitch),
    ]),
    group("键盘", &[
        Item::Control(Id::SprintMode),
        Item::Control(Id::NativeActions),
        Item::Control(Id::AutoPadLayout),
        Item::Control(Id::PromptStyle),
    ]),
    group("驾驶", &[
        Item::Control(Id::KeyboardDriving),
        Item::Control(Id::VehicleAutoCenter),
        Item::Control(Id::GasRamp),
    ]),
    group("飞行器", &[Item::Control(Id::AircraftBumperYaw), Item::Control(Id::AircraftTenkeyless)]),
    CONTROLLER,
];

// Resolve names at compile time so rearranging mnk::CONTROLS cannot move a binding to the wrong group.
const fn bind(key: &str) -> Item {
    let mut i = 0;
    while i < mnk::CONTROLS.len() {
        let candidate = mnk::CONTROLS[i].key.as_bytes();
        if candidate.len() == key.len() {
            let mut j = 0;
            while j < key.len() && candidate[j] == key.as_bytes()[j] {
                j += 1;
            }
            if j == key.len() {
                return Item::Control(Id::Bind(i));
            }
        }
        i += 1;
    }
    panic!("unknown binding")
}

const BINDINGS: &[Group] = &[
    group("步行", &[
        bind("MoveUp"), bind("MoveDown"), bind("MoveLeft"), bind("MoveRight"),
        bind("A"), bind("X"), bind("LS"), bind("RS"), bind("Dive"), bind("Sprint"),
    ]),
    group("战斗", &[
        bind("RT"), bind("LT"), bind("B"), bind("LB"), bind("RB"),
        bind("QuickThrow"), bind("SwitchShoulder"), bind("Focus"),
    ]),
    group("载具", &[
        bind("Y"), bind("Handbrake"), bind("Horn"), bind("Nitro"), bind("Headlights"), bind("VehicleAim"),
    ]),
    group("飞行器", &[
        bind("AircraftYawLeft"), bind("AircraftYawRight"), bind("AircraftPitchForward"),
        bind("AircraftPitchBack"), bind("AircraftGear"), bind("AircraftRollLeft"),
        bind("AircraftRollRight"), bind("AircraftFire"),
    ]),
    group("手机与菜单", &[
        bind("DpadRight"), bind("DpadUp"), bind("View"), bind("Menu"), bind("DpadDown"), bind("DpadLeft"),
    ]),
    group("小游戏", &[
        bind("RightStickMouse"), bind("LookUp"), bind("LookDown"), bind("LookLeft"), bind("LookRight"),
    ]),
    group("默认值", &[Item::Control(Id::ResetDefaults)]),
];

/// What works with every controller. The sticks are in the Controls tab.
///
/// Each row is an action of the game, as the Key bindings tab lists them: the
/// row shows which buttons do it now in its set (see
/// `crate::modules::gameinput::remap::Set`) and binds another (see
/// `change::bind_button`). Swimming is on foot: the game does not say when the
/// player swims.
const BUTTONS: &[Group] = &[
    group("步行", &[Item::Pad(0), Item::Pad(1), Item::Pad(2), Item::Pad(3), Item::Pad(4), Item::Pad(5), Item::Pad(6)]),
    group("战斗", &[Item::Pad(7), Item::Pad(8), Item::Pad(9), Item::Pad(10), Item::Pad(11)]),
    group("驾驶", &[
        Item::Pad(12), Item::Pad(13), Item::Pad(14), Item::Pad(15), Item::Pad(16), Item::Pad(17), Item::Pad(18),
        Item::Pad(19), Item::Pad(20), Item::Pad(21),
    ]),
    Group {
        title: "飞行",
        note: Some(FLYING),
        major: false,
        items: &[
            Item::Pad(22), Item::Pad(23), Item::Pad(24), Item::Pad(25), Item::Pad(26), Item::Pad(27), Item::Pad(28),
            Item::Pad(29),
        ],
    },
    Group {
        title: "船只与游泳",
        note: Some(SWIMMING),
        major: false,
        items: &[
            Item::Pad(30), Item::Pad(31), Item::Pad(32), Item::Pad(33), Item::Pad(34), Item::Pad(35), Item::Pad(36),
            Item::Pad(37),
        ],
    },
    group("手机与菜单", &[Item::Pad(38), Item::Pad(39), Item::Pad(40), Item::Pad(41)]),
    group("DualSense Edge", &[
        Item::Option("controller_edge_left_paddle"), Item::Option("controller_edge_right_paddle"),
        Item::Option("controller_edge_left_fn"), Item::Option("controller_edge_right_fn"),
    ]),
    group("默认值", &[Item::Pad(RESET_BUTTONS)]),
];

/// Under Flying.
const FLYING: &str = "操控页的「飞行器肩键偏航」开启时，L1/R1 控制偏航，叉键开火，方块键打开武器轮盘。";
/// Under Boats and swimming.
const SWIMMING: &str = "游泳使用「步行」分组的按键，在此修改也会更改步行时的按键。";

/// The row that puts every action back on its own button, in every set.
pub(super) const RESET_BUTTONS: u8 = u8::MAX;

/// The words of row `at` of the Controller tab.
pub(super) fn pad_words(at: u8) -> Words {
    match PAD_ACTIONS.get(usize::from(at)) {
        Some(a) => a.words,
        None => Words {
            label: "重置手柄按键",
            about: "将步行和所有载具中的每个动作恢复为其默认按键。",
        },
    }
}

/// A row of the Controller tab: an action, the set of buttons it is done with
/// (`None`: every set alike), and the button that does it by default, in the
/// order remapping has.
#[derive(Clone, Copy, Debug)]
pub(super) struct PadAction {
    pub words: Words,
    pub set: Option<Set>,
    pub button: usize,
}

impl PadAction {
    /// The same action while "Aircraft bumper yaw" is on: L1 and R1 turn the
    /// nose and Cross fires, so those are the buttons the row is about.
    pub(super) const fn with_bumper_yaw(self) -> Self {
        let button = match (self.set, self.button) {
            (Some(Set::Fly), 2) => 4,
            (Some(Set::Fly), 1) => 5,
            (Some(Set::Fly), 5) => 0,
            (_, button) => button,
        };
        Self { button, ..self }
    }
}

/// What binding an action row does, after what the action is.
macro_rules! pad {
    ($label:literal, $set:expr, $button:literal, $about:literal) => {
        PadAction {
            words: Words {
                label: $label,
                about: concat!(
                    $about,
                    " 按叉键或 Enter 键，再按新按键；按 Esc 或 5 秒无操作取消。原按键与新按键功能互换。仅在游戏中生效。"
                ),
            },
            set: $set,
            button: $button,
        }
    };
}

/// The Controller tab's actions, by their [`Item::Pad`] number.
pub(super) const PAD_ACTIONS: &[PadAction] = &[
    pad!("冲刺 / 确认", Some(Set::Foot), 0, "步行冲刺、加快游泳速度和确认。"),
    pad!("跳跃 / 攀爬", Some(Set::Foot), 2, "步行时跳跃和攀爬。"),
    pad!("下蹲", Some(Set::Foot), 8, "步行时下蹲。"),
    pad!("向后看", Some(Set::Foot), 9, "步行时向后看。"),
    pad!("上车", Some(Set::Foot), 3, "进入载具。"),
    pad!("互动", Some(Set::Foot), 13, "互动，以及打开同伴菜单。"),
    pad!("十字键左", Some(Set::Foot), 12, "步行时的左侧情境动作。"),
    pad!("开火", Some(Set::Foot), 7, "开火或攻击。"),
    pad!("瞄准", Some(Set::Foot), 6, "瞄准。"),
    pad!("装弹 / 取消", Some(Set::Foot), 1, "装弹、取消和近战攻击。"),
    pad!("武器轮盘", Some(Set::Foot), 4, "按住打开武器轮盘。"),
    pad!("掩体", Some(Set::Foot), 5, "进入掩体。"),
    pad!("加速", Some(Set::Drive), 7, "汽车或摩托加速。"),
    pad!("刹车", Some(Set::Drive), 6, "汽车或摩托刹车。"),
    pad!("手刹", Some(Set::Drive), 0, "手刹。"),
    pad!("喇叭", Some(Set::Drive), 8, "鸣笛。"),
    pad!("车载开火", Some(Set::Drive), 5, "从汽车或摩托上开火。"),
    pad!("武器轮盘", Some(Set::Drive), 4, "驾驶时按住打开武器轮盘。"),
    pad!("向后看", Some(Set::Drive), 9, "驾驶时向后看。"),
    pad!("电台", Some(Set::Drive), 12, "切换车载电台。"),
    pad!("车灯", Some(Set::Drive), 13, "开关车灯。"),
    pad!("下车", Some(Set::Drive), 3, "离开汽车或摩托。"),
    pad!("油门 / 加速", Some(Set::Fly), 7, "飞机、直升机或飞艇油门。"),
    pad!("向左偏航", Some(Set::Fly), 2, "机头向左转。"),
    pad!("向右偏航", Some(Set::Fly), 1, "机头向右转。"),
    pad!("开火", Some(Set::Fly), 5, "发射飞行器武器。"),
    pad!("起落架", Some(Set::Fly), 8, "收起和放下起落架。"),
    pad!("离开飞行器", Some(Set::Fly), 3, "离开飞行器。"),
    pad!("无人机上升", Some(Set::Drone), 7, "无人机上升。无人机使用独立按键。"),
    pad!("无人机下降", Some(Set::Drone), 6, "无人机下降。无人机使用独立按键。"),
    pad!("加速", Some(Set::Boat), 7, "船只加速。"),
    pad!("刹车", Some(Set::Boat), 6, "船只刹车。"),
    pad!("船只跳跃", Some(Set::Boat), 2, "驾船跳跃。"),
    pad!("喇叭", Some(Set::Boat), 8, "船只鸣笛。"),
    pad!("船上开火", Some(Set::Boat), 5, "在船上开火。"),
    pad!("向后看", Some(Set::Boat), 9, "在船上向后看。"),
    pad!("下船", Some(Set::Boat), 3, "离开船只。"),
    pad!("加快游泳", Some(Set::Foot), 0, "加快游泳速度。与步行时的「冲刺 / 确认」共用同一按键。"),
    pad!("手机", None, 10, "打开手机，菜单中向上选择。适用于所有座位。"),
    pad!("快速导航", None, 11, "按住打开快速导航。适用于所有座位。"),
    pad!("地图", None, 15, "打开地图。适用于所有座位。"),
    pad!("暂停菜单", None, 14, "打开暂停菜单。适用于所有座位。"),
];

#[derive(Clone, Copy, Debug)]
pub(super) struct Words {
    pub label: &'static str,
    pub about: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind { Stepper, Switch, Slider, Fixed }

struct Entry {
    words: Words,
    kind: Kind,
    visible: fn(&dyn Fn(&str) -> f64) -> bool,
    descending: bool,
}

const fn row(label: &'static str, about: &'static str) -> Entry {
    Entry { words: Words { label, about }, kind: Kind::Stepper, visible: |_| true, descending: false }
}

impl Entry {
    const fn when(mut self, visible: fn(&dyn Fn(&str) -> f64) -> bool) -> Self {
        self.visible = visible;
        self
    }

    const fn slider(mut self) -> Self {
        self.kind = Kind::Slider;
        self
    }

    const fn reverse(mut self) -> Self {
        self.descending = true;
        self
    }
}

// Keep each key in one place, both for the ordered group and for lookup by key.
macro_rules! options {
    ($($group:ident($title:literal) { $($key:literal => $row:expr,)+ })+) => {
        $(const $group: Group = group($title, &[$(Item::Option($key)),+]);)+

        fn entry(key: &str) -> Option<Entry> {
            match key {
                $($($key => Some(const { $row }),)+)+
                _ => None,
            }
        }
    };
}

options! {
    IMAGE("画质") {
        "upscaler" => row("超分辨率",
            "用更少的像素重建清晰画面。TAAU 为游戏自带超分，DLSS 需要 RTX 显卡。"),
        "upscaler_mode" => row("超分档位",
            "档位越低渲染像素越少、帧率越高；原生按完整分辨率渲染。")
            .when(|v| v("upscaler") > 0.0),
        "upscaler_sharpening" => row("锐化强度",
            "调高让细节更清晰；过高会在边缘出现亮边。")
            .slider().when(|v| v("upscaler") > 0.0),
        "upscaler_sharpener" => row("锐化滤镜",
            "RCAS 与 NIS 可用于 DLSS 和 FSR；CAS 需要 DLSS。")
            .when(|v| v("upscaler") > 0.0 && v("upscaler_sharpening") > 0.0),
        "ray_reconstruction" => row("光线重建",
            "用 DLSS 清除光追反射与阴影的噪点，会占用更多显存。"),
        "raw_reflections" => row("原始反射",
            "反射更清晰、更完整，水面上尤其明显。会消耗一些 FPS。如果失败，大部分影响会持续到重启。需要 DLSS 和光线重建，原始反射运行期间两者都会保持开启。")
            .when(|v| v("upscaler") == 1.0 && v("ray_reconstruction") > 0.0),
    }
    SMOOTHNESS("流畅度与响应") {
        "frame_generation" => row("帧生成",
            "插入更多画面让动作更顺滑。需要 DLSS、FSR 或 XeSS 超分。会增加输入延迟，建议游戏原生帧率达到 40 FPS 以上再开。"),
        "frame_generator" => row("帧生成类型",
            "DLSS 适用于 RTX 40/50；RTX 20/30 需在启动器开启「解锁帧生成」或 DLSS INT8。FSR 与 XeSS 在 NVIDIA/AMD 显卡上提供 2x，XeSS 重启后生效。")
            .when(|v| v("frame_generation") > 0.0),
        "reflex" => row("NVIDIA Reflex",
            "让游戏更快响应操作。Boost 还会保持显卡高频，功耗更高。"),
        "anti_lag" => row("AMD Anti-Lag 2",
            "尽可能推迟每帧游戏逻辑的启动以降低输入延迟。仅限 AMD 显卡。帧生成运行时关闭。"),
        "frame_warp" => row("Reflex 帧扭曲",
            "实验性。按最新瞄准方向偏移每一帧。需要 RTX 显卡与超分，可配合 DLSS 帧生成或关闭帧生成使用。"),
        "frame_pacing" => row("平滑帧间隔",
            "当游戏帧率低于帧率上限时，让每帧的间隔保持均匀。可能会略微增加输入延迟。"),
    }
    DETAIL("细节") {
        "texture_detail" => row("纹理质量",
            "显存不足时优先降低此项。每降一档，流式纹理分辨率减半。")
            .reverse(),
        "texture_sharpness" => row("纹理锐度",
            "超分时保留精细纹理细节。「清晰」保留细节；若金属网格或布料闪烁，请选「柔和」。重启后生效。")
            .reverse(),
        "anisotropic_filtering" => row("16x 各向异性过滤",
            "以小角度观看道路、地面和墙壁时保持清晰。关闭则使用游戏自带的较低级别。重启后生效，会重新准备部分着色器。"),
        "shadow_smoothing" => row("平滑灯光阴影",
            "柔化光追灯光阴影的噪点边缘。仅在「光追局部阴影」设为中或更高时生效。会消耗一些帧率。重启后生效。"),
        "full_reflections" => row("全细节反射",
            "水面和玻璃的反射更清晰。会消耗一些帧率。重启后生效。"),
        "draw_scale" => row("绘制距离",
            "物体与草地保持细节的距离。低于 100% 时还会隐藏更多小物体。")
            .slider(),
        "crowd_density" => row("人群密度", "减少行人可降低繁忙区域的 CPU 负载。").slider(),
        "traffic_density" => row("交通密度",
            "减少行驶和停放的车辆可降低繁忙区域的 CPU 负载。").slider(),
    }
    EFFECTS("画面效果") {
        "motion_blur" => row("动态模糊", "让快速移动产生模糊。"),
        "depth_of_field" => row("景深", "模糊焦点以外的景物，主要出现在过场动画。"),
        "color_filter" => row("色彩滤镜",
            "减轻画面的偏黄。0% 保持不变；100% 校正最强。").slider(),
        "vignette" => row("暗角", "压暗屏幕四角。"),
        "aim_vignette" => row("瞄准与高速暗角", "瞄准或高速驾驶时压暗四角。"),
        "dark_edges" => row("屏幕边缘压暗",
            "压暗画面边缘。关闭后若边缘出现色块，请重新打开。"),
        "heat_haze" => row("热浪扭曲", "在灼热路面和引擎上方产生空气抖动。"),
        "rain_fix" => row("雨修复",
            "恢复自由模式下缺失的雨。任务与过场保留各自的雨效。"),
    }
    EXPERIMENTAL("实验性") {
        "neural_rendering" => row("神经渲染",
            "面向 RTX 显卡的 DLSS 5 光照。需要 Windows 环境和超分，占用大量 GPU 与显存。请先在启动器的「系统」页下载运行库。"),
        "neural_rendering_scale" => row("神经渲染分辨率",
            "调低可减少 GPU 负担并柔化细节，显示分辨率不变。")
            .slider().when(|v| v("neural_rendering") > 0.0),
        "neural_rendering_passes" => row("神经渲染通道数",
            "额外通道会消耗 GPU 时间与显存。8 GB 或可用内存较低的显卡即使选 2x 或 3x，也只以 1x 运行。")
            .when(|v| v("neural_rendering") > 0.0),
        "neural_rendering_style" => row("神经渲染风格",
            "自然保留游戏的曝光与色彩；标准和电影风格会增强对比度并压暗阴影。")
            .when(|v| v("neural_rendering") > 0.0),
        "neural_rendering_strength" => row("神经渲染强度",
            "在线性光空间中将神经渲染画面与游戏原生画面混合。数值越低，保留的原生光照越多。")
            .slider().when(|v| v("neural_rendering") > 0.0),
        "neural_rendering_detail" => row("神经渲染细节",
            "DLSS 5 添加的精细表面细节与微对比度。调低可减少锐化，不会降低分辨率。")
            .slider().when(|v| v("neural_rendering") > 0.0),
        "neural_rendering_local_tone" => row("神经渲染局部色调",
            "DLSS 5 应用的局部对比度与色调映射强度（默认 0%）。即时生效，无需重建模型。")
            .slider().when(|v| v("neural_rendering") > 0.0),
        "neural_rendering_skin_detail" => row("神经渲染皮肤细节",
            "角色皮肤的细节强度：自动跟随模型默认值，也可设为 0%–100% 即时生效，无需重建模型。")
            .when(|v| v("neural_rendering") > 0.0),
        "neural_rendering_auto_mask" => row("神经渲染自动遮罩",
            "让 DLSS 5 自动遮罩角色和前景元素（默认开启）。即时生效。")
            .when(|v| v("neural_rendering") > 0.0),
        "neural_rendering_preset" => row("神经渲染预设",
            "模型变体：自动由驱动选择，A 为主模型，B 为更轻量、更快的模型。")
            .when(|v| v("neural_rendering") > 0.0),
    }
    SCREEN("屏幕") {
        "display_mode" => row("显示模式", "游戏中可按 Alt+Enter 切换。"),
        "resolution" => row("分辨率",
            "游戏只在启动时设置一次，请在游玩前于启动器中修改。"),
        "frame_rate" => row("帧率上限",
            "默认 60 FPS。稳定的较低帧率有时比忽高忽低的高帧率更顺滑。"),
    }
    BRIGHTNESS("亮度与 HDR") {
        "gamma" => row("伽马", "数值越高画面越暗。").slider().when(|v| v("hdr") == 0.0),
        "hdr" => row("HDR", "请先在 Windows 显示设置中开启 HDR。"),
        "hdr_peak_brightness" => row("峰值亮度",
            "设为显示器的最大亮度；过高会让高光变成一片纯白。")
            .slider().when(|v| v("hdr") > 0.0),
        "hdr_brightness" => row("画面亮度", "HDR 下的整体亮度。").slider().when(|v| v("hdr") > 0.0),
        "hdr_black_level" => row("黑位", "调低让黑色更深；暗部丢失细节时调高。")
            .slider().when(|v| v("hdr") > 0.0),
        "hdr_paper_white" => row("HUD 亮度", "HUD、菜单和这些覆盖层的亮度。")
            .slider().when(|v| v("hdr") > 0.0),
    }
    CAMERA("视角") {
        "first_person" => row("第一人称视角",
            "步行和驾驶时显示角色的第一人称视角，也可只在载具中启用。需要游戏版本 1.0.2.1。"),
        "first_person_fov" => row("第一人称视野",
            "16:9 下的水平视野宽度，缩放依然生效。")
            .slider().when(|v| v("first_person") > 0.0),
    }
    OVERLAYS("覆盖层") {
        "menu_key" => row("设置菜单按键", "打开或关闭设置。重置后恢复为 F10。"),
        "first_person_key" => row("第一人称按键", "选择关闭，即可将 F7 用于其他操作。"),
        "perf_overlay" => row("性能面板",
            "显示帧率信息或详细性能统计。"),
        "panel_scale" => row("性能面板大小",
            "性能面板的尺寸。过大时会缩小以适配屏幕。").slider(),
        "panel_key" => row("性能面板快捷键",
            "在关闭、简洁和完整三种显示模式之间循环切换性能面板。选择「关闭」可禁用快捷键。"),
        "panel_position" => row("性能面板位置",
            "选择性能面板在屏幕上的显示位置。"),
        "menu_scale" => row("设置菜单大小",
            "调整设置菜单和文字的大小，菜单保持居中。").slider(),
        "overlay_opacity" => row("覆盖层不透明度",
            "调低可让性能面板、设置和通知后方透出更多游戏画面；文字保持不透明。").slider(),
        "perf_alerts" => row("性能告警",
            "自动：显存、内存或着色器编译影响 FPS 时提醒。\
             总是：屏幕顶部始终显示限制帧率的因素。"),
    }
    CONTROLLER("手柄") {
        "left_stick_sensitivity" => row("左摇杆灵敏度",
            "低于 100% 时推满也会降低移动与转向速度。").slider(),
        "left_stick_curve" => row("左摇杆响应曲线", "二次曲线让摇杆中心附近控制更细腻。"),
        "right_stick_sensitivity" => row("右摇杆灵敏度",
            "低于 100% 时最高转向速度也会降低。").slider(),
        "right_stick_curve" => row("右摇杆响应曲线",
            "二次曲线让摇杆中心附近控制更细腻。"),
    }
    RENDERING("渲染") {
        "scaling_mode" => row("渲染比例", "超分为 TAAU 时的渲染分辨率比例。")
            .slider().when(|v| v("upscaler") == 0.0),
        "taa" => row("时间抗锯齿",
            "通过混合多帧平滑锯齿，设为 0 关闭。"),
        "motion_blur_limit" => row("动态模糊上限", "动态模糊能拖出的最长长度。")
            .when(|v| v("motion_blur") > 0.0),
        "motion_blur_scale" => row("动态模糊强度", "模糊的强度。")
            .when(|v| v("motion_blur") > 0.0),
        "frame_warp_reach" => row("帧扭曲角度",
            "单帧内扭曲视角的最大角度，超过 1.9° 时屏幕边缘可能模糊。")
            .when(|v| v("frame_warp") > 0.0),
        "sync_interval" => row("垂直同步间隔",
            "每帧持续几个显示刷新周期；仅当帧率上限为 0 时决定帧率。"),
    }
    SHADOWS("阴影与光线追踪") {
        "directional_shadow_quality" => row("太阳阴影", "太阳投射阴影的质量。"),
        "local_shadow_quality" => row("局部光阴影", "附近光源投射阴影的质量。"),
        "rt_directional_shadows" => row("光追太阳阴影", "太阳光追阴影的质量。"),
        "rt_local_shadows" => row("光追局部阴影", "附近光源光追阴影的质量。"),
        "rt_lod_light_shadows" => row("光追远处灯光",
            "用光线追踪计算远处灯光的阴影。"),
        "rt_dynamic_shadows" => row("光追动态阴影", "用光线追踪计算移动物体的阴影。"),
        "bvh_quality" => row("光追细节",
            "游戏光线追踪加速结构的质量。"),
        "directional_screen_space_shadow_quality" => row("屏幕空间太阳阴影",
            "仅凭屏幕可见内容计算的太阳阴影质量。"),
        "world_height_shadow_quality" => row("地形阴影",
            "由地形高度计算的阴影质量。"),
        "shadow_alpha_shadow_quality" => row("半透明阴影", "半透明表面投射阴影的质量。"),
        "shadow_alpha_tinted_shadows" => row("带色阴影", "允许半透明表面给阴影染色。"),
        "shadow_grass_shadows" => row("草地阴影", "草地投射阴影的质量。"),
        "shadow_long_shadows" => row("长阴影", "允许物体投射长阴影。"),
        "shadow_particle_shadows" => row("粒子阴影", "允许粒子投射阴影。"),
        "shadow_soft_shadows" => row("柔和阴影", "阴影软边缘的质量。"),
    }
    LIGHTING("光照与雾") {
        "global_illumination_quality" => row("全局光照", "表面反射光线的质量。"),
        "volumetrics_quality" => row("体积雾与光束", "雾和光束等效果的质量。"),
        "lighting_quality" => row("场景光照", "场景光照的质量。"),
        "volumetrics_lighting_quality" => row("雾中光照",
            "雾和其他空气效果中光照的质量。"),
        "volumetrics_raymarch_resolution_unclamped" => row("解除雾效分辨率限制",
            "移除雾等效果中光线追踪的分辨率上限。"),
        "alpha_transmission" => row("薄面透光",
            "光线穿过树叶、布料等薄表面的质量。"),
        "subsurface_scatter_quality" => row("次表面散射",
            "皮肤等表面下方散射光的质量。"),
        "lens_flares_screen_res_div_exponent" => row("镜头光晕分辨率",
            "镜头光晕相对屏幕尺寸的分辨率系数。").reverse(),
        "timecycle_quality" => row("昼夜效果",
            "随一天时间变化的光照等效果的质量。"),
    }
    WATER("水面与反射") {
        "water_quality" => row("水面", "场景中水面的质量。"),
        "reflection_quality" => row("反射", "反射的质量。"),
        "mirror_quality" => row("镜面", "镜中反射的质量。"),
        "water_lighting_quality" => row("水面光照", "水面光照的质量。"),
        "water_reflection_res_x" => row("水面反射宽度", "水面反射的像素宽度。"),
        "water_reflection_res_y" => row("水面反射高度", "水面反射的像素高度。"),
        "water_reflection_ssr" => row("屏幕空间水面反射",
            "用屏幕可见内容绘制水面反射。"),
        "water_simulation_quality" => row("水体模拟", "水体模拟的质量。"),
        "water_surface_wave_sim_quality" => row("水面波浪", "水面波浪的质量。"),
        "water_tessellation_quality" => row("水面细分",
            "游戏将水面分割成小图形的精细程度。"),
        "ssro_sample_count" => row("反射与遮蔽采样",
            "游戏从屏幕取样的次数，用于反射及被遮挡处的明暗。"),
    }
    TEXTURES("纹理与距离") {
        "grass_lod" => row("草地距离", "草地保持细节的距离。").slider(),
        "lod_scale" => row("物体距离", "物体保持细节的距离。").slider(),
        "tex_lod_scale_global" => row("纹理距离", "纹理保持细节的距离。").slider(),
        "tex_lod_scale_mat_high" => row("高细节材质距离",
            "高细节材质纹理保持细节的距离。").slider(),
        "tex_lod_scale_mat_med" => row("中细节材质距离",
            "中细节材质纹理保持细节的距离。").slider(),
        "tex_lod_scale_mat_low" => row("低细节材质距离",
            "低细节材质纹理保持细节的距离。").slider(),
        "tex_lod_scale_buildings" => row("建筑纹理距离",
            "建筑纹理保持细节的距离。").slider(),
        "tex_lod_scale_objects" => row("物体纹理距离",
            "物体纹理保持细节的距离。").slider(),
        "tex_lod_scale_hd" => row("精细模型纹理距离",
            "高细节模型纹理保持细节的距离。").slider(),
        "tex_lod_scale_orphan_hd" => row("独立模型纹理距离",
            "无父模型的独立高精模型纹理保持细节的距离。").slider(),
        "tex_lod_scale_lod" => row("远景模型纹理",
            "远景模型纹理保持细节的距离。").slider(),
        "tex_lod_scale_slod1" => row("远景模型纹理 1 级",
            "第 1 级远景模型纹理保持细节的距离。").slider(),
        "tex_lod_scale_slod2" => row("远景模型纹理 2 级",
            "第 2 级远景模型纹理保持细节的距离。").slider(),
        "tex_lod_scale_slod3" => row("远景模型纹理 3 级",
            "第 3 级远景模型纹理保持细节的距离。").slider(),
        "tex_lod_scale_slod4" => row("远景模型纹理 4 级",
            "第 4 级远景模型纹理保持细节的距离。").slider(),
        "texture_quality" => row("引擎纹理质量",
            "游戏已知没有任何部分读取此项。"),
        "texture_streaming_quality" => row("纹理流式加载",
            "在世界中移动时纹理加载的质量。"),
        "max_tex_upgrades_per_frame" => row("每帧纹理升级数",
            "单帧内最多几张纹理可切换到更高细节。"),
        "manual_mip_bias" => row("纹理细节偏移",
            "负值让纹理更锐利，正值让纹理更柔和。").reverse(),
        "decoration_resolution_shift" => row("装饰纹理分辨率",
            "装饰纹理相对原始尺寸的分辨率比例。").reverse(),
        "small_cull_threshold" => row("小物体剔除阈值",
            "小于此值的物体将被隐藏；调低可保留更多小物体。").reverse(),
        "imposter_quality" => row("远景替代模型", "替代远景物体的平面图片质量。"),
        "sharpen_intensity" => row("引擎锐化",
            "游戏已知没有任何部分读取这一附加锐化强度。").slider(),
    }
    WORLD("世界、载具与人物") {
        "particle_quality" => row("粒子", "烟、火花、尘埃等粒子的质量。"),
        "tree_quality" => row("树木", "场景中树木的质量。"),
        "vehicle_hd_count" => row("高细节载具数",
            "同时以高细节显示的载具数量。").slider(),
        "vehicle_lod_bias" => row("载具细节偏移", "调整游戏为载具选择的细节等级。"),
        "vehicle_max_texture_quality" => row("载具纹理上限", "载具允许的最高纹理质量。"),
        "damage_models_enabled" => row("受损模型", "显示载具和物体受损后的外观。"),
        "ped_max_texture_quality" => row("人物纹理上限", "人物允许的最高纹理质量。"),
        "ped_prop_max_texture_quality" => row("配饰纹理上限",
            "人物配饰允许的最高纹理质量。"),
        "weapon_max_texture_quality" => row("武器纹理上限", "武器允许的最高纹理质量。"),
        "hair_gpu_memory_budget" => row("头发显存预算", "游戏为头发预留的显存。"),
        "hair_simulation_quality" => row("头发模拟", "头发模拟的质量。"),
        "fur_display_quality" => row("毛发", "游戏绘制的毛发质量。"),
        "tree_tessellation_enabled" => row("树木细分",
            "将树木表面细分成更多小面，提升细节。"),
        "tessellation" => row("表面细分", "游戏将表面细分成小图形的精细程度。"),
        "pom_quality" => row("表面视差深度", "让平坦纹理呈现凹凸感的深度效果质量。"),
        "decal_quality" => row("贴花", "表面贴饰图案的质量。"),
        "deepsurface_quality" => row("雪泥与沙地",
            "雪地、泥地、沙地等可变性表面的质量。"),
        "map_msaa" => row("地图边缘平滑", "每像素多次采样以平滑地图边缘。"),
        "vrs_enabled" => row("可变速率着色",
            "允许 GPU 以不同细节等级着色画面不同区域。"),
        "async_compute_enabled" => row("异步计算",
            "让游戏把计算任务发送到独立的 GPU 队列。需要 5 个渲染线程；启动器的「自动」通常选择 6 到 8 个。"),
        "transfer_queues_enabled" => row("传输队列", "允许游戏用独立队列传输数据。"),
        "desired_fps" => row("目标帧率",
            "游戏已知没有任何部分读取这个第二帧率设置。"),
        "graphics_quality_preset" => row("引擎画质预设",
            "游戏已知没有任何部分读取这个画质预设编号。"),
    }
}

pub(super) fn words(key: &str) -> Words {
    if let Some(e) = entry(key) {
        return e.words;
    }
    match definitions().find(|s| s.key == key) {
        Some(s) => Words { label: s.label, about: s.about },
        None => Words { label: "", about: "" },
    }
}

pub(super) fn choice(key: &str, text: &'static str) -> Cow<'static, str> {
    Cow::Borrowed(match (key, text) {
        ("panel_key", "pageup") => "Page Up",
        ("controller_connection", "usb") => "USB",
        ("panel_key", "pagedown") => "Page Down",
        ("panel_key", "scrolllock") => "Scroll Lock",
        ("panel_key", "printscreen") => "Print Screen",
        ("panel_key" | "menu_key" | "first_person_key", name) => {
            let mut label = name.to_owned();
            label[..1].make_ascii_uppercase();
            return label.into();
        }
        ("panel_position", "top-left") => "左上",
        ("panel_position", "top-right") => "右上",
        ("panel_position", "bottom-left") => "左下",
        ("panel_position", "bottom-right") => "右下",
        ("panel_position", "top-center") => "上方居中",
        ("panel_position", "bottom-center") => "下方居中",
        ("first_person", "on") => "全部场景",
        ("first_person", "vehicles") => "仅载具",
        ("upscaler", "off") => "TAAU",
        ("upscaler_sharpening", "1") => "1.0",
        ("texture_detail", "1 level down") => "半分辨率",
        ("texture_detail", "2 levels down") => "四分之一",
        ("decoration_resolution_shift" | "lens_flares_screen_res_div_exponent", shift) => match shift {
            "0" => "完整",
            "1" => "一半",
            "2" => "四分之一",
            "3" => "1/8",
            "4" => "1/16",
            _ => shift,
        },
        ("controller_speaker", "on") => "仅手柄",
        ("controller_speaker", "both") => "手柄和主输出",
        ("controller_mute_button", "controller speaker") => "手柄扬声器",
        (_, "amber") => "琥珀色",
        (_, "blue") => "蓝色",
        (_, "green") => "绿色",
        (_, "magenta") => "品红色",
        (_, "purple") => "紫色",
        (_, "red") => "红色",
        (_, "white") => "白色",
        ("resolution", _) => return text.replace('x', "×").into(),
        ("hdr_peak_brightness" | "hdr_paper_white", _) => return format!("{text} 尼特").into(),
        ("first_person_fov" | "frame_warp_reach", _) => return format!("{text}°").into(),
        (_, "dlss") => "DLSS",
        (_, "fsr") => "FSR",
        (_, "xess") => "XeSS",
        (_, "rcas") => "RCAS",
        (_, "cas") => "CAS",
        (_, "nis") => "NIS",
        (_, "off") => "关",
        (_, "on") => "开",
        (_, "boost") => "加速",
        (_, "simple") => "简洁",
        (_, "full") => "完整",
        ("texture_sharpness", "sharp") => "清晰",
        ("texture_sharpness", "soft") => "柔和",
        (_, "native") => "原生",
        (_, "ultra quality") => "极高画质",
        (_, "quality") => "质量",
        (_, "balanced") => "均衡",
        (_, "performance") => "性能",
        (_, "ultra performance") => "超高性能",
        (_, "borderless") => "无边框",
        (_, "windowed") => "窗口",
        ("neural_rendering_style", "natural") => "自然",
        ("neural_rendering_style", "standard") => "标准",
        ("neural_rendering_style", "cinematic") => "电影",
        (_, "linear") => "线性",
        (_, "quadratic") => "二次曲线",
        (_, "auto") => "自动",
        (_, "always") => "总是",
        (_, "low") => "低",
        (_, "medium") => "中",
        (_, "high") => "高",
        (_, "ultra") => "超高",
        (_, "max") => "最大",
        ("controller_connection", "bluetooth") => "蓝牙",
        (_, "bluetooth") => "蓝牙",
        ("controller_touchpad", "map") => "地图",
        ("controller_touchpad", "swipes") => "滑动",
        ("controller_touchpad", "map and swipes") => "地图与滑动",
        (_, "cross") => "叉键",
        (_, "circle") => "圆圈键",
        (_, "square") => "方块键",
        (_, "triangle") => "三角键",
        (_, "options") => "Options",
        (_, "touchpad click") => "按下触摸板",
        (_, "d-pad up") => "方向键上",
        (_, "d-pad down") => "方向键下",
        (_, "d-pad left") => "方向键左",
        (_, "d-pad right") => "方向键右",
        (_, "cross / A") => "叉键 / A",
        (_, "circle / B") => "圆圈键 / B",
        (_, "square / X") => "方块键 / X",
        (_, "triangle / Y") => "三角键 / Y",
        (_, "options / Menu") => "Options / Menu",
        (_, "touchpad click / View") => "按下触摸板 / View",
        _ => text,
    })
}

/// One of the DualSense's options, whose words are its definition's.
fn ours(def: &Setting) -> bool {
    def.page == Page::Controller
}

/// Numbers to slide along, at most one ("off") among them not one.
fn numbers(choices: &[Choice]) -> bool {
    let numbers = choices.iter().filter(|c| c.text.trim_end_matches('%').parse::<f64>().is_ok()).count();
    numbers >= 5 && numbers + 1 >= choices.len()
}

pub(super) fn kind(def: &Setting) -> Kind {
    match def.choices {
        _ if def.key == "resolution" => Kind::Fixed,
        choices if ours(def) && numbers(choices) => Kind::Slider,
        [a, b] if (a.text, b.text) == ("off", "on") => Kind::Switch,
        _ => entry(def.key).map_or(Kind::Stepper, |e| e.kind),
    }
}

pub(super) fn order(def: &Setting) -> Vec<usize> {
    let mut indices: Vec<_> = (0..def.choices.len()).collect();
    // Identifiers follow launcher order, not numeric magnitude.
    if matches!(def.key, "neural_rendering_style" | "panel_key" | "menu_key" | "first_person_key") {
        return indices;
    }
    indices.sort_unstable_by(|&a, &b| def.choices[a].value.total_cmp(&def.choices[b].value));
    if entry(def.key).is_some_and(|e| e.descending) {
        indices.reverse();
    }
    // The game encodes full resolution as zero, before all the fractions.
    if def.key == "scaling_mode" {
        indices.rotate_left(1);
    }
    indices
}

pub(super) fn relevant(key: &str, value: &dyn Fn(&str) -> f64) -> bool {
    entry(key).is_none_or(|e| (e.visible)(value))
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::controls;

    /// Every setting and control there is.
    fn all() -> Vec<Item> {
        let mut all: Vec<_> = definitions()
            .filter(|s| (!s.at_launch() && !s.ini_only()) || s.key == "resolution")
            .filter(|s| !s.key.starts_with("controller_remap_"))
            .map(|s| Item::Option(s.key))
            .collect();
        all.extend((0..PAD_ACTIONS.len() as u8).chain([RESET_BUTTONS]).map(Item::Pad));
        all.extend([
            Id::AimSensitivity, Id::StickSensitivity, Id::InvertY, Id::SprintMode, Id::KeyboardDriving,
            Id::VehicleAutoCenter, Id::GasRamp, Id::NativeActions, Id::AircraftBumperYaw, Id::AircraftTenkeyless,
            Id::WheelWeaponSwitch, Id::AutoPadLayout,
            Id::PromptStyle, Id::ResetDefaults,
        ].map(Item::Control));
        all.extend((0..mnk::CONTROLS.len()).map(|i| Item::Control(Id::Bind(i))));
        all
    }

    #[test]
    fn every_setting_and_control_appears_once_with_short_distinct_copy() {
        let mut expected = all();
        for tab in Tab::ALL {
            let mut in_tab = std::collections::HashSet::new();
            for group in groups(tab) {
                // Look behind, say, is a row on foot and one in each vehicle.
                let mut in_group = std::collections::HashSet::new();
                for &item in group.items {
                    let at = expected.iter().position(|&i| i == item)
                        .unwrap_or_else(|| panic!("unknown or repeated row {item:?} in {tab:?}"));
                    expected.swap_remove(at);
                    let (label, about) = match item {
                        Item::Option(key) => {
                            let w = words(key);
                            (w.label, w.about)
                        }
                        Item::Control(id) => controls::words(id),
                        Item::Pad(at) => {
                            let w = pad_words(at);
                            (w.label, w.about)
                        }
                    };
                    assert!((1..=34).contains(&label.chars().count()), "{tab:?}: {label}");
                    assert!((1..=200).contains(&about.chars().count()), "{label}: {about}");
                    let first = if matches!(item, Item::Pad(_)) { in_group.insert(label) } else { in_tab.insert(label) };
                    assert!(first, "duplicate {label} in {tab:?}: {}", group.title);
                }
            }
        }
        assert!(expected.is_empty(), "missing rows: {expected:?}");
    }

    /// One of the Controller tab's: what a button presses, or a DualSense
    /// Edge's back button.
    fn buttons(def: &Setting) -> bool {
        def.key.starts_with("controller_remap_") || def.key.starts_with("controller_edge_")
    }

    /// All the DualSense's settings are in the DualSense tab, after the
    /// Controller tab, and only there.
    #[test]
    fn the_dualsense_tab_holds_the_controller_settings() {
        let at = Tab::ALL.iter().position(|&t| t == Tab::DualSense).unwrap();
        assert_eq!(Tab::ALL[at - 1], Tab::Controller);
        let items: Vec<Item> = groups(Tab::DualSense).iter().flat_map(|g| g.items).copied().collect();
        let pads: Vec<&Setting> = definitions().filter(|d| d.page == Page::Controller && !buttons(d)).collect();
        assert_eq!(pads.len(), items.len());
        for def in pads {
            assert!(items.contains(&Item::Option(def.key)), "{}", def.key);
        }
        assert_eq!(groups(Tab::DualSense).iter().map(|g| g.title).collect::<Vec<_>>(), ["手柄", "Sound and light", "Touchpad"]);
    }

    /// What a PS4 controller has too says so, and nothing else does: read from
    /// the code that uses each. It has no adaptive triggers, speaker route or
    /// haptics here.
    #[test]
    fn the_settings_a_ps4_controller_can_use_say_so() {
        for def in definitions().filter(|d| d.page == Page::Controller && !buttons(d)) {
            let there = def.key == "controller_connection"
                || ["controller_light_bar", "controller_touchpad", "controller_swipe_"].iter().any(|start| def.key.starts_with(start));
            assert_eq!(def.about.contains("PS4"), there, "{}: {}", def.key, def.about);
        }
    }

    /// The Controller tab has every action and the Edge's buttons, after the key
    /// bindings: each action once in its set, and every set has some.
    #[test]
    fn the_controller_tab_holds_every_action_and_the_edges_buttons() {
        let at = Tab::ALL.iter().position(|&t| t == Tab::Controller).unwrap();
        assert_eq!(Tab::ALL[at - 1], Tab::KeyBindings);
        let items: Vec<Item> = groups(Tab::Controller).iter().flat_map(|g| g.items).copied().collect();
        let actions: Vec<Item> = items.iter().copied().filter(|i| matches!(i, Item::Pad(at) if *at != RESET_BUTTONS)).collect();
        assert_eq!(actions, (0..PAD_ACTIONS.len() as u8).map(Item::Pad).collect::<Vec<_>>());
        assert_eq!(items.last(), Some(&Item::Pad(RESET_BUTTONS)));
        let (buttons, edge): (Vec<&Setting>, Vec<&Setting>) = definitions()
            .filter(|d| d.page == larp_game::settings::Page::Controller && buttons(d))
            .partition(|d| d.key.starts_with("controller_remap_"));
        assert_eq!(buttons.len(), 16 * Set::ALL.len());
        assert_eq!(edge.len(), 4);
        for def in edge {
            assert!(items.contains(&Item::Option(def.key)), "{}", def.key);
            assert_eq!(kind(def), Kind::Stepper, "{}", def.key);
        }
        for set in Set::ALL {
            assert!(PAD_ACTIONS.iter().any(|a| a.set == Some(set)), "{set:?}");
        }
        for (at, a) in PAD_ACTIONS.iter().enumerate() {
            assert!(a.button < 16);
            let twice = PAD_ACTIONS[..at].iter().any(|b| b.set == a.set && b.button == a.button);
            assert_eq!(twice, a.words.label == "Swim faster", "{}", a.words.label);
        }
        // "Aircraft bumper yaw" moves an aircraft's yaw and fire, nothing else.
        let moved: Vec<_> = PAD_ACTIONS.iter().map(|a| (a, a.with_bumper_yaw()))
            .filter(|(a, b)| a.button != b.button).map(|(a, b)| (a.set, a.words.label, b.button)).collect();
        let fly = Some(Set::Fly);
        assert_eq!(moved, [(fly, "Yaw left", 4), (fly, "Yaw right", 5), (fly, "Fire", 0)]);
        assert_eq!(groups(Tab::Controller).iter().map(|g| g.title).collect::<Vec<_>>(),
            ["On foot", "Combat", "Driving", "Flying", "Boats and swimming", "Phone and menus", "DualSense Edge", "Defaults"]);
        assert_eq!(choice("controller_speaker", "on"), "Controller only");
        assert_eq!(choice("controller_speaker", "both"), "Controller and main output");
        assert_eq!(choice("controller_speaker", "off"), "Off");
        assert_eq!(choice("controller_edge_left_fn", "d-pad up"), "D-pad up");
        assert_eq!(choice("controller_edge_left_fn", "off"), "Off");
    }

    #[test]
    fn controls_match_the_actual_ranges() {
        for def in definitions() {
            if let [off, on] = def.choices && (off.text, on.text) == ("off", "on") {
                assert_eq!(kind(def), Kind::Switch, "{}", def.key);
            } else if def.choices.iter().all(|c| c.text.ends_with('%')) {
                assert_eq!(kind(def), Kind::Slider, "{}", def.key);
            }
        }
        let control = |key: &str| kind(definitions().find(|s| s.key == key).unwrap());
        assert_eq!(control("resolution"), Kind::Fixed);
        assert_eq!(control("rt_directional_shadows"), Kind::Stepper);
        assert_eq!(control("first_person_fov"), Kind::Slider);
        assert_eq!(choice("upscaler", "off"), "TAAU");
        assert_eq!(choice("hdr_paper_white", "150"), "150 nits");
        assert_eq!(choice("first_person_fov", "90"), "90°");
    }

    #[test]
    fn all_choices_are_reachable_and_right_increases_detail() {
        for def in definitions() {
            let mut indices = order(def);
            indices.sort_unstable();
            assert_eq!(indices, (0..def.choices.len()).collect::<Vec<_>>(), "{}", def.key);
        }
        let steps = |key: &str| {
            let def = definitions().find(|s| s.key == key).unwrap();
            order(def).into_iter().map(|i| choice(key, def.choices[i].text)).collect::<Vec<_>>()
        };
        assert_eq!(steps("texture_detail"), ["Quarter", "Half", "Full"]);
        assert_eq!(steps("texture_sharpness"), ["Off", "Soft", "Sharp"]);
        assert_eq!(steps("upscaler_mode"), [
            "Ultra performance", "Performance", "Balanced", "Quality", "Ultra quality", "Native",
        ]);
        assert_eq!(steps("neural_rendering_scale"), ["25%", "50%", "75%", "100%"]);
        assert_eq!(steps("neural_rendering_passes"), ["1x", "2x", "3x"]);
        assert_eq!(steps("neural_rendering_style"), ["Natural", "Standard", "Cinematic"]);
        assert_eq!(steps("neural_rendering_strength"), ["20%", "40%", "60%", "80%", "100%"]);
        assert_eq!(steps("neural_rendering_skin_detail"), ["Auto", "0%", "25%", "50%", "75%", "100%"]);
        assert_eq!(steps("neural_rendering_auto_mask"), ["Off", "On"]);
        assert_eq!(steps("panel_key"), [
            "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F11", "F12", "Insert",
            "Home", "End", "Page Up", "Page Down", "Pause", "Scroll Lock", "Print Screen", "Off",
        ]);
        assert_eq!(steps("perf_alerts"), ["Off", "Auto", "Always"]);
        assert_eq!(steps("display_mode"), ["Windowed", "Borderless"]);
        let scales = steps("scaling_mode");
        assert_eq!(scales[0], "1/2");
        assert_eq!(scales.last().unwrap(), "1/1");
    }

    #[test]
    fn visibility_follows_effective_values() {
        for def in definitions().filter(|d| d.key.starts_with("neural_rendering_")) {
            assert!(!relevant(def.key, &|_| 0.0), "{}", def.key);
            assert!(relevant(def.key, &|key| if key == "neural_rendering" { 1.0 } else { 0.0 }), "{}", def.key);
        }
        for (key, parent, shown_when_on) in [
            ("upscaler_mode", "upscaler", true),
            ("upscaler_sharpening", "upscaler", true),
            ("scaling_mode", "upscaler", false),
            ("frame_generator", "frame_generation", true),
            ("gamma", "hdr", false),
            ("hdr_peak_brightness", "hdr", true),
            ("hdr_brightness", "hdr", true),
            ("hdr_black_level", "hdr", true),
            ("hdr_paper_white", "hdr", true),
            ("first_person_fov", "first_person", true),
            ("motion_blur_limit", "motion_blur", true),
            ("motion_blur_scale", "motion_blur", true),
            ("frame_warp_reach", "frame_warp", true),
        ] {
            for value in [0.0, 1.0] {
                let shown = relevant(key, &|read| {
                    assert_eq!(read, parent, "{key}");
                    value
                });
                assert_eq!(shown, (value > 0.0) == shown_when_on, "{key} with {parent} = {value}");
            }
        }
        // Only DLSS has Ray Reconstruction, so other cards never see it.
        for upscaler in [0.0, 1.0, 2.0, 3.0] {
            for reconstruction in [0.0, 1.0] {
                let shown = relevant("raw_reflections", &|key| match key {
                    "upscaler" => upscaler,
                    "ray_reconstruction" => reconstruction,
                    _ => panic!("unexpected dependency {key}"),
                });
                assert_eq!(shown, upscaler == 1.0 && reconstruction == 1.0);
            }
        }
        for upscaler in [0.0, 1.0, 2.0, 3.0] {
            for strength in [0.0, 0.1] {
                let shown = relevant("upscaler_sharpener", &|key| match key {
                    "upscaler" => upscaler,
                    "upscaler_sharpening" => strength,
                    _ => panic!("unexpected dependency {key}"),
                });
                assert_eq!(shown, upscaler > 0.0 && strength > 0.0);
            }
        }
    }
}
