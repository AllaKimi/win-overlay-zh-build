//! The settings file: an ini of `key = value` lines under `[section]`
//! headers, with `;` or `#` comments. Kept as its lines, so that a value
//! changed from the menu replaces only the value and every comment stays.

use larp_game::settings::{Page, Setting, When};

pub(super) struct File {
    bom: bool,
    newline: &'static str,
    lines: Vec<String>,
}

/// One `key = value` line: its number (from 1), the key and the value,
/// trimmed, without an inline comment.
pub(super) struct Entry<'a> {
    pub(super) line: usize,
    pub(super) key: &'a str,
    pub(super) value: &'a str,
}

/// The key and the byte range of its value, excluding whitespace and comments.
fn entry(line: &str) -> Option<(&str, std::ops::Range<usize>)> {
    let t = line.trim_start();
    if t.is_empty() || t.starts_with([';', '#', '[']) {
        return None;
    }
    let (key, value) = t.split_once('=')?;
    let value = value.trim_start();
    let start = line.len() - value.len();
    let value = value.split([';', '#']).next()?.trim_end();
    Some((key.trim(), start..start + value.len()))
}

/// The section a page's options are in.
pub(super) fn section(page: Page) -> &'static str {
    match page {
        Page::Picture => "picture",
        Page::Untested => "untested",
        Page::Controller => "controller",
    }
}

impl File {
    pub(super) fn parse(text: &str) -> File {
        let bom = text.starts_with('\u{feff}');
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        File {
            bom,
            newline: if text.contains("\r\n") { "\r\n" } else { "\n" },
            lines: text.lines().map(str::to_owned).collect(),
        }
    }

    /// Lines that are not entries, comments, blank or a section header.
    pub(super) fn strays(&self) -> impl Iterator<Item = usize> + '_ {
        self.lines.iter().enumerate().filter_map(|(i, l)| {
            let t = l.trim();
            let plain = t.is_empty()
                || t.starts_with([';', '#'])
                || (t.starts_with('[') && t.ends_with(']'));
            (!plain && entry(l).is_none()).then_some(i + 1)
        })
    }

    pub(super) fn entries(&self) -> impl Iterator<Item = Entry<'_>> {
        self.lines.iter().enumerate().filter_map(|(i, l)| {
            entry(l).map(|(key, value)| Entry {
                line: i + 1,
                key,
                value: &l[value],
            })
        })
    }

    /// Update the last occurrence in place. Append missing keys to their
    /// section and missing sections to the end of the file.
    pub(super) fn set(&mut self, key: &str, value: &str, page: Page) {
        for line in self.lines.iter_mut().rev() {
            if let Some((k, range)) = entry(line)
                && k == key
            {
                line.replace_range(range, value);
                return;
            }
        }
        let line = format!("{key} = {value}");
        let header = format!("[{}]", section(page));
        match self.lines.iter().position(|l| l.trim() == header) {
            Some(start) => {
                // After the section's last entry, or its header.
                let end = self.lines[start + 1..]
                    .iter()
                    .position(|l| l.trim().starts_with('['))
                    .map_or(self.lines.len(), |n| start + 1 + n);
                let after = (start + 1..end)
                    .rev()
                    .find(|&i| entry(&self.lines[i]).is_some())
                    .unwrap_or(start);
                self.lines.insert(after + 1, line);
            }
            None => {
                self.lines.push(String::new());
                self.lines.push(header);
                self.lines.push(line);
            }
        }
    }

    pub(super) fn text(&self) -> String {
        let mut text = String::from(if self.bom { "\u{feff}" } else { "" });
        text.push_str(&self.lines.join(self.newline));
        text.push_str(self.newline);
        text
    }
}

/// The values an option takes, for its comment and for a warning.
pub(super) fn values(setting: &Setting) -> String {
    let numbers: Vec<Option<i64>> = setting
        .choices
        .iter()
        .map(|c| c.text.parse::<i64>().ok().filter(|&n| n as f64 == c.value))
        .collect();
    let consecutive = numbers.len() > 4
        && numbers.iter().all(Option::is_some)
        && numbers
            .windows(2)
            .all(|w| w[1].unwrap() == w[0].unwrap() + 1);
    if consecutive {
        return format!(
            "default、{} 到 {}",
            setting.choices[0].text,
            setting.choices[setting.choices.len() - 1].text
        );
    }
    let mut out = String::from("default");
    for c in setting.choices {
        out.push_str(", ");
        out.push_str(c.text);
    }
    out
}

/// When a change takes effect, as the file's comments and the menu say it.
pub(super) fn when(when: When) -> String {
    match when {
        When::Now => "立即生效。".into(),
        When::Reset => "立即生效：游戏会重建渲染器资源。".into(),
        When::Start(why) => format!("下次启动生效（{why}）。"),
    }
}

/// The file as it is written when there is none: every option at its
/// default, which leaves the title's own values.
pub(super) fn default_text() -> String {
    let mut out = String::from(
        "; 本兼容层针对该游戏的设置：游戏自身的图形设置（主机版没有菜单可调）以及本层自有选项。
;
; `default` 表示沿用游戏原值（本层选项则用本层默认值）：所有键均为 default 时此文件不改变任何设置。
; 游戏内菜单（F10）展示相同选项，每次修改会立即写回此处并保留这些注释。
; 设置同一项的环境变量优先于本文件（各选项注释中写出了变量名）。
; 无法识别的键与未列出的值会记入日志并被忽略。
",
    );
    for page in [Page::Picture, Page::Controller, Page::Untested] {
        out.push('\n');
        match page {
            Page::Picture => out.push_str("; 已在游戏代码中确认效果的设置。\n"),
            Page::Controller => out.push_str("; 手柄：DualSense（与 PS5 版一致）以及游戏时各按键对应的功能。\n"),
            Page::Untested => out.push_str(
                "; 未验证：游戏会读取、但在本机效果未知的设置。画质等级：\n\
                 ; low、medium、high、ultra。\n",
            ),
        }
        out.push_str(&format!("[{}]\n", section(page)));
        for s in super::definitions().filter(|s| s.page == page && !s.at_launch() && !s.ini_only()) {
            out.push('\n');
            out.push_str(&format!("; {}. {}\n", s.label, s.about));
            let mut tail = format!("可选值：{}。{}", values(s), when(s.when));
            if let Some(var) = s.env {
                tail.push_str(&format!(" {var} 优先于本文件。"));
            }
            out.push_str(&format!("; {tail}\n"));
            out.push_str(&format!("{} = default\n", s.key));
        }
    }
    out
}
